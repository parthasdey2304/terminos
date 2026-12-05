use rusqlite::{params, Connection, Result};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_CHUNK_CHARS: usize = 260;
pub const MAX_CHUNKS_PER_KIND: usize = 2;
pub const MAX_RECALLED_CHUNKS: usize = 5;
pub const MAX_MEMORY_CONTEXT_CHARS: usize = 1200;

#[derive(Debug, Clone)]
pub struct MemoryChunk {
    pub id: i64,
    #[allow(dead_code)]
    pub episode_id: i64,
    pub created_at: i64,
    pub cwd: String,
    pub chunk_kind: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub episode_count: usize,
    pub chunk_count: usize,
    pub db_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub num: usize,
    pub prompt: String,
    pub is_code: bool,
}

pub struct MemoryStore {
    conn: Connection,
}

impl MemoryStore {
    pub fn open_at(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            let _ = fs::create_dir_all(parent);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
            }
        }
        let conn = Connection::open(db_path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(db_path, fs::Permissions::from_mode(0o600));
        }
        Self::init_conn(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init_conn(conn)
    }

    fn init_conn(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "
            PRAGMA journal_mode = TRUNCATE;
            PRAGMA synchronous = NORMAL;
            PRAGMA cache_size = -512;
            PRAGMA temp_store = MEMORY;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS episodes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at INTEGER NOT NULL,
                cwd TEXT NOT NULL,
                user_prompt TEXT NOT NULL,
                commands_json TEXT NOT NULL,
                exit_code INTEGER NOT NULL,
                outcome TEXT NOT NULL,
                fix_commands_json TEXT NOT NULL DEFAULT '[]'
            );

            CREATE TABLE IF NOT EXISTS memory_chunks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                episode_id INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                cwd TEXT NOT NULL,
                chunk_kind TEXT NOT NULL,
                chunk_index INTEGER NOT NULL,
                content TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_memory_chunks_created ON memory_chunks(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_memory_chunks_episode ON memory_chunks(episode_id);

            CREATE TABLE IF NOT EXISTS prompt_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at INTEGER NOT NULL,
                prompt TEXT NOT NULL,
                is_code INTEGER NOT NULL DEFAULT 0
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS memory_chunks_fts USING fts5(
                content,
                cwd,
                chunk_kind,
                content='memory_chunks',
                content_rowid='id',
                tokenize='porter unicode61'
            );

            CREATE TRIGGER IF NOT EXISTS memory_chunks_ai AFTER INSERT ON memory_chunks BEGIN
                INSERT INTO memory_chunks_fts(rowid, content, cwd, chunk_kind)
                VALUES (new.id, new.content, new.cwd, new.chunk_kind);
            END;

            CREATE TRIGGER IF NOT EXISTS memory_chunks_ad AFTER DELETE ON memory_chunks BEGIN
                INSERT INTO memory_chunks_fts(memory_chunks_fts, rowid, content, cwd, chunk_kind)
                VALUES ('delete', old.id, old.content, old.cwd, old.chunk_kind);
            END;

            CREATE TRIGGER IF NOT EXISTS memory_chunks_au AFTER UPDATE ON memory_chunks BEGIN
                INSERT INTO memory_chunks_fts(memory_chunks_fts, rowid, content, cwd, chunk_kind)
                VALUES ('delete', old.id, old.content, old.cwd, old.chunk_kind);
                INSERT INTO memory_chunks_fts(rowid, content, cwd, chunk_kind)
                VALUES (new.id, new.content, new.cwd, new.chunk_kind);
            END;

            CREATE TABLE IF NOT EXISTS rate_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                model_id TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL,
                tokens INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_rate_events_model_ts
                ON rate_events(model_id, timestamp_ms);

            CREATE TABLE IF NOT EXISTS ecc_plugins (
                name TEXT PRIMARY KEY,
                path TEXT NOT NULL,
                source_url TEXT NOT NULL DEFAULT '',
                enabled INTEGER NOT NULL DEFAULT 1,
                installed_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS ecc_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                trigger_type TEXT NOT NULL DEFAULT 'manual',
                globs TEXT NOT NULL DEFAULT '',
                source_scope TEXT NOT NULL DEFAULT 'global',
                plugin_name TEXT NOT NULL DEFAULT 'ecc',
                file_path TEXT NOT NULL UNIQUE,
                mtime INTEGER NOT NULL DEFAULT 0,
                enabled INTEGER NOT NULL DEFAULT 1
            );

            CREATE INDEX IF NOT EXISTS idx_ecc_items_kind_name
                ON ecc_items(kind, name);

            CREATE TABLE IF NOT EXISTS eval_runs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                suite_name TEXT NOT NULL,
                model_id TEXT NOT NULL,
                trials INTEGER NOT NULL,
                pass_at_1 REAL NOT NULL,
                pass_at_k REAL NOT NULL,
                pass_pow_k REAL NOT NULL,
                avg_ms INTEGER NOT NULL,
                total_tokens INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                cwd TEXT NOT NULL,
                provider TEXT NOT NULL,
                model TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                total_tokens INTEGER NOT NULL DEFAULT 0,
                turn_count INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_sessions_updated ON sessions(updated_at DESC);

            CREATE TABLE IF NOT EXISTS session_messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_session_messages_sid
                ON session_messages(session_id, id);

            CREATE TABLE IF NOT EXISTS session_snapshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                turn_seq INTEGER NOT NULL,
                file_path TEXT NOT NULL,
                existed_before INTEGER NOT NULL,
                before_content BLOB,
                existed_after INTEGER NOT NULL,
                after_content BLOB,
                undone INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_session_snapshots_sid
                ON session_snapshots(session_id, turn_seq, id);

            CREATE TABLE IF NOT EXISTS prompt_stash (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                cwd TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_episode(
        &mut self,
        cwd: &str,
        user_prompt: &str,
        commands: &[String],
        exit_code: i32,
        outcome: &str,
        stdout: &str,
        stderr: &str,
        fix_commands: &[String],
        fix_exit_code: Option<i32>,
    ) -> Result<i64> {
        let now = now_unix_secs();
        self.record_episode_at(
            now,
            cwd,
            user_prompt,
            commands,
            exit_code,
            outcome,
            stdout,
            stderr,
            fix_commands,
            fix_exit_code,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_episode_at(
        &mut self,
        timestamp_secs: i64,
        cwd: &str,
        user_prompt: &str,
        commands: &[String],
        exit_code: i32,
        outcome: &str,
        stdout: &str,
        stderr: &str,
        fix_commands: &[String],
        fix_exit_code: Option<i32>,
    ) -> Result<i64> {
        let cmds_json = serde_json::to_string(commands).unwrap_or_else(|_| "[]".to_string());
        let fix_json = serde_json::to_string(fix_commands).unwrap_or_else(|_| "[]".to_string());

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO episodes (created_at, cwd, user_prompt, commands_json, exit_code, outcome, fix_commands_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                timestamp_secs,
                cwd,
                truncate_chars(user_prompt, 300),
                cmds_json,
                exit_code,
                outcome,
                fix_json
            ],
        )?;
        let episode_id = tx.last_insert_rowid();

        let action_summary = format!(
            "Q: {} | CMD: {} | {}",
            compact_line(user_prompt, 220),
            compact_line(&commands.join("; "), 140),
            outcome
        );
        insert_chunks_for_kind(
            &tx,
            episode_id,
            timestamp_secs,
            cwd,
            "action",
            &action_summary,
        )?;

        let clean_out = strip_ansi(stdout);
        if !clean_out.trim().is_empty() {
            insert_chunks_for_kind(&tx, episode_id, timestamp_secs, cwd, "output", &clean_out)?;
        }

        let clean_err = strip_ansi(stderr);
        if exit_code != 0 || !clean_err.trim().is_empty() {
            let err_text = if clean_err.trim().is_empty() {
                format!("exit={exit_code}")
            } else {
                format!("exit={exit_code}: {clean_err}")
            };
            insert_chunks_for_kind(&tx, episode_id, timestamp_secs, cwd, "error", &err_text)?;
        }

        if !fix_commands.is_empty() {
            let fix_text = format!(
                "fix_cmd: {} -> exit={}",
                compact_line(&fix_commands.join("; "), 180),
                fix_exit_code.unwrap_or(-1)
            );
            insert_chunks_for_kind(&tx, episode_id, timestamp_secs, cwd, "fix", &fix_text)?;
        }

        tx.commit()?;
        Ok(episode_id)
    }

    pub fn recall_chunks(&self, query: &str, cwd: &str, limit: usize) -> Result<Vec<MemoryChunk>> {
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        let fts_query = build_fts_query(query, cwd);
        if !fts_query.is_empty() {
            let mut stmt = self.conn.prepare(
                "SELECT m.id, m.episode_id, m.created_at, m.cwd, m.chunk_kind, m.content
                 FROM memory_chunks_fts f
                 JOIN memory_chunks m ON m.id = f.rowid
                 WHERE memory_chunks_fts MATCH ?1
                 ORDER BY bm25(memory_chunks_fts) ASC, m.created_at DESC
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![fts_query, limit as i64], |row| {
                Ok(MemoryChunk {
                    id: row.get(0)?,
                    episode_id: row.get(1)?,
                    created_at: row.get(2)?,
                    cwd: row.get(3)?,
                    chunk_kind: row.get(4)?,
                    content: row.get(5)?,
                })
            })?;
            for item in rows.flatten() {
                if seen.insert(item.id) {
                    results.push(item);
                }
            }
        }

        if results.len() < limit {
            let remaining = (limit - results.len()).min(3);
            let mut stmt = self.conn.prepare(
                "SELECT id, episode_id, created_at, cwd, chunk_kind, content
                 FROM memory_chunks
                 ORDER BY id DESC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![(remaining + 2) as i64], |row| {
                Ok(MemoryChunk {
                    id: row.get(0)?,
                    episode_id: row.get(1)?,
                    created_at: row.get(2)?,
                    cwd: row.get(3)?,
                    chunk_kind: row.get(4)?,
                    content: row.get(5)?,
                })
            })?;
            for item in rows.flatten() {
                if results.len() >= limit {
                    break;
                }
                if seen.insert(item.id) {
                    results.push(item);
                }
            }
        }

        Ok(results)
    }

    pub fn recall_for_prompt(&self, query: &str, cwd: &str) -> String {
        let now = now_unix_secs();
        let chunks = match self.recall_chunks(query, cwd, MAX_RECALLED_CHUNKS) {
            Ok(c) => c,
            Err(_) => return String::new(),
        };
        if chunks.is_empty() {
            return String::new();
        }
        let mut out = String::new();
        for chunk in chunks {
            let age = format_relative_age(now - chunk.created_at);
            let line = format!(
                "- [{}|{}|{}] {}\n",
                age,
                chunk.chunk_kind,
                compact_cwd(&chunk.cwd),
                chunk.content
            );
            if out.chars().count() + line.chars().count() > MAX_MEMORY_CONTEXT_CHARS {
                break;
            }
            out.push_str(&line);
        }
        out.trim_end().to_string()
    }

    pub fn list_recent_chunks(&self, limit: usize) -> Result<Vec<MemoryChunk>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, episode_id, created_at, cwd, chunk_kind, content
             FROM memory_chunks
             ORDER BY id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(MemoryChunk {
                id: row.get(0)?,
                episode_id: row.get(1)?,
                created_at: row.get(2)?,
                cwd: row.get(3)?,
                chunk_kind: row.get(4)?,
                content: row.get(5)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn record_prompt_history(&self, prompt: &str, is_code: bool) {
        let trimmed = prompt.trim();
        if trimmed.is_empty() {
            return;
        }
        let last: Option<String> = self
            .conn
            .query_row(
                "SELECT prompt FROM prompt_history ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .ok();
        if last.as_deref() == Some(trimmed) {
            return;
        }
        let now = now_unix_secs();
        let _ = self.conn.execute(
            "INSERT INTO prompt_history (created_at, prompt, is_code) VALUES (?1, ?2, ?3)",
            params![
                now,
                truncate_chars(trimmed, 400),
                if is_code { 1i64 } else { 0i64 }
            ],
        );
    }

    pub fn list_prompt_history(&self, limit: usize) -> Vec<HistoryEntry> {
        let Ok(mut stmt) = self
            .conn
            .prepare("SELECT id, prompt, is_code FROM prompt_history ORDER BY id DESC LIMIT ?1")
        else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![limit as i64], |r| {
            let id: i64 = r.get(0)?;
            let prompt: String = r.get(1)?;
            let is_code: i64 = r.get(2)?;
            Ok(HistoryEntry {
                num: id.max(1) as usize,
                prompt,
                is_code: is_code != 0,
            })
        }) else {
            return Vec::new();
        };
        let mut out: Vec<HistoryEntry> = rows.flatten().collect();
        out.reverse();
        out
    }

    pub fn get_prompt_history_by_num(&self, num: usize) -> Option<HistoryEntry> {
        self.conn
            .query_row(
                "SELECT id, prompt, is_code FROM prompt_history WHERE id = ?1",
                params![num as i64],
                |r| {
                    let id: i64 = r.get(0)?;
                    let prompt: String = r.get(1)?;
                    let is_code: i64 = r.get(2)?;
                    Ok(HistoryEntry {
                        num: id.max(1) as usize,
                        prompt,
                        is_code: is_code != 0,
                    })
                },
            )
            .ok()
    }

    pub fn recent_prompts(&self, limit: usize) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT prompt FROM prompt_history ORDER BY id DESC LIMIT ?1")
        {
            if let Ok(rows) =
                stmt.query_map(params![(limit * 2) as i64], |row| row.get::<_, String>(0))
            {
                for p in rows.flatten() {
                    let t = p.trim().to_string();
                    if !t.is_empty() && seen.insert(t.clone()) {
                        out.push(t);
                        if out.len() >= limit {
                            break;
                        }
                    }
                }
            }
        }
        if out.is_empty() {
            if let Ok(mut stmt) = self
                .conn
                .prepare("SELECT user_prompt FROM episodes ORDER BY id DESC LIMIT ?1")
            {
                if let Ok(rows) =
                    stmt.query_map(params![(limit * 2) as i64], |row| row.get::<_, String>(0))
                {
                    for p in rows.flatten() {
                        let t = p.trim().to_string();
                        if !t.is_empty() && seen.insert(t.clone()) {
                            out.push(t);
                            if out.len() >= limit {
                                break;
                            }
                        }
                    }
                }
            }
        }
        // Chronological order (oldest -> newest) so `.iter().rev()` finds most recent first
        out.reverse();
        out
    }

    pub fn clear_memories(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "DELETE FROM memory_chunks;
             DELETE FROM episodes;
             INSERT INTO memory_chunks_fts(memory_chunks_fts) VALUES('rebuild');
             VACUUM;",
        )?;
        Ok(())
    }

    pub fn stats(&self, db_path: Option<&Path>) -> Result<MemoryStats> {
        let episode_count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM episodes", [], |r| r.get(0))?;
        let chunk_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM memory_chunks", [], |r| r.get(0))?;
        let db_bytes = db_path
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| m.len())
            .unwrap_or(0);
        Ok(MemoryStats {
            episode_count: episode_count.max(0) as usize,
            chunk_count: chunk_count.max(0) as usize,
            db_bytes,
        })
    }
}

fn insert_chunks_for_kind(
    tx: &rusqlite::Transaction<'_>,
    episode_id: i64,
    created_at: i64,
    cwd: &str,
    chunk_kind: &str,
    raw_text: &str,
) -> Result<()> {
    let chunks = split_into_small_chunks(raw_text, MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND);
    for (idx, content) in chunks.into_iter().enumerate() {
        tx.execute(
            "INSERT INTO memory_chunks (episode_id, created_at, cwd, chunk_kind, chunk_index, content)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![episode_id, created_at, cwd, chunk_kind, idx as i64, content],
        )?;
    }
    Ok(())
}

pub fn split_into_small_chunks(text: &str, max_chars: usize, max_chunks: usize) -> Vec<String> {
    if max_chars == 0 || max_chunks == 0 {
        return Vec::new();
    }
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = normalized.chars().collect();
    if chars.len() <= max_chars {
        return vec![normalized];
    }

    let mut chunks = Vec::new();
    if max_chunks == 1 {
        let head: String = chars[..max_chars.saturating_sub(3)].iter().collect();
        chunks.push(format!("{head}..."));
        return chunks;
    }

    let mut start = 0;
    while start < chars.len() && chunks.len() < max_chunks {
        let is_last_slot = chunks.len() + 1 == max_chunks;
        if is_last_slot && chars.len() - start > max_chars {
            // Keep tail of output/error in final chunk so root-cause errors at end are preserved!
            let tail_len = max_chars.saturating_sub(3);
            let tail: String = chars[chars.len() - tail_len..].iter().collect();
            chunks.push(format!("...{tail}"));
            break;
        }
        let end = (start + max_chars).min(chars.len());
        let piece: String = chars[start..end].iter().collect();
        chunks.push(piece);
        start = end;
    }
    chunks
}

fn compact_line(text: &str, max_chars: usize) -> String {
    let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate_chars(&normalized, max_chars)
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        text.to_string()
    } else if max_chars <= 3 {
        chars[..max_chars].iter().collect()
    } else {
        let mut s: String = chars[..max_chars - 3].iter().collect();
        s.push_str("...");
        s
    }
}

pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                for nc in chars.by_ref() {
                    if ('@'..='~').contains(&nc) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn build_fts_query(query: &str, cwd: &str) -> String {
    let stop: HashSet<&'static str> = [
        "the", "and", "for", "that", "this", "with", "into", "from", "please", "can", "you",
        "make", "file", "files", "run", "cmd", "just", "all", "are", "was", "have",
    ]
    .into_iter()
    .collect();

    let combined = format!(
        "{query} {}",
        Path::new(cwd)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
    );

    let mut terms = Vec::new();
    let mut seen = HashSet::new();
    for raw in combined.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        let tok = raw.trim().to_ascii_lowercase();
        if tok.len() < 2 || stop.contains(tok.as_str()) {
            continue;
        }
        if seen.insert(tok.clone()) {
            terms.push(format!("\"{tok}\""));
        }
        if terms.len() >= 6 {
            break;
        }
    }
    terms.join(" OR ")
}

fn compact_cwd(cwd: &str) -> String {
    Path::new(cwd)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(cwd)
        .to_string()
}

pub fn format_relative_age(secs: i64) -> String {
    let s = secs.max(0);
    if s < 60 {
        format!("{s}s ago")
    } else if s < 3600 {
        format!("{}m ago", s / 60)
    } else if s < 86_400 {
        format!("{}h ago", s / 3600)
    } else {
        format!("{}d ago", s / 86_400)
    }
}

pub fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunking_keeps_each_chunk_small_and_bounded() {
        let long_text = "alpha ".repeat(200);
        let chunks = split_into_small_chunks(&long_text, MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND);
        assert_eq!(chunks.len(), MAX_CHUNKS_PER_KIND);
        for c in &chunks {
            assert!(c.chars().count() <= MAX_CHUNK_CHARS);
        }
    }

    #[test]
    fn recalls_week_old_episode_and_caps_total_context() {
        let mut store = MemoryStore::open_in_memory().unwrap();
        let eight_days_ago = now_unix_secs() - 8 * 86_400;
        store
            .record_episode_at(
                eight_days_ago,
                "/home/user/nginx-app",
                "restart nginx service after config syntax error",
                &["systemctl restart nginx".to_string()],
                1,
                "fixed",
                "",
                "nginx: [emerg] unexpected end of file in /etc/nginx/nginx.conf",
                &["nginx -t && systemctl reload nginx".to_string()],
                Some(0),
            )
            .unwrap();

        // Add unrelated noise episodes
        for i in 0..10 {
            store
                .record_episode(
                    "/tmp/other",
                    &format!("list directory item {i}"),
                    &["ls -la".to_string()],
                    0,
                    "success",
                    "total 0",
                    "",
                    &[],
                    None,
                )
                .unwrap();
        }

        let recalled = store.recall_for_prompt("nginx config error fix", "/home/user/nginx-app");
        assert!(recalled.contains("8d ago"));
        assert!(recalled.contains("nginx"));
        assert!(recalled.chars().count() <= MAX_MEMORY_CONTEXT_CHARS);
    }

    #[test]
    fn fts_query_sanitizes_special_characters() {
        let mut store = MemoryStore::open_in_memory().unwrap();
        store
            .record_episode(
                "/tmp",
                "chmod files",
                &["chmod +x a.sh".to_string()],
                0,
                "success",
                "",
                "",
                &[],
                None,
            )
            .unwrap();
        // Should never panic or return SQL error on weird symbols
        let res = store.recall_chunks("a.sh --flag \"quote\" * : OR NOT -foo", "/tmp", 5);
        assert!(res.is_ok());
    }

    #[test]
    fn numbered_prompt_history_tracks_code_vs_gemini_and_recalls_by_id() {
        let store = MemoryStore::open_in_memory().unwrap();
        store.record_prompt_history("python main.py", true);
        store.record_prompt_history("please create a bun app of next.js right now", false);
        let list = store.list_prompt_history(10);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].num, 1);
        assert!(list[0].is_code);
        assert_eq!(list[1].num, 2);
        assert!(!list[1].is_code);

        let second = store.get_prompt_history_by_num(2).unwrap();
        assert_eq!(
            second.prompt,
            "please create a bun app of next.js right now"
        );
    }

    #[test]
    fn ecc_items_and_eval_runs_persist_cleanly() {
        let mut store = MemoryStore::open_in_memory().unwrap();
        store
            .upsert_ecc_plugin("ecc", "/tmp/ecc", "https://github.com/affaan-m/ECC", true)
            .unwrap();
        store
            .upsert_ecc_item(&EccItemRow {
                kind: "skill".to_string(),
                name: "tdd-workflow".to_string(),
                description: "Test-driven development workflow".to_string(),
                trigger_type: "on_demand".to_string(),
                globs: "".to_string(),
                source_scope: "global".to_string(),
                plugin_name: "ecc".to_string(),
                file_path: "/tmp/ecc/skills/tdd-workflow/SKILL.md".to_string(),
                mtime: 100,
                enabled: true,
            })
            .unwrap();

        let counts = store.ecc_counts();
        assert_eq!(counts.skills, 1);

        let hits = store.search_ecc_items(Some("skill"), "tdd", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "tdd-workflow");

        store
            .toggle_ecc_item("skill", "tdd-workflow", false)
            .unwrap();
        assert!(store.search_ecc_items(Some("skill"), "tdd", 5).is_empty());

        store
            .record_eval_run(
                "smoke",
                "gemini-3.5-flash-lite",
                3,
                0.67,
                1.0,
                0.33,
                450,
                800,
            )
            .unwrap();
        assert_eq!(store.list_recent_eval_runs(5).len(), 1);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EccItemRow {
    pub kind: String,
    pub name: String,
    pub description: String,
    pub trigger_type: String,
    pub globs: String,
    pub source_scope: String,
    pub plugin_name: String,
    pub file_path: String,
    pub mtime: i64,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EccPluginRow {
    pub name: String,
    pub path: String,
    pub source_url: String,
    pub enabled: bool,
    pub installed_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EccCounts {
    pub skills: usize,
    pub rules: usize,
    pub agents: usize,
    pub workflows: usize,
    pub plugins: usize,
}

#[derive(Debug, Clone)]
pub struct EvalRunRow {
    pub suite_name: String,
    pub model_id: String,
    pub trials: usize,
    pub pass_at_1: f64,
    pub pass_at_k: f64,
    pub pass_pow_k: f64,
    pub avg_ms: i64,
    #[allow(dead_code)]
    pub total_tokens: i64,
    #[allow(dead_code)]
    pub created_at: i64,
}

impl MemoryStore {
    pub fn upsert_ecc_plugin(
        &mut self,
        name: &str,
        path: &str,
        source_url: &str,
        enabled: bool,
    ) -> Result<()> {
        let now = now_unix_secs();
        self.conn.execute(
            "INSERT INTO ecc_plugins (name, path, source_url, enabled, installed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(name) DO UPDATE SET
               path = excluded.path,
               source_url = CASE WHEN excluded.source_url != '' THEN excluded.source_url ELSE ecc_plugins.source_url END",
            params![name, path, source_url, if enabled { 1 } else { 0 }, now],
        )?;
        Ok(())
    }

    pub fn list_ecc_plugins(&self) -> Vec<EccPluginRow> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT name, path, source_url, enabled, installed_at FROM ecc_plugins ORDER BY name ASC",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| {
            Ok(EccPluginRow {
                name: r.get(0)?,
                path: r.get(1)?,
                source_url: r.get(2)?,
                enabled: r.get::<_, i64>(3)? != 0,
                installed_at: r.get(4)?,
            })
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    pub fn toggle_ecc_plugin(&mut self, name: &str, enabled: bool) -> Result<usize> {
        let flag = if enabled { 1 } else { 0 };
        let updated = self.conn.execute(
            "UPDATE ecc_plugins SET enabled = ?1 WHERE LOWER(name) = LOWER(?2)",
            params![flag, name],
        )?;
        let _ = self.conn.execute(
            "UPDATE ecc_items SET enabled = ?1 WHERE LOWER(plugin_name) = LOWER(?2)",
            params![flag, name],
        );
        Ok(updated)
    }

    pub fn upsert_ecc_item(&mut self, item: &EccItemRow) -> Result<()> {
        self.conn.execute(
            "INSERT INTO ecc_items (kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(file_path) DO UPDATE SET
               kind = excluded.kind,
               name = excluded.name,
               description = excluded.description,
               trigger_type = excluded.trigger_type,
               globs = excluded.globs,
               source_scope = excluded.source_scope,
               plugin_name = excluded.plugin_name,
               mtime = excluded.mtime",
            params![
                item.kind,
                item.name,
                item.description,
                item.trigger_type,
                item.globs,
                item.source_scope,
                item.plugin_name,
                item.file_path,
                item.mtime,
                if item.enabled { 1 } else { 0 }
            ],
        )?;
        Ok(())
    }

    pub fn get_ecc_item(&self, kind: &str, name: &str) -> Option<EccItemRow> {
        self.conn
            .query_row(
                "SELECT kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled
                 FROM ecc_items
                 WHERE enabled = 1 AND LOWER(kind) = LOWER(?1) AND LOWER(name) = LOWER(?2)
                 ORDER BY CASE WHEN source_scope = 'project' THEN 0 WHEN source_scope = 'terminos' THEN 1 ELSE 2 END
                 LIMIT 1",
                params![kind, name],
                |r| {
                    Ok(EccItemRow {
                        kind: r.get(0)?,
                        name: r.get(1)?,
                        description: r.get(2)?,
                        trigger_type: r.get(3)?,
                        globs: r.get(4)?,
                        source_scope: r.get(5)?,
                        plugin_name: r.get(6)?,
                        file_path: r.get(7)?,
                        mtime: r.get(8)?,
                        enabled: r.get::<_, i64>(9)? != 0,
                    })
                },
            )
            .ok()
    }

    pub fn list_ecc_items(&self, kind: Option<&str>, limit: usize) -> Vec<EccItemRow> {
        let sql = if kind.is_some() {
            "SELECT kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled
             FROM ecc_items WHERE LOWER(kind) = LOWER(?1)
             ORDER BY CASE WHEN source_scope = 'project' THEN 0 WHEN source_scope = 'terminos' THEN 1 ELSE 2 END, name ASC
             LIMIT ?2"
        } else {
            "SELECT kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled
             FROM ecc_items
             ORDER BY CASE WHEN source_scope = 'project' THEN 0 WHEN source_scope = 'terminos' THEN 1 ELSE 2 END, kind ASC, name ASC
             LIMIT ?1"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return Vec::new();
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<EccItemRow> {
            Ok(EccItemRow {
                kind: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                trigger_type: r.get(3)?,
                globs: r.get(4)?,
                source_scope: r.get(5)?,
                plugin_name: r.get(6)?,
                file_path: r.get(7)?,
                mtime: r.get(8)?,
                enabled: r.get::<_, i64>(9)? != 0,
            })
        };
        if let Some(k) = kind {
            stmt.query_map(params![k, limit as i64], mapper)
                .map(|rows| rows.flatten().collect())
                .unwrap_or_default()
        } else {
            stmt.query_map(params![limit as i64], mapper)
                .map(|rows| rows.flatten().collect())
                .unwrap_or_default()
        }
    }

    pub fn search_ecc_items(
        &self,
        kind: Option<&str>,
        query: &str,
        limit: usize,
    ) -> Vec<EccItemRow> {
        let pattern = format!("%{}%", query.trim().to_ascii_lowercase());
        let sql = if kind.is_some() {
            "SELECT kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled
             FROM ecc_items
             WHERE enabled = 1 AND LOWER(kind) = LOWER(?1) AND (LOWER(name) LIKE ?2 OR LOWER(description) LIKE ?2)
             ORDER BY CASE WHEN source_scope = 'project' THEN 0 WHEN source_scope = 'terminos' THEN 1 ELSE 2 END,
                      CASE WHEN LOWER(name) LIKE ?2 THEN 0 ELSE 1 END, name ASC
             LIMIT ?3"
        } else {
            "SELECT kind, name, description, trigger_type, globs, source_scope, plugin_name, file_path, mtime, enabled
             FROM ecc_items
             WHERE enabled = 1 AND (LOWER(name) LIKE ?1 OR LOWER(description) LIKE ?1)
             ORDER BY CASE WHEN source_scope = 'project' THEN 0 WHEN source_scope = 'terminos' THEN 1 ELSE 2 END,
                      CASE WHEN LOWER(name) LIKE ?1 THEN 0 ELSE 1 END, name ASC
             LIMIT ?2"
        };
        let Ok(mut stmt) = self.conn.prepare(sql) else {
            return Vec::new();
        };
        let mapper = |r: &rusqlite::Row| -> rusqlite::Result<EccItemRow> {
            Ok(EccItemRow {
                kind: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                trigger_type: r.get(3)?,
                globs: r.get(4)?,
                source_scope: r.get(5)?,
                plugin_name: r.get(6)?,
                file_path: r.get(7)?,
                mtime: r.get(8)?,
                enabled: r.get::<_, i64>(9)? != 0,
            })
        };
        if let Some(k) = kind {
            stmt.query_map(params![k, pattern, limit as i64], mapper)
                .map(|rows| rows.flatten().collect())
                .unwrap_or_default()
        } else {
            stmt.query_map(params![pattern, limit as i64], mapper)
                .map(|rows| rows.flatten().collect())
                .unwrap_or_default()
        }
    }

    pub fn toggle_ecc_item(&mut self, kind: &str, name: &str, enabled: bool) -> Result<usize> {
        self.conn.execute(
            "UPDATE ecc_items SET enabled = ?1 WHERE LOWER(kind) = LOWER(?2) AND LOWER(name) = LOWER(?3)",
            params![if enabled { 1 } else { 0 }, kind, name],
        )
    }

    pub fn ecc_counts(&self) -> EccCounts {
        let mut c = EccCounts::default();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT kind, COUNT(*) FROM ecc_items WHERE enabled = 1 GROUP BY kind")
        {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as usize))
            }) {
                for (kind, count) in rows.flatten() {
                    match kind.as_str() {
                        "skill" => c.skills = count,
                        "rule" => c.rules = count,
                        "agent" => c.agents = count,
                        "workflow" => c.workflows = count,
                        _ => {}
                    }
                }
            }
        }
        c.plugins = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM ecc_plugins WHERE enabled = 1",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0) as usize;
        c
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_eval_run(
        &mut self,
        suite_name: &str,
        model_id: &str,
        trials: usize,
        pass_at_1: f64,
        pass_at_k: f64,
        pass_pow_k: f64,
        avg_ms: i64,
        total_tokens: i64,
    ) -> Result<()> {
        let now = now_unix_secs();
        self.conn.execute(
            "INSERT INTO eval_runs (suite_name, model_id, trials, pass_at_1, pass_at_k, pass_pow_k, avg_ms, total_tokens, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                suite_name,
                model_id,
                trials as i64,
                pass_at_1,
                pass_at_k,
                pass_pow_k,
                avg_ms,
                total_tokens,
                now
            ],
        )?;
        Ok(())
    }

    pub fn list_recent_eval_runs(&self, limit: usize) -> Vec<EvalRunRow> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT suite_name, model_id, trials, pass_at_1, pass_at_k, pass_pow_k, avg_ms, total_tokens, created_at
             FROM eval_runs ORDER BY id DESC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![limit as i64], |r| {
            Ok(EvalRunRow {
                suite_name: r.get(0)?,
                model_id: r.get(1)?,
                trials: r.get::<_, i64>(2)? as usize,
                pass_at_1: r.get(3)?,
                pass_at_k: r.get(4)?,
                pass_pow_k: r.get(5)?,
                avg_ms: r.get(6)?,
                total_tokens: r.get(7)?,
                created_at: r.get(8)?,
            })
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }
}
