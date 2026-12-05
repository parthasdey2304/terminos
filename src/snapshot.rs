use crate::memory::now_unix_secs;
use rusqlite::{params, Connection};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MAX_SNAPSHOT_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone)]
pub struct PendingSnapshot {
    pub path: PathBuf,
    pub existed_before: bool,
    pub before_bytes: Vec<u8>,
}

fn resolve_target_path(cwd: &Path, raw_path: &str) -> PathBuf {
    let p = Path::new(raw_path.trim());
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    }
}

pub fn prepare_before_edit(cwd: &Path, raw_path: &str) -> Option<PendingSnapshot> {
    if raw_path.trim().is_empty() {
        return None;
    }
    let path = resolve_target_path(cwd, raw_path);
    match fs::metadata(&path) {
        Ok(meta) => {
            if meta.len() as usize > MAX_SNAPSHOT_BYTES {
                return None;
            }
            let bytes = fs::read(&path).ok()?;
            Some(PendingSnapshot {
                path,
                existed_before: true,
                before_bytes: bytes,
            })
        }
        Err(_) => Some(PendingSnapshot {
            path,
            existed_before: false,
            before_bytes: Vec::new(),
        }),
    }
}

pub fn next_turn_seq(conn: &Connection, session_id: &str) -> i64 {
    conn.query_row(
        "SELECT COALESCE(MAX(turn_seq), 0) + 1 FROM session_snapshots WHERE session_id = ?1",
        params![session_id],
        |r| r.get::<_, i64>(0),
    )
    .unwrap_or(1)
}

pub fn commit_after_edit(
    conn: &Connection,
    session_id: &str,
    turn_seq: i64,
    pending: PendingSnapshot,
) {
    let (existed_after, after_bytes) = match fs::metadata(&pending.path) {
        Ok(meta) if meta.len() as usize <= MAX_SNAPSHOT_BYTES => match fs::read(&pending.path) {
            Ok(b) => (true, b),
            Err(_) => (true, Vec::new()),
        },
        Ok(_) => return,
        Err(_) => (false, Vec::new()),
    };

    if pending.existed_before == existed_after && pending.before_bytes == after_bytes {
        return;
    }

    // Drop any stale redo tail once new edits are committed after an undo.
    let _ = conn.execute(
        "DELETE FROM session_snapshots WHERE session_id = ?1 AND undone = 1",
        params![session_id],
    );

    let before_opt: Option<&[u8]> = if pending.existed_before {
        Some(&pending.before_bytes)
    } else {
        None
    };
    let after_opt: Option<&[u8]> = if existed_after {
        Some(&after_bytes)
    } else {
        None
    };

    let _ = conn.execute(
        "INSERT INTO session_snapshots
         (session_id, turn_seq, file_path, existed_before, before_content, existed_after, after_content, undone, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)",
        params![
            session_id,
            turn_seq,
            pending.path.display().to_string(),
            if pending.existed_before { 1 } else { 0 },
            before_opt,
            if existed_after { 1 } else { 0 },
            after_opt,
            now_unix_secs()
        ],
    );
}

pub fn undo_last_turn(
    conn: &Connection,
    session_id: &str,
) -> std::result::Result<Vec<String>, String> {
    let target_turn: Option<i64> = conn
        .query_row(
            "SELECT MAX(turn_seq) FROM session_snapshots WHERE session_id = ?1 AND undone = 0",
            params![session_id],
            |r| r.get(0),
        )
        .unwrap_or(None);

    let Some(turn) = target_turn else {
        return Err("Nothing to undo in this session.".to_string());
    };

    let mut stmt = conn
        .prepare(
            "SELECT id, file_path, existed_before, before_content
             FROM session_snapshots
             WHERE session_id = ?1 AND turn_seq = ?2 AND undone = 0
             ORDER BY id DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows: Vec<(i64, String, i64, Option<Vec<u8>>)> = stmt
        .query_map(params![session_id, turn], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut actions = Vec::new();
    for (id, file_path, existed_before, before_bytes) in rows {
        let path = Path::new(&file_path);
        if existed_before != 0 {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(path, before_bytes.as_deref().unwrap_or(&[]))
                .map_err(|e| format!("Failed restoring {file_path}: {e}"))?;
            actions.push(format!("restored {file_path}"));
        } else if path.exists() {
            fs::remove_file(path).map_err(|e| format!("Failed removing {file_path}: {e}"))?;
            actions.push(format!("removed {file_path}"));
        }
        let _ = conn.execute(
            "UPDATE session_snapshots SET undone = 1 WHERE id = ?1",
            params![id],
        );
    }
    Ok(actions)
}

pub fn redo_next_turn(
    conn: &Connection,
    session_id: &str,
) -> std::result::Result<Vec<String>, String> {
    let target_turn: Option<i64> = conn
        .query_row(
            "SELECT MIN(turn_seq) FROM session_snapshots WHERE session_id = ?1 AND undone = 1",
            params![session_id],
            |r| r.get(0),
        )
        .unwrap_or(None);

    let Some(turn) = target_turn else {
        return Err("Nothing to redo in this session.".to_string());
    };

    let mut stmt = conn
        .prepare(
            "SELECT id, file_path, existed_after, after_content
             FROM session_snapshots
             WHERE session_id = ?1 AND turn_seq = ?2 AND undone = 1
             ORDER BY id ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows: Vec<(i64, String, i64, Option<Vec<u8>>)> = stmt
        .query_map(params![session_id, turn], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut actions = Vec::new();
    for (id, file_path, existed_after, after_bytes) in rows {
        let path = Path::new(&file_path);
        if existed_after != 0 {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(path, after_bytes.as_deref().unwrap_or(&[]))
                .map_err(|e| format!("Failed reapplying {file_path}: {e}"))?;
            actions.push(format!("reapplied {file_path}"));
        } else if path.exists() {
            fs::remove_file(path).map_err(|e| format!("Failed removing {file_path}: {e}"))?;
            actions.push(format!("deleted {file_path}"));
        }
        let _ = conn.execute(
            "UPDATE session_snapshots SET undone = 0 WHERE id = ?1",
            params![id],
        );
    }
    Ok(actions)
}

pub fn build_workspace_diff(cwd: &Path, conn: &Connection, session_id: Option<&str>) -> String {
    if let Ok(out) = Command::new("git")
        .args(["diff", "--no-ext-diff", "--color=never"])
        .current_dir(cwd)
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !txt.is_empty() {
                return txt;
            }
        }
    }

    if let Some(sid) = session_id {
        if let Ok(mut stmt) = conn.prepare(
            "SELECT file_path, existed_before, before_content, after_content
             FROM session_snapshots
             WHERE session_id = ?1 AND undone = 0
             ORDER BY id DESC LIMIT 10",
        ) {
            let mut out = String::new();
            if let Ok(rows) = stmt.query_map(params![sid], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<Vec<u8>>>(2)?,
                    r.get::<_, Option<Vec<u8>>>(3)?,
                ))
            }) {
                for (path, existed_before, before_b, after_b) in rows.flatten() {
                    out.push_str(&format!("--- a/{path}\n+++ b/{path}\n"));
                    let old_s = before_b
                        .as_deref()
                        .map(|b| String::from_utf8_lossy(b).into_owned())
                        .unwrap_or_default();
                    let new_s = after_b
                        .as_deref()
                        .map(|b| String::from_utf8_lossy(b).into_owned())
                        .unwrap_or_default();
                    if existed_before == 0 {
                        for line in new_s.lines().take(60) {
                            out.push_str(&format!("+{line}\n"));
                        }
                    } else {
                        for line in old_s.lines().take(30) {
                            if !new_s.lines().any(|n| n == line) {
                                out.push_str(&format!("-{line}\n"));
                            }
                        }
                        for line in new_s.lines().take(30) {
                            if !old_s.lines().any(|o| o == line) {
                                out.push_str(&format!("+{line}\n"));
                            }
                        }
                    }
                }
            }
            if !out.trim().is_empty() {
                return out;
            }
        }
    }

    "No uncommitted changes or session edits to diff.".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryStore;

    #[test]
    fn snapshot_undo_and_redo_restore_exact_file_bytes() {
        let store = MemoryStore::open_in_memory().unwrap();
        let tmp = std::env::temp_dir().join(format!("terminos_snap_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let target = tmp.join("sample.txt");
        fs::write(&target, "v1 content\n").unwrap();

        let pending = prepare_before_edit(&tmp, "sample.txt").unwrap();
        fs::write(&target, "v2 mutated\n").unwrap();
        commit_after_edit(store.conn(), "ses-test", 1, pending);

        let undone = undo_last_turn(store.conn(), "ses-test").unwrap();
        assert_eq!(undone.len(), 1);
        assert_eq!(fs::read_to_string(&target).unwrap(), "v1 content\n");

        let redone = redo_next_turn(store.conn(), "ses-test").unwrap();
        assert_eq!(redone.len(), 1);
        assert_eq!(fs::read_to_string(&target).unwrap(), "v2 mutated\n");

        let _ = fs::remove_dir_all(&tmp);
    }
}
