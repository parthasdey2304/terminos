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
}
