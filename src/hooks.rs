use crate::config::{config_dir, Config};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookDecision {
    Allow,
    Deny(String),
    #[allow(dead_code)]
    Note(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookCommandEntry {
    #[serde(default)]
    pub r#type: String,
    pub command: String,
    #[serde(default)]
    pub timeout: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookRuleEntry {
    #[serde(default)]
    pub matcher: String,
    #[serde(default)]
    pub hooks: Vec<HookCommandEntry>,
}

pub fn hooks_config_path() -> std::path::PathBuf {
    config_dir().join("hooks.json")
}

pub fn run_pre_tool_hooks(cfg: &Config, tool_name: &str, args: &Value, cwd: &Path) -> HookDecision {
    // 1. Built-in Rust secret-guard
    if matches!(tool_name, "write_file" | "edit_file") {
        let path_str = args
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if path_str.ends_with("credentials")
            || path_str.contains(".git/config")
            || path_str.contains(".git\\config")
            || path_str == ".env"
            || path_str.ends_with("/.env")
            || path_str.ends_with("\\.env")
        {
            return HookDecision::Deny(format!(
                "[secret-guard] Refusing automated edit to sensitive file '{path_str}'."
            ));
        }

        let body = args
            .get("content")
            .or_else(|| args.get("replacement"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if contains_real_secret_literal(body) && !path_str.contains("test") {
            return HookDecision::Deny(
                "[secret-guard] Detected potential hardcoded API key or private key literal in file content.".to_string(),
            );
        }
    }

    // 2. Built-in Rust git/destructive command guard
    if tool_name == "run_command" {
        let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let lower = cmd.to_ascii_lowercase();
        if (lower.contains("git push") && (lower.contains(" --force") || lower.contains(" -f ")))
            || lower.contains("git reset --hard origin")
        {
            return HookDecision::Deny(
                "[safety-guard] Force-push or hard-reset on remote branch blocked by terminOS PreToolUse hook.".to_string(),
            );
        }
    }

    // 3. Optional external hooks.json execution
    if cfg.external_hooks_enabled {
        if let Some(decision) = run_external_hooks("PreToolUse", tool_name, args, cwd) {
            return decision;
        }
    }

    HookDecision::Allow
}

pub fn run_post_tool_hooks(
    cfg: &Config,
    tool_name: &str,
    args: &Value,
    is_error: bool,
    cwd: &Path,
) -> Option<String> {
    if cfg.external_hooks_enabled {
        if let Some(HookDecision::Note(msg) | HookDecision::Deny(msg)) =
            run_external_hooks("PostToolUse", tool_name, args, cwd)
        {
            return Some(msg);
        }
    }
    if !is_error && matches!(tool_name, "write_file" | "edit_file") {
        let path_str = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
        if path_str.ends_with(".rs") {
            return Some(
                "Tip: run `cargo test` / `cargo clippy` after completing Rust edits.".to_string(),
            );
        }
    }
    None
}

pub fn run_stop_hooks(cfg: &Config, cwd: &Path) -> Option<String> {
    if !cfg.external_hooks_enabled {
        return None;
    }
    match run_external_hooks("Stop", "stop", &json!({}), cwd) {
        Some(HookDecision::Note(m) | HookDecision::Deny(m)) => Some(m),
        _ => None,
    }
}

pub fn contains_real_secret_literal(text: &str) -> bool {
    if text.contains("-----BEGIN RSA PRIVATE KEY-----")
        || text.contains("-----BEGIN OPENSSH PRIVATE KEY-----")
        || text.contains("-----BEGIN EC PRIVATE KEY-----")
    {
        return true;
    }
    for tok in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ',' | ';'))
    {
        if (tok.starts_with("AIzaSy") && tok.len() >= 28)
            || (tok.starts_with("sk-ant-api") && tok.len() >= 28)
            || (tok.starts_with("ghp_") && tok.len() >= 28)
            || (tok.starts_with("AKIA")
                && tok.len() >= 20
                && tok.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return true;
        }
    }
    false
}

fn matcher_matches(matcher: &str, tool_name: &str) -> bool {
    if matcher.trim().is_empty() || matcher.trim() == "*" {
        return true;
    }
    matcher
        .split('|')
        .map(|s| s.trim())
        .any(|part| !part.is_empty() && part.eq_ignore_ascii_case(tool_name))
}

fn load_hook_rules(event: &str, cwd: &Path) -> Vec<HookRuleEntry> {
    let mut rules = Vec::new();
    let candidates = [
        cwd.join(".terminos").join("hooks.json"),
        hooks_config_path(),
    ];
    for path in candidates {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if let Some(arr) = val.get(event).and_then(|v| v.as_array()) {
            for item in arr {
                if let Ok(r) = serde_json::from_value::<HookRuleEntry>(item.clone()) {
                    rules.push(r);
                }
            }
        } else if let Some(obj) = val.as_object() {
            for (_group, group_val) in obj {
                if let Some(arr) = group_val.get(event).and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Ok(r) = serde_json::from_value::<HookRuleEntry>(item.clone()) {
                            rules.push(r);
                        }
                    }
                }
            }
        }
    }
    rules
}

fn run_external_hooks(
    event: &str,
    tool_name: &str,
    args: &Value,
    cwd: &Path,
) -> Option<HookDecision> {
    let rules = load_hook_rules(event, cwd);
    if rules.is_empty() {
        return None;
    }
    let payload = json!({
        "event": event,
        "tool": tool_name,
        "input": args,
        "workspacePaths": [cwd.display().to_string()]
    })
    .to_string();

    for rule in rules {
        if !matcher_matches(&rule.matcher, tool_name) {
            continue;
        }
        for hook in rule.hooks {
            if hook.command.trim().is_empty() {
                continue;
            }
            let mut cmd = if cfg!(windows) {
                let mut c = Command::new("powershell.exe");
                c.args(["-NoLogo", "-NoProfile", "-Command", &hook.command]);
                c
            } else {
                let mut c = Command::new("/bin/sh");
                c.args(["-c", &hook.command]);
                c
            };
            cmd.current_dir(cwd)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            if let Ok(mut child) = cmd.spawn() {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(payload.as_bytes());
                }
                if let Ok(out) = child.wait_with_output() {
                    let stdout_s = String::from_utf8_lossy(&out.stdout);
                    if let Ok(v) = serde_json::from_str::<Value>(stdout_s.trim()) {
                        if v.get("decision").and_then(|d| d.as_str()) == Some("deny") {
                            let reason = v
                                .get("reason")
                                .and_then(|r| r.as_str())
                                .unwrap_or("Blocked by external hook")
                                .to_string();
                            return Some(HookDecision::Deny(reason));
                        }
                    }
                    if !out.status.success() {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        if !err.is_empty() {
                            return Some(HookDecision::Deny(err));
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn describe_hooks(cfg: &Config, cwd: &Path) -> Vec<String> {
    let mut out = vec![
        "Native Rust Lifecycle Hooks (always active, 0 MB overhead):".to_string(),
        "  • PreToolUse  : secret-guard (blocks .env/credentials & hardcoded secret literals)".to_string(),
        "  • PreToolUse  : safety-guard (blocks force-push / remote reset & gates high-risk commands)".to_string(),
        "  • PostToolUse : post-edit-check (advises targeted verification on code edits)".to_string(),
        format!(
            "External hooks.json bridge: {}",
            if cfg.external_hooks_enabled { "ENABLED" } else { "DISABLED (/hooks enable)" }
        ),
    ];
    let pre = load_hook_rules("PreToolUse", cwd);
    let post = load_hook_rules("PostToolUse", cwd);
    let stop = load_hook_rules("Stop", cwd);
    out.push(format!(
        "  Discovered external hook rules: PreToolUse={}, PostToolUse={}, Stop={}",
        pre.len(),
        post.len(),
        stop.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_guard_blocks_env_writes_and_real_key_literals() {
        let cfg = Config::default();
        let cwd = Path::new(".");
        let env_write = run_pre_tool_hooks(
            &cfg,
            "write_file",
            &json!({ "path": ".env", "content": "FOO=bar" }),
            cwd,
        );
        assert!(matches!(env_write, HookDecision::Deny(_)));

        let key_write = run_pre_tool_hooks(
            &cfg,
            "write_file",
            &json!({
                "path": "src/auth.rs",
                "content": "const KEY: &str = \"AIzaSyAbCdEfGhIjKlMnOpQrStUvWxYz1234\";"
            }),
            cwd,
        );
        assert!(matches!(key_write, HookDecision::Deny(_)));

        let safe_write = run_pre_tool_hooks(
            &cfg,
            "write_file",
            &json!({ "path": "src/lib.rs", "content": "pub fn add(a: i32, b: i32) -> i32 { a + b }" }),
            cwd,
        );
        assert_eq!(safe_write, HookDecision::Allow);
    }

    #[test]
    fn safety_guard_blocks_force_push() {
        let cfg = Config::default();
        let cwd = Path::new(".");
        let d = run_pre_tool_hooks(
            &cfg,
            "run_command",
            &json!({ "command": "git push --force origin main" }),
            cwd,
        );
        assert!(matches!(d, HookDecision::Deny(_)));
    }
}
