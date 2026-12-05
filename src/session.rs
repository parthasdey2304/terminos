use crate::config::Config;
use crate::memory::now_unix_secs;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub provider: String,
    pub model: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub total_tokens: u64,
    pub turn_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMessage {
    pub role: String,
    pub content: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedSession {
    pub session: SessionSummary,
    pub messages: Vec<StoredMessage>,
}

#[derive(Debug, Clone, Default)]
pub struct UsageStats {
    pub session_count: usize,
    pub message_count: usize,
    pub snapshot_count: usize,
    pub total_tokens: u64,
    pub model_breakdown: Vec<(String, u64, usize)>,
}

pub fn new_session_id() -> String {
    let ts = now_unix_secs();
    let seq = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    format!("ses-{ts:x}-{pid:x}-{seq}")
}

pub fn ensure_session_exists(
    conn: &Connection,
    session_id: &str,
    cwd: &Path,
    cfg: &Config,
) -> Result<()> {
    let exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE id = ?1",
            params![session_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if exists == 0 {
        let now = now_unix_secs();
        conn.execute(
            "INSERT INTO sessions (id, title, cwd, provider, model, created_at, updated_at, total_tokens, turn_count)
             VALUES (?1, 'New session', ?2, ?3, ?4, ?5, ?5, 0, 0)",
            params![
                session_id,
                cwd.display().to_string(),
                cfg.active_provider,
                cfg.active_model,
                now
            ],
        )?;
    }
    Ok(())
}

pub fn derive_title(prompt: &str) -> String {
    let cleaned = prompt
        .split_whitespace()
        .take(7)
        .collect::<Vec<_>>()
        .join(" ");
    let clipped: String = cleaned.chars().take(52).collect();
    if clipped.is_empty() {
        "Untitled session".to_string()
    } else {
        clipped
    }
}

pub fn append_message(
    conn: &Connection,
    session_id: &str,
    cwd: &Path,
    cfg: &Config,
    role: &str,
    content: &str,
    add_tokens: u64,
) -> Result<()> {
    ensure_session_exists(conn, session_id, cwd, cfg)?;
    let now = now_unix_secs();
    conn.execute(
        "INSERT INTO session_messages (session_id, role, content, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![session_id, role, content, now],
    )?;
    if role == "user" {
        let title_now: String = conn
            .query_row(
                "SELECT title FROM sessions WHERE id = ?1",
                params![session_id],
                |r| r.get(0),
            )
            .unwrap_or_default();
        if title_now == "New session" || title_now.is_empty() {
            let new_title = derive_title(content);
            let _ = conn.execute(
                "UPDATE sessions SET title = ?1 WHERE id = ?2",
                params![new_title, session_id],
            );
        }
        let _ = conn.execute(
            "UPDATE sessions SET turn_count = turn_count + 1 WHERE id = ?1",
            params![session_id],
        );
    }
    conn.execute(
        "UPDATE sessions SET updated_at = ?1, provider = ?2, model = ?3, total_tokens = total_tokens + ?4 WHERE id = ?5",
        params![
            now,
            cfg.active_provider,
            cfg.active_model,
            add_tokens as i64,
            session_id
        ],
    )?;
    Ok(())
}

pub fn list_sessions(conn: &Connection, limit: usize) -> Vec<SessionSummary> {
    let mut out = Vec::new();
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, title, cwd, provider, model, created_at, updated_at, total_tokens, turn_count
         FROM sessions ORDER BY updated_at DESC LIMIT ?1",
    ) else {
        return out;
    };
    let Ok(rows) = stmt.query_map(params![limit as i64], |r| {
        Ok(SessionSummary {
            id: r.get(0)?,
            title: r.get(1)?,
            cwd: r.get(2)?,
            provider: r.get(3)?,
            model: r.get(4)?,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
            total_tokens: r.get::<_, i64>(7).unwrap_or(0).max(0) as u64,
            turn_count: r.get::<_, i64>(8).unwrap_or(0).max(0) as u64,
        })
    }) else {
        return out;
    };
    for row in rows.flatten() {
        out.push(row);
    }
    out
}

pub fn latest_session_for_cwd(conn: &Connection, cwd: &Path) -> Option<SessionSummary> {
    let cwd_str = cwd.display().to_string();
    list_sessions(conn, 25)
        .into_iter()
        .find(|s| s.cwd == cwd_str)
        .or_else(|| list_sessions(conn, 1).into_iter().next())
}

pub fn find_session(conn: &Connection, query: &str) -> Option<SessionSummary> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    let all = list_sessions(conn, 100);
    if let Some(exact) = all.iter().find(|s| s.id == q) {
        return Some(exact.clone());
    }
    if let Some(prefix) = all.iter().find(|s| s.id.starts_with(q)) {
        return Some(prefix.clone());
    }
    let q_low = q.to_ascii_lowercase();
    all.into_iter()
        .find(|s| s.title.to_ascii_lowercase().contains(&q_low))
}

pub fn load_messages(conn: &Connection, session_id: &str, limit: usize) -> Vec<StoredMessage> {
    let mut out = Vec::new();
    let Ok(mut stmt) = conn.prepare(
        "SELECT role, content, created_at FROM session_messages
         WHERE session_id = ?1 ORDER BY id DESC LIMIT ?2",
    ) else {
        return out;
    };
    let Ok(rows) = stmt.query_map(params![session_id, limit as i64], |r| {
        Ok(StoredMessage {
            role: r.get(0)?,
            content: r.get(1)?,
            created_at: r.get(2)?,
        })
    }) else {
        return out;
    };
    for row in rows.flatten() {
        out.push(row);
    }
    out.reverse();
    out
}

pub fn rename_session(conn: &Connection, session_id: &str, title: &str) -> usize {
    conn.execute(
        "UPDATE sessions SET title = ?1, updated_at = ?2 WHERE id = ?3",
        params![title.trim(), now_unix_secs(), session_id],
    )
    .unwrap_or(0)
}

pub fn delete_session(conn: &Connection, session_id: &str) -> usize {
    let _ = conn.execute(
        "DELETE FROM session_messages WHERE session_id = ?1",
        params![session_id],
    );
    let _ = conn.execute(
        "DELETE FROM session_snapshots WHERE session_id = ?1",
        params![session_id],
    );
    conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])
        .unwrap_or(0)
}

pub fn fork_session(
    conn: &Connection,
    source_id: &str,
    cwd: &Path,
    cfg: &Config,
) -> std::result::Result<String, String> {
    let Some(src) = find_session(conn, source_id) else {
        return Err(format!("Session '{source_id}' not found."));
    };
    let new_id = new_session_id();
    let now = now_unix_secs();
    let title = format!("{} (fork)", src.title);
    conn.execute(
        "INSERT INTO sessions (id, title, cwd, provider, model, created_at, updated_at, total_tokens, turn_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?7, ?8)",
        params![
            new_id,
            title,
            cwd.display().to_string(),
            cfg.active_provider,
            cfg.active_model,
            now,
            src.total_tokens as i64,
            src.turn_count as i64
        ],
    )
    .map_err(|e| e.to_string())?;

    let msgs = load_messages(conn, &src.id, 500);
    for m in msgs {
        let _ = conn.execute(
            "INSERT INTO session_messages (session_id, role, content, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![new_id, m.role, m.content, m.created_at],
        );
    }
    Ok(new_id)
}

pub fn export_session_json(conn: &Connection, session_id: &str) -> Option<String> {
    let session = find_session(conn, session_id)?;
    let messages = load_messages(conn, &session.id, 1000);
    let payload = ExportedSession { session, messages };
    serde_json::to_string_pretty(&payload).ok()
}

pub fn import_session_json(
    conn: &Connection,
    raw_json: &str,
    cwd: &Path,
) -> std::result::Result<String, String> {
    let parsed: ExportedSession =
        serde_json::from_str(raw_json).map_err(|e| format!("Invalid session JSON: {e}"))?;
    let mut id = parsed.session.id.clone();
    if find_session(conn, &id).is_some() {
        id = new_session_id();
    }
    let now = now_unix_secs();
    conn.execute(
        "INSERT INTO sessions (id, title, cwd, provider, model, created_at, updated_at, total_tokens, turn_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            parsed.session.title,
            cwd.display().to_string(),
            parsed.session.provider,
            parsed.session.model,
            parsed.session.created_at,
            now,
            parsed.session.total_tokens as i64,
            parsed.session.turn_count as i64
        ],
    )
    .map_err(|e| e.to_string())?;
    for m in parsed.messages {
        let _ = conn.execute(
            "INSERT INTO session_messages (session_id, role, content, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, m.role, m.content, m.created_at],
        );
    }
    Ok(id)
}

pub fn stash_push(conn: &Connection, cwd: &Path, content: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO prompt_stash (cwd, content, created_at) VALUES (?1, ?2, ?3)",
        params![cwd.display().to_string(), content, now_unix_secs()],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn stash_pop(conn: &Connection, cwd: &Path) -> Option<String> {
    let cwd_str = cwd.display().to_string();
    let row: (i64, String) = conn
        .query_row(
            "SELECT id, content FROM prompt_stash WHERE cwd = ?1 ORDER BY id DESC LIMIT 1",
            params![cwd_str],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok()?;
    let _ = conn.execute("DELETE FROM prompt_stash WHERE id = ?1", params![row.0]);
    Some(row.1)
}

pub fn stash_list(conn: &Connection, cwd: &Path) -> Vec<(i64, String)> {
    let mut out = Vec::new();
    let cwd_str = cwd.display().to_string();
    let Ok(mut stmt) = conn
        .prepare("SELECT id, content FROM prompt_stash WHERE cwd = ?1 ORDER BY id DESC LIMIT 15")
    else {
        return out;
    };
    let Ok(rows) = stmt.query_map(params![cwd_str], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return out;
    };
    for row in rows.flatten() {
        out.push(row);
    }
    out
}

pub fn usage_stats(conn: &Connection) -> UsageStats {
    let session_count = conn
        .query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0)
        .max(0) as usize;
    let message_count = conn
        .query_row("SELECT COUNT(*) FROM session_messages", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap_or(0)
        .max(0) as usize;
    let snapshot_count = conn
        .query_row("SELECT COUNT(*) FROM session_snapshots", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap_or(0)
        .max(0) as usize;
    let rate_tokens: u64 = conn
        .query_row(
            "SELECT COALESCE(SUM(tokens), 0) FROM rate_events",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        .max(0) as u64;
    let sess_tokens: u64 = conn
        .query_row(
            "SELECT COALESCE(SUM(total_tokens), 0) FROM sessions",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
        .max(0) as u64;

    let mut model_breakdown = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT model_id, COALESCE(SUM(tokens), 0), COUNT(*) FROM rate_events GROUP BY model_id ORDER BY 2 DESC LIMIT 10",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1).unwrap_or(0).max(0) as u64,
                r.get::<_, i64>(2).unwrap_or(0).max(0) as usize,
            ))
        }) {
            for row in rows.flatten() {
                model_breakdown.push(row);
            }
        }
    }

    UsageStats {
        session_count,
        message_count,
        snapshot_count,
        total_tokens: rate_tokens.max(sess_tokens),
        model_breakdown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryStore;

    #[test]
    fn session_lifecycle_and_stash_roundtrip() {
        let store = MemoryStore::open_in_memory().unwrap();
        let cfg = Config::default();
        let cwd = Path::new("/tmp/terminos-test");
        append_message(
            store.conn(),
            "ses-1",
            cwd,
            &cfg,
            "user",
            "Refactor auth module cleanly",
            120,
        )
        .unwrap();
        append_message(
            store.conn(),
            "ses-1",
            cwd,
            &cfg,
            "assistant",
            "Done refactoring.",
            340,
        )
        .unwrap();

        let listed = list_sessions(store.conn(), 10);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "ses-1");
        assert_eq!(listed[0].title, "Refactor auth module cleanly");
        assert_eq!(listed[0].total_tokens, 460);

        let exported = export_session_json(store.conn(), "ses-1").unwrap();
        let forked = fork_session(store.conn(), "ses-1", cwd, &cfg).unwrap();
        assert_ne!(forked, "ses-1");
        assert_eq!(load_messages(store.conn(), &forked, 20).len(), 2);

        let imported = import_session_json(store.conn(), &exported, cwd).unwrap();
        assert_eq!(load_messages(store.conn(), &imported, 20).len(), 2);

        stash_push(store.conn(), cwd, "wip prompt text").unwrap();
        assert_eq!(stash_list(store.conn(), cwd).len(), 1);
        assert_eq!(
            stash_pop(store.conn(), cwd).as_deref(),
            Some("wip prompt text")
        );
        assert!(stash_pop(store.conn(), cwd).is_none());
    }
}
