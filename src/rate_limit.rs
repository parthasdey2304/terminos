use crate::config::RateLimitConfig;
use rusqlite::{params, Connection, TransactionBehavior};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WINDOW_MS: i64 = 60_000;
const RETENTION_MS: i64 = 86_400_000;
static RATE_TX_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone)]
pub struct Reservation {
    pub event_id: i64,
    #[allow(dead_code)]
    pub rpm_used: u32,
    #[allow(dead_code)]
    pub tpm_used: u32,
}

#[derive(Debug, Clone)]
pub struct RateLimitError {
    pub message: String,
}

impl std::fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RateLimitError {}

pub fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn estimate_tokens(text: &str) -> u32 {
    // Conservative estimate: ~4 chars/token + small JSON/schema overhead
    let chars = text.chars().count() as u32;
    (chars / 4).saturating_add(192)
}

pub fn current_usage(conn: &Connection, model_id: &str) -> (u32, u32) {
    let cutoff = now_unix_ms() - WINDOW_MS;
    let res = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(tokens), 0)
         FROM rate_events
         WHERE model_id = ?1 AND timestamp_ms > ?2",
        params![model_id, cutoff],
        |row| {
            let count: i64 = row.get(0)?;
            let tokens: i64 = row.get(1)?;
            Ok((count.max(0) as u32, tokens.max(0) as u32))
        },
    );
    res.unwrap_or((0, 0))
}

/// Reserve 1 request of headroom on models with >= 10 RPM (e.g. 15 RPM -> pause at 14)
/// so interactive chats and multi-turn code generation wait cleanly before hitting 429s.
pub fn effective_rpm_cap(rpm: u32) -> u32 {
    if rpm >= 10 {
        rpm - 1
    } else {
        rpm
    }
}

#[derive(Debug, Clone, Copy)]
pub enum RateSlotStatus {
    Waiting {
        rpm_used: u32,
        rpm_limit: u32,
        tpm_used: u32,
        tpm_limit: u32,
        wait_ms: u64,
    },
    Cleared {
        rpm_used: u32,
        rpm_limit: u32,
    },
}

pub fn reserve_slot(
    conn: &mut Connection,
    model_id: &str,
    limits: &RateLimitConfig,
    estimated_tokens: u32,
    allow_wait: bool,
) -> Result<Reservation, RateLimitError> {
    let mut waited_notice = false;
    reserve_slot_with_observer(
        conn,
        model_id,
        limits,
        estimated_tokens,
        allow_wait,
        |status| match status {
            RateSlotStatus::Waiting {
                rpm_used,
                rpm_limit,
                tpm_used,
                tpm_limit,
                wait_ms,
            } => {
                if io::stderr().is_terminal() {
                    let secs = (wait_ms as f64 / 1000.0).ceil() as u64;
                    let mut err = io::stderr().lock();
                    let _ = write!(
                        err,
                        "\r\x1b[2K\x1b[1;38;5;214m◆ [Waiting for limits] {rpm_used}/{rpm_limit} RPM, {tpm_used}/{tpm_limit} TPM for {model_id} — continuing in {secs}s...\x1b[0m"
                    );
                    let _ = err.flush();
                    waited_notice = true;
                } else if !waited_notice {
                    eprintln!(
                        "[terminos] waiting for limits ({rpm_used}/{rpm_limit} RPM, {tpm_used}/{tpm_limit} TPM for {model_id}) — {:.1}s...",
                        wait_ms as f64 / 1000.0
                    );
                    waited_notice = true;
                }
            }
            RateSlotStatus::Cleared {
                rpm_used,
                rpm_limit,
            } => {
                if waited_notice {
                    let mut err = io::stderr().lock();
                    if io::stderr().is_terminal() {
                        let _ = writeln!(
                            err,
                            "\r\x1b[2K\x1b[1;38;5;42m✓ Rate limit cleared ({rpm_used}/{rpm_limit} RPM) — continuing...\x1b[0m"
                        );
                    } else {
                        let _ = writeln!(
                            err,
                            "[terminos] rate limit cleared ({rpm_used}/{rpm_limit} RPM) — continuing..."
                        );
                    }
                }
            }
        },
    )
}

pub fn reserve_slot_with_observer<F>(
    conn: &mut Connection,
    model_id: &str,
    limits: &RateLimitConfig,
    estimated_tokens: u32,
    allow_wait: bool,
    mut on_status: F,
) -> Result<Reservation, RateLimitError>
where
    F: FnMut(RateSlotStatus),
{
    if limits.rpm == 0 || limits.tpm == 0 {
        return Err(RateLimitError {
            message: format!("Model {model_id} has zero RPM/TPM limit configured."),
        });
    }
    if estimated_tokens > limits.tpm {
        return Err(RateLimitError {
            message: format!(
                "Request (~{estimated_tokens} tokens) exceeds {model_id} TPM limit ({}).",
                limits.tpm
            ),
        });
    }

    let _ = conn.busy_timeout(Duration::from_millis(5_000));
    let no_wait_env = env::var_os("TERMINOS_NO_RATE_WAIT").is_some();
    let should_wait = allow_wait && !no_wait_env;
    let mut waited_notice = false;

    enum SlotAttempt {
        Reserved {
            event_id: i64,
            rpm_used: u32,
            tpm_used: u32,
        },
        Busy {
            rpm_used: u32,
            tpm_used: u32,
            wait_ms: u64,
        },
    }

    loop {
        let now_ms = now_unix_ms();
        let cutoff = now_ms - WINDOW_MS;
        let prune_before = now_ms - RETENTION_MS;

        let check_res: Result<SlotAttempt, RateLimitError> = {
            let _guard = RATE_TX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let tx = conn
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(|e| RateLimitError {
                    message: format!("Rate ledger lock failed: {e}"),
                })?;

            let _ = tx.execute(
                "DELETE FROM rate_events WHERE timestamp_ms < ?1",
                params![prune_before],
            );

            let (rpm_used, tpm_used): (u32, u32) = tx
                .query_row(
                    "SELECT COUNT(*), COALESCE(SUM(tokens), 0)
                     FROM rate_events
                     WHERE model_id = ?1 AND timestamp_ms > ?2",
                    params![model_id, cutoff],
                    |r| {
                        let c: i64 = r.get(0)?;
                        let t: i64 = r.get(1)?;
                        Ok((c.max(0) as u32, t.max(0) as u32))
                    },
                )
                .map_err(|e| RateLimitError {
                    message: format!("Rate ledger query failed: {e}"),
                })?;

            let rpm_cap = effective_rpm_cap(limits.rpm);
            let rpm_ok = rpm_used < rpm_cap;
            let tpm_ok = tpm_used.saturating_add(estimated_tokens) <= limits.tpm;

            if rpm_ok && tpm_ok {
                tx.execute(
                    "INSERT INTO rate_events (model_id, timestamp_ms, tokens) VALUES (?1, ?2, ?3)",
                    params![model_id, now_ms, estimated_tokens as i64],
                )
                .map_err(|e| RateLimitError {
                    message: format!("Rate ledger write failed: {e}"),
                })?;
                let event_id = tx.last_insert_rowid();
                tx.commit().map_err(|e| RateLimitError {
                    message: format!("Rate ledger commit failed: {e}"),
                })?;
                Ok(SlotAttempt::Reserved {
                    event_id,
                    rpm_used,
                    tpm_used,
                })
            } else {
                let oldest_ms: Option<i64> = tx
                    .query_row(
                        "SELECT MIN(timestamp_ms) FROM rate_events WHERE model_id = ?1 AND timestamp_ms > ?2",
                        params![model_id, cutoff],
                        |r| r.get(0),
                    )
                    .unwrap_or(None);
                let _ = tx.rollback();
                let wait_ms = oldest_ms
                    .map(|ts| ((ts + WINDOW_MS + 50) - now_ms).clamp(100, WINDOW_MS + 500))
                    .unwrap_or(1000) as u64;
                Ok(SlotAttempt::Busy {
                    rpm_used,
                    tpm_used,
                    wait_ms,
                })
            }
        };

        match check_res? {
            SlotAttempt::Reserved {
                event_id,
                rpm_used,
                tpm_used,
            } => {
                if waited_notice {
                    on_status(RateSlotStatus::Cleared {
                        rpm_used,
                        rpm_limit: limits.rpm,
                    });
                }
                return Ok(Reservation {
                    event_id,
                    rpm_used: rpm_used + 1,
                    tpm_used: tpm_used + estimated_tokens,
                });
            }
            SlotAttempt::Busy {
                rpm_used,
                tpm_used,
                wait_ms,
            } => {
                if !should_wait {
                    return Err(RateLimitError {
                        message: format!(
                            "Rate limit reached for {model_id}: {rpm_used}/{} RPM, {tpm_used}/{} TPM (retry in {:.1}s).",
                            limits.rpm,
                            limits.tpm,
                            wait_ms as f64 / 1000.0
                        ),
                    });
                }
                on_status(RateSlotStatus::Waiting {
                    rpm_used,
                    rpm_limit: limits.rpm,
                    tpm_used,
                    tpm_limit: limits.tpm,
                    wait_ms,
                });
                waited_notice = true;
                thread::sleep(Duration::from_millis(wait_ms.min(1000)));
            }
        }
    }
}

pub fn finalize_tokens(conn: &Connection, event_id: i64, actual_tokens: u32) {
    let _ = conn.execute(
        "UPDATE rate_events SET tokens = ?1 WHERE id = ?2",
        params![actual_tokens as i64, event_id],
    );
}

pub fn rollback_reservation(conn: &Connection, event_id: i64) {
    let _ = conn.execute("DELETE FROM rate_events WHERE id = ?1", params![event_id]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryStore;

    #[test]
    fn enforces_rpm_and_tpm_sliding_window() {
        let mut store = MemoryStore::open_in_memory().unwrap();
        let limits = RateLimitConfig { rpm: 5, tpm: 1000 };

        for i in 0..5 {
            let res = reserve_slot(store.conn_mut(), "gemini-4-hydrogen", &limits, 100, false);
            assert!(res.is_ok(), "call {i} should succeed");
        }
        // 6th call within window must fail when allow_wait=false
        let sixth = reserve_slot(store.conn_mut(), "gemini-4-hydrogen", &limits, 100, false);
        assert!(sixth.is_err());

        // Separate model bucket with TPM exhaustion
        let tight_tpm = RateLimitConfig { rpm: 15, tpm: 500 };
        assert!(reserve_slot(
            store.conn_mut(),
            "gemini-3.5-flash-lite",
            &tight_tpm,
            400,
            false
        )
        .is_ok());
        assert!(reserve_slot(
            store.conn_mut(),
            "gemini-3.5-flash-lite",
            &tight_tpm,
            200,
            false
        )
        .is_err());

        // 15 RPM model leaves 1-request headroom (pauses at 14)
        let mut store2 = MemoryStore::open_in_memory().unwrap();
        let flash15 = RateLimitConfig {
            rpm: 15,
            tpm: 250_000,
        };
        for i in 0..14 {
            assert!(
                reserve_slot(
                    store2.conn_mut(),
                    "gemini-3.5-flash-lite",
                    &flash15,
                    100,
                    false
                )
                .is_ok(),
                "call {i} should succeed below 14/15 cap"
            );
        }
        assert!(
            reserve_slot(
                store2.conn_mut(),
                "gemini-3.5-flash-lite",
                &flash15,
                100,
                false
            )
            .is_err(),
            "15th call must trigger wait before hitting 15/15"
        );
    }
}
