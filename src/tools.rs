use crate::config::{AccessMode, AgentMode, Config};
use crate::context::redact_secrets;
use crate::executor;
use crate::provider::ToolSpec;
use crate::safety::{assess_command, RiskLevel};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Component, Path, PathBuf};

pub const MAX_TOOL_OUTPUT_CHARS: usize = 8192;
const MAX_READ_LINES: usize = 250;
const MAX_GREP_MATCHES: usize = 80;
const MAX_GLOB_RESULTS: usize = 200;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Listed,
    GettingInfo,
    Working,
    SecurityCheck,
    CommitToGithub,
    Done,
    Failed,
    Skipped,
}

impl TodoStatus {
    pub fn badge(self) -> &'static str {
        match self {
            TodoStatus::Listed => "{listed}",
            TodoStatus::GettingInfo => "{getting info}",
            TodoStatus::Working => "{working}",
            TodoStatus::SecurityCheck => "{security check}",
            TodoStatus::CommitToGithub => "{commit to GitHub}",
            TodoStatus::Done => "{done}",
            TodoStatus::Failed => "{failed}",
            TodoStatus::Skipped => "{skipped}",
        }
    }

    pub fn from_str_loose(s: &str) -> Self {
        let norm = s
            .trim()
            .trim_matches('{')
            .trim_matches('}')
            .to_ascii_lowercase()
            .replace(['-', ' '], "_");
        match norm.as_str() {
            "getting_info" | "research" | "reading" | "investigating" => TodoStatus::GettingInfo,
            "working" | "in_progress" | "active" | "implementing" | "building" => {
                TodoStatus::Working
            }
            "security_check" | "security" | "audit" => TodoStatus::SecurityCheck,
            "commit_to_github" | "commit" | "pr" | "push" | "shipping" => {
                TodoStatus::CommitToGithub
            }
            "done" | "completed" | "complete" | "passed" => TodoStatus::Done,
            "failed" | "error" => TodoStatus::Failed,
            "skipped" | "skip" => TodoStatus::Skipped,
            _ => TodoStatus::Listed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoItem {
    pub title: String,
    pub status: TodoStatus,
}

#[derive(Debug, Clone, Default)]
pub struct AgentProgress {
    pub working_phase: String,
    pub working_detail: String,
    pub todos: Vec<TodoItem>,
    pub modified_files: Vec<String>,
}

impl AgentProgress {
    pub fn set_phase(&mut self, phase: &str, detail: &str) {
        self.working_phase = phase.trim().to_string();
        self.working_detail = detail.trim().to_string();
    }

    pub fn record_modified_file(&mut self, path: &str) {
        if !self.modified_files.iter().any(|f| f == path) {
            self.modified_files.push(path.to_string());
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub output: String,
    pub diff_lines: Vec<String>,
    pub is_error: bool,
    pub touched_file: Option<String>,
}

impl ToolOutcome {
    pub fn ok(output: impl Into<String>) -> Self {
        Self {
            output: truncate_chars(&output.into(), MAX_TOOL_OUTPUT_CHARS),
            diff_lines: Vec::new(),
            is_error: false,
            touched_file: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            output: truncate_chars(&msg.into(), MAX_TOOL_OUTPUT_CHARS),
            diff_lines: Vec::new(),
            is_error: true,
            touched_file: None,
        }
    }
}

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(24)).collect();
        out.push_str("\n...[truncated for RAM]");
        out
    }
}

pub fn builtin_tool_specs(mode: AgentMode) -> Vec<ToolSpec> {
    let mut tools = vec![
        ToolSpec {
            name: "read_file".to_string(),
            description: "Read a text file with optional 1-based inclusive line range (max 250 lines per call).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Relative or absolute path to file" },
                    "start_line": { "type": "integer", "description": "1-based start line (optional)" },
                    "end_line": { "type": "integer", "description": "1-based end line (optional)" }
                },
                "required": ["path"]
            }),
        },
        ToolSpec {
            name: "glob".to_string(),
            description: "Find project files matching a glob pattern (e.g. 'src/**/*.rs', '*.toml').".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": { "type": "string", "description": "Glob pattern" },
                    "path": { "type": "string", "description": "Optional base directory" }
                },
                "required": ["pattern"]
            }),
        },
        ToolSpec {
            name: "grep".to_string(),
            description: "Search for a text pattern across files in a directory or file.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": { "type": "string", "description": "Substring to search for" },
                    "path": { "type": "string", "description": "Optional file or directory path" },
                    "case_insensitive": { "type": "boolean", "description": "Ignore case" }
                },
                "required": ["pattern"]
            }),
        },
        ToolSpec {
            name: "todo_write".to_string(),
            description: "Update the live AI todo checklist displayed to the user. Statuses: listed, getting_info, working, security_check, commit_to_github, done, failed, skipped.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "items": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "title": { "type": "string" },
                                "status": { "type": "string" }
                            },
                            "required": ["title", "status"]
                        }
                    }
                },
                "required": ["items"]
            }),
        },
        ToolSpec {
            name: "set_working_phase".to_string(),
            description: "Update the live working phase banner (e.g. 'Getting info', 'Planning', 'Working', 'Security check', 'Commit to GitHub').".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "phase": { "type": "string" },
                    "detail": { "type": "string" }
                },
                "required": ["phase", "detail"]
            }),
        },
        ToolSpec {
            name: "security_scan".to_string(),
            description: "Run zero-skip security audit across the workspace (checks hardcoded secrets, .env gitignore, SQL interpolation, eval/HTML injection).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {}
            }),
        },
    ];

    if matches!(mode, AgentMode::SystemDesign | AgentMode::Build) {
        tools.push(ToolSpec {
            name: "save_system_design".to_string(),
            description: "Save a system design, implementation plan, and fundamentals graph markdown document inside docs/ (e.g. 'SYSTEM_DESIGN.md').".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "filename": { "type": "string", "description": "File name under docs/ (defaults to SYSTEM_DESIGN.md)" },
                    "content": { "type": "string", "description": "Full Markdown document including Mermaid fundamentals graph" }
                },
                "required": ["content"]
            }),
        });
    }

    if mode == AgentMode::Build {
        tools.push(ToolSpec {
            name: "write_file".to_string(),
            description: "Create or overwrite a file in the workspace.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["path", "content"]
            }),
        });
        tools.push(ToolSpec {
            name: "edit_file".to_string(),
            description: "Replace an exact unique target string in an existing file.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "target": { "type": "string" },
                    "replacement": { "type": "string" }
                },
                "required": ["path", "target", "replacement"]
            }),
        });
        tools.push(ToolSpec {
            name: "run_command".to_string(),
            description: "Execute a shell command in the current working directory (gated by safety & access mode).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "command": { "type": "string" }
                },
                "required": ["command"]
            }),
        });
    }

    tools
}

pub fn is_mutating_tool(name: &str) -> bool {
    matches!(name, "write_file" | "edit_file" | "run_command")
}

pub fn execute_builtin_tool(
    name: &str,
    args: &Value,
    cwd: &Path,
    cfg: &Config,
    progress: &mut AgentProgress,
) -> ToolOutcome {
    if matches!(cfg.agent_mode, AgentMode::Plan | AgentMode::SystemDesign) && is_mutating_tool(name)
    {
        return ToolOutcome::err(format!(
            "Tool '{name}' is disabled in {} mode. Switch to BUILD mode (/build) after Gate 1 plan approval.",
            cfg.agent_mode.display_name()
        ));
    }

    match name {
        "read_file" => exec_read_file(args, cwd),
        "write_file" => exec_write_file(args, cwd, cfg, progress),
        "edit_file" => exec_edit_file(args, cwd, cfg, progress),
        "glob" => exec_glob(args, cwd),
        "grep" => exec_grep(args, cwd),
        "run_command" => exec_run_command(args, cwd, cfg),
        "todo_write" => exec_todo_write(args, progress),
        "set_working_phase" => exec_set_working_phase(args, progress),
        "security_scan" => exec_security_scan(cwd, progress),
        "save_system_design" => exec_save_system_design(args, cwd, progress),
        _ => ToolOutcome::err(format!("Unknown built-in tool: {name}")),
    }
}

fn resolve_path(raw: &str, cwd: &Path) -> PathBuf {
    let p = Path::new(raw.trim());
    if p.is_absolute() {
        clean_path(p)
    } else {
        clean_path(&cwd.join(p))
    }
}

fn clean_path(path: &Path) -> PathBuf {
    let mut stack = Vec::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(stack.last(), Some(Component::Normal(_))) {
                    stack.pop();
                } else {
                    stack.push(comp);
                }
            }
            other => stack.push(other),
        }
    }
    stack.iter().collect()
}

fn is_within_cwd(target: &Path, cwd: &Path) -> bool {
    let norm_target = clean_path(target);
    let norm_cwd = clean_path(cwd);
    norm_target.starts_with(&norm_cwd)
}

fn confirm_action(prompt_text: &str, cfg: &Config) -> bool {
    if cfg.access_mode == AccessMode::AutoPilot {
        return true;
    }
    eprint!("{prompt_text}");
    let _ = io::stderr().flush();
    let mut ans = String::new();
    if io::stdin().lock().read_line(&mut ans).is_err() {
        return false;
    }
    let norm = ans.trim().to_ascii_lowercase();
    norm == "y" || norm == "yes"
}

fn check_write_safety(target: &Path, cwd: &Path, cfg: &Config) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.file_type().is_symlink() {
            return Err(format!(
                "Refusing to write to symlinked path: {}",
                target.display()
            ));
        }
    }
    if !is_within_cwd(target, cwd)
        && !confirm_action(
            &format!(
                "[safety] write outside workspace ({}) — proceed? [y/N]: ",
                target.display()
            ),
            cfg,
        )
    {
        return Err("User declined write outside workspace.".to_string());
    }
    Ok(())
}

fn exec_read_file(args: &Value, cwd: &Path) -> ToolOutcome {
    let Some(raw_path) = args.get("path").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'path'");
    };
    let path = resolve_path(raw_path, cwd);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => return ToolOutcome::err(format!("Failed to read {}: {e}", path.display())),
    };
    if bytes.iter().take(512).any(|&b| b == 0) {
        return ToolOutcome::err(format!("{} appears to be a binary file.", path.display()));
    }
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    let start = args
        .get("start_line")
        .and_then(|v| v.as_u64())
        .map(|n| n.max(1) as usize)
        .unwrap_or(1);
    let default_end = (start + MAX_READ_LINES - 1).min(total.max(1));
    let end = args
        .get("end_line")
        .and_then(|v| v.as_u64())
        .map(|n| (n as usize).min(start + MAX_READ_LINES - 1))
        .unwrap_or(default_end)
        .min(total);

    if total == 0 {
        return ToolOutcome::ok(format!("File {} is empty (0 lines).", path.display()));
    }
    if start > total {
        return ToolOutcome::err(format!(
            "start_line {start} exceeds total lines ({total}) in {}",
            path.display()
        ));
    }

    let mut out = format!(
        "File: {} (lines {start}-{end} of {total})\n",
        path.display()
    );
    for (idx, line) in lines[start - 1..end].iter().enumerate() {
        out.push_str(&format!("{:>4} | {line}\n", start + idx));
    }
    ToolOutcome::ok(redact_secrets(&out))
}

fn exec_write_file(
    args: &Value,
    cwd: &Path,
    cfg: &Config,
    progress: &mut AgentProgress,
) -> ToolOutcome {
    let Some(raw_path) = args.get("path").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'path'");
    };
    let Some(content) = args.get("content").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'content'");
    };
    let path = resolve_path(raw_path, cwd);
    if let Err(msg) = check_write_safety(&path, cwd, cfg) {
        return ToolOutcome::err(msg);
    }

    let old = fs::read_to_string(&path).unwrap_or_default();
    if let Some(parent) = path.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return ToolOutcome::err(format!("Failed to create parent directory: {e}"));
        }
    }
    if let Err(e) = fs::write(&path, content) {
        return ToolOutcome::err(format!("Failed to write {}: {e}", path.display()));
    }

    let rel = path
        .strip_prefix(cwd)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| path.display().to_string());
    progress.record_modified_file(&rel);

    let diff_lines = compact_diff_lines(&old, content, 16);
    let line_count = content.lines().count();
    ToolOutcome {
        output: format!("Wrote {rel} ({line_count} lines)."),
        diff_lines,
        is_error: false,
        touched_file: Some(rel),
    }
}

fn exec_edit_file(
    args: &Value,
    cwd: &Path,
    cfg: &Config,
    progress: &mut AgentProgress,
) -> ToolOutcome {
    let Some(raw_path) = args.get("path").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'path'");
    };
    let Some(target) = args.get("target").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'target'");
    };
    let Some(replacement) = args.get("replacement").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'replacement'");
    };
    let path = resolve_path(raw_path, cwd);
    if let Err(msg) = check_write_safety(&path, cwd, cfg) {
        return ToolOutcome::err(msg);
    }

    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => return ToolOutcome::err(format!("Failed to read {}: {e}", path.display())),
    };
    let count = content.matches(target).count();
    if count == 0 {
        return ToolOutcome::err(format!("Target text not found in {}", path.display()));
    }
    if count > 1 {
        return ToolOutcome::err(format!(
            "Target text matched {count} times in {}; provide more surrounding context.",
            path.display()
        ));
    }

    let updated = content.replacen(target, replacement, 1);
    if let Err(e) = fs::write(&path, &updated) {
        return ToolOutcome::err(format!("Failed to write {}: {e}", path.display()));
    }

    let rel = path
        .strip_prefix(cwd)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| path.display().to_string());
    progress.record_modified_file(&rel);

    let diff_lines = compact_diff_lines(target, replacement, 16);
    ToolOutcome {
        output: format!("Edited {rel} cleanly."),
        diff_lines,
        is_error: false,
        touched_file: Some(rel),
    }
}

pub fn compact_diff_lines(old: &str, new: &str, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for l in old.lines().take(max_lines / 2) {
        lines.push(format!("- {l}"));
    }
    for l in new.lines().take(max_lines / 2) {
        lines.push(format!("+ {l}"));
    }
    lines
}

fn should_skip_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".next" | "dist" | "build" | "__pycache__"
    )
}

fn walk_files(root: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut list: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    list.sort();
    for path in list {
        if out.len() >= limit {
            break;
        }
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if path.is_dir() {
            if !should_skip_dir(name) {
                walk_files(&path, out, limit);
            }
        } else {
            out.push(path);
        }
    }
}

pub fn glob_matches(pattern: &str, candidate: &str) -> bool {
    let pat = pattern.replace('\\', "/");
    let text = candidate.replace('\\', "/");
    glob_match_bytes(pat.as_bytes(), text.as_bytes())
}

fn glob_match_bytes(pat: &[u8], text: &[u8]) -> bool {
    if pat.is_empty() {
        return text.is_empty();
    }
    if pat.starts_with(b"**/") {
        let rest = &pat[3..];
        if glob_match_bytes(rest, text) {
            return true;
        }
        for i in 0..text.len() {
            if text[i] == b'/' && glob_match_bytes(rest, &text[i + 1..]) {
                return true;
            }
        }
        return false;
    }
    match pat[0] {
        b'*' => {
            if pat.len() > 1 && pat[1] == b'*' {
                return glob_match_bytes(&pat[1..], text);
            }
            if glob_match_bytes(&pat[1..], text) {
                return true;
            }
            !text.is_empty() && text[0] != b'/' && glob_match_bytes(pat, &text[1..])
        }
        b'?' => !text.is_empty() && text[0] != b'/' && glob_match_bytes(&pat[1..], &text[1..]),
        ch => !text.is_empty() && text[0] == ch && glob_match_bytes(&pat[1..], &text[1..]),
    }
}

fn exec_glob(args: &Value, cwd: &Path) -> ToolOutcome {
    let Some(pattern) = args.get("pattern").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'pattern'");
    };
    let base = args
        .get("path")
        .and_then(|v| v.as_str())
        .map(|p| resolve_path(p, cwd))
        .unwrap_or_else(|| cwd.to_path_buf());
    let mut files = Vec::new();
    walk_files(&base, &mut files, 1200);
    let mut matched = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(&base)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| f.to_string_lossy().replace('\\', "/"));
        if glob_matches(pattern, &rel) {
            matched.push(rel);
            if matched.len() >= MAX_GLOB_RESULTS {
                break;
            }
        }
    }
    if matched.is_empty() {
        ToolOutcome::ok("(no matching files)")
    } else {
        ToolOutcome::ok(matched.join("\n"))
    }
}

fn exec_grep(args: &Value, cwd: &Path) -> ToolOutcome {
    let Some(pattern) = args.get("pattern").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'pattern'");
    };
    let case_insensitive = args
        .get("case_insensitive")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let target = args
        .get("path")
        .and_then(|v| v.as_str())
        .map(|p| resolve_path(p, cwd))
        .unwrap_or_else(|| cwd.to_path_buf());

    let mut files = Vec::new();
    if target.is_file() {
        files.push(target.clone());
    } else {
        walk_files(&target, &mut files, 1000);
    }

    let needle_lower = pattern.to_ascii_lowercase();
    let mut hits = Vec::new();
    for file in files {
        if hits.len() >= MAX_GREP_MATCHES {
            break;
        }
        let Ok(bytes) = fs::read(&file) else {
            continue;
        };
        if bytes.iter().take(256).any(|&b| b == 0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let rel = file
            .strip_prefix(cwd)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| file.display().to_string());
        for (idx, line) in text.lines().enumerate() {
            let found = if case_insensitive {
                line.to_ascii_lowercase().contains(&needle_lower)
            } else {
                line.contains(pattern)
            };
            if found {
                hits.push(format!("{rel}:{}: {}", idx + 1, line.trim()));
                if hits.len() >= MAX_GREP_MATCHES {
                    break;
                }
            }
        }
    }

    if hits.is_empty() {
        ToolOutcome::ok("(no matches)")
    } else {
        ToolOutcome::ok(redact_secrets(&hits.join("\n")))
    }
}

fn exec_run_command(args: &Value, cwd: &Path, cfg: &Config) -> ToolOutcome {
    let Some(raw_cmd) = args.get("command").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'command'");
    };
    #[cfg(windows)]
    let translated = crate::win_translate::translate_linux_to_windows(raw_cmd);
    #[cfg(windows)]
    let cmd: &str = translated.as_deref().unwrap_or(raw_cmd);
    #[cfg(not(windows))]
    let cmd: &str = raw_cmd;

    if let RiskLevel::HighRisk(reasons) = assess_command(raw_cmd, cwd) {
        if !confirm_action(
            &format!(
                "[safety] high-risk ({}) — execute `{raw_cmd}`? [y/N]: ",
                reasons.join(", ")
            ),
            cfg,
        ) {
            return ToolOutcome::err("User declined high-risk command.");
        }
    }
    if cmd != raw_cmd {
        if let RiskLevel::HighRisk(reasons) = assess_command(cmd, cwd) {
            if !confirm_action(
                &format!(
                    "[safety] high-risk ({}) — execute `{cmd}`? [y/N]: ",
                    reasons.join(", ")
                ),
                cfg,
            ) {
                return ToolOutcome::err("User declined high-risk command.");
            }
        }
    }

    match executor::run_command(cmd, cwd) {
        Ok(res) => {
            let body = format!(
                "exit_code: {}\nstdout:\n{}\nstderr:\n{}",
                res.exit_code,
                redact_secrets(&res.stdout),
                redact_secrets(&res.stderr)
            );
            if res.exit_code == 0 {
                ToolOutcome::ok(body)
            } else {
                ToolOutcome {
                    output: truncate_chars(&body, MAX_TOOL_OUTPUT_CHARS),
                    diff_lines: Vec::new(),
                    is_error: true,
                    touched_file: None,
                }
            }
        }
        Err(e) => ToolOutcome::err(format!("Failed to run command: {e}")),
    }
}

fn exec_todo_write(args: &Value, progress: &mut AgentProgress) -> ToolOutcome {
    let Some(arr) = args.get("items").and_then(|v| v.as_array()) else {
        return ToolOutcome::err("Missing required array 'items'");
    };
    let mut items = Vec::with_capacity(arr.len());
    for entry in arr {
        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let status_raw = entry
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("listed");
        items.push(TodoItem {
            title,
            status: TodoStatus::from_str_loose(status_raw),
        });
    }
    progress.todos = items;
    ToolOutcome::ok(format!("Updated {} todo item(s).", progress.todos.len()))
}

fn exec_set_working_phase(args: &Value, progress: &mut AgentProgress) -> ToolOutcome {
    let phase = args
        .get("phase")
        .and_then(|v| v.as_str())
        .unwrap_or("Working");
    let detail = args.get("detail").and_then(|v| v.as_str()).unwrap_or("");
    progress.set_phase(phase, detail);
    ToolOutcome::ok(format!("Working phase: {phase} ({detail})"))
}

fn exec_security_scan(cwd: &Path, progress: &mut AgentProgress) -> ToolOutcome {
    progress.set_phase("Security check", "Running zero-skip security scan");
    let report = crate::security_audit::run_zero_skip_security_scan(cwd);
    let mut lines = report.format_lines("Zero-Skip Security Audit");
    lines.push(format!(
        "Gate verdict: {}",
        if report.passed() {
            "PASS"
        } else {
            "BLOCKED (CRITICAL/HIGH findings)"
        }
    ));
    ToolOutcome::ok(lines.join("\n"))
}

fn exec_save_system_design(args: &Value, cwd: &Path, progress: &mut AgentProgress) -> ToolOutcome {
    let Some(content) = args.get("content").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing required parameter 'content'");
    };
    let raw_name = args
        .get("filename")
        .and_then(|v| v.as_str())
        .unwrap_or("SYSTEM_DESIGN.md");
    let base_name: String = Path::new(raw_name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("SYSTEM_DESIGN.md")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let final_name = if base_name.is_empty() {
        "SYSTEM_DESIGN.md".to_string()
    } else if base_name.ends_with(".md") {
        base_name
    } else {
        format!("{base_name}.md")
    };

    let docs_dir = cwd.join("docs");
    if let Err(e) = fs::create_dir_all(&docs_dir) {
        return ToolOutcome::err(format!("Failed creating docs/: {e}"));
    }
    let target = docs_dir.join(&final_name);
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.file_type().is_symlink() {
            return ToolOutcome::err("Refusing symlinked docs target path.");
        }
    }
    if let Err(e) = fs::write(&target, content) {
        return ToolOutcome::err(format!("Failed writing {}: {e}", target.display()));
    }
    let rel = format!("docs/{final_name}");
    progress.record_modified_file(&rel);
    ToolOutcome {
        output: format!("Saved system design document to {rel}."),
        diff_lines: Vec::new(),
        is_error: false,
        touched_file: Some(rel),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn todo_status_maps_ecc_badges() {
        assert_eq!(TodoStatus::Listed.badge(), "{listed}");
        assert_eq!(
            TodoStatus::from_str_loose("getting info").badge(),
            "{getting info}"
        );
        assert_eq!(TodoStatus::from_str_loose("working").badge(), "{working}");
        assert_eq!(
            TodoStatus::from_str_loose("security check").badge(),
            "{security check}"
        );
        assert_eq!(
            TodoStatus::from_str_loose("commit to GitHub").badge(),
            "{commit to GitHub}"
        );
        assert_eq!(TodoStatus::from_str_loose("done").badge(), "{done}");
    }

    #[test]
    fn glob_matcher_handles_recursive_and_single_wildcards() {
        assert!(glob_matches("src/**/*.rs", "src/a/b.rs"));
        assert!(glob_matches("src/**/*.rs", "src/main.rs"));
        assert!(!glob_matches("src/*.rs", "src/a/b.rs"));
        assert!(glob_matches("Cargo.*", "Cargo.toml"));
    }

    #[test]
    fn plan_mode_blocks_mutating_tools_and_allows_read_grep() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_tools_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("note.txt");
        fs::write(&file, "line1\nhello world\nline3\n").unwrap();

        let mut cfg = Config {
            agent_mode: AgentMode::Plan,
            ..Default::default()
        };
        let mut progress = AgentProgress::default();
        let cwd = dir.clone();

        let blocked = execute_builtin_tool(
            "write_file",
            &json!({ "path": "note.txt", "content": "x" }),
            &cwd,
            &cfg,
            &mut progress,
        );
        assert!(blocked.is_error);
        assert!(blocked.output.contains("PLAN mode"));

        let read_res = execute_builtin_tool(
            "read_file",
            &json!({ "path": "note.txt", "start_line": 2, "end_line": 2 }),
            &cwd,
            &cfg,
            &mut progress,
        );
        assert!(!read_res.is_error);
        assert!(read_res.output.contains("hello world"));

        let grep_res = execute_builtin_tool(
            "grep",
            &json!({ "pattern": "hello" }),
            &cwd,
            &cfg,
            &mut progress,
        );
        assert!(!grep_res.is_error);
        assert!(grep_res.output.contains("note.txt:2: hello world"));

        cfg.agent_mode = AgentMode::Build;
        let edit_res = execute_builtin_tool(
            "edit_file",
            &json!({ "path": "note.txt", "target": "hello world", "replacement": "hello rust" }),
            &cwd,
            &cfg,
            &mut progress,
        );
        assert!(!edit_res.is_error);
        assert!(fs::read_to_string(&file).unwrap().contains("hello rust"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn system_design_mode_allows_security_scan_and_save_design_but_blocks_code_edits() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("terminos_sd_tools_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.rs"), "fn main() {}\n").unwrap();

        let cfg = Config {
            agent_mode: AgentMode::SystemDesign,
            ..Default::default()
        };
        let mut progress = AgentProgress::default();

        let blocked = execute_builtin_tool(
            "write_file",
            &json!({ "path": "main.rs", "content": "hacked" }),
            &dir,
            &cfg,
            &mut progress,
        );
        assert!(blocked.is_error);
        assert!(blocked.output.contains("SYSTEM DESIGN mode"));

        let sec = execute_builtin_tool("security_scan", &json!({}), &dir, &cfg, &mut progress);
        assert!(!sec.is_error);
        assert!(sec.output.contains("Gate verdict: PASS"));

        let saved = execute_builtin_tool(
            "save_system_design",
            &json!({ "filename": "SYSTEM_DESIGN.md", "content": "# Design\n" }),
            &dir,
            &cfg,
            &mut progress,
        );
        assert!(!saved.is_error);
        assert!(dir.join("docs").join("SYSTEM_DESIGN.md").is_file());

        let _ = fs::remove_dir_all(&dir);
    }
}
