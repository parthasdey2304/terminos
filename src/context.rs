use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_ENTRIES: usize = 35;
const MAX_SNAPSHOT_CHARS: usize = 1050;
const MAX_SESSION_CONTEXT_CHARS: usize = 950;

pub fn redact_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_was_bearer = false;
    for word in text.split_inclusive(char::is_whitespace) {
        let trimmed = word.trim();
        let lower = trimmed.to_ascii_lowercase();
        let ws = &word[trimmed.len()..];
        let is_prefixed_secret = (trimmed.starts_with("AIza") && trimmed.len() >= 16)
            || (trimmed.starts_with("sk-ant-") && trimmed.len() >= 16)
            || (trimmed.starts_with("sk-") && trimmed.len() >= 16)
            || (trimmed.starts_with("ghp_") && trimmed.len() >= 16)
            || (trimmed.starts_with("github_pat_") && trimmed.len() >= 20)
            || (trimmed.starts_with("xoxb-") && trimmed.len() >= 16);

        if prev_was_bearer && trimmed.len() >= 12 {
            out.push_str("[REDACTED_TOKEN]");
            out.push_str(ws);
            prev_was_bearer = false;
            continue;
        }
        prev_was_bearer = lower == "bearer";

        if is_prefixed_secret {
            out.push_str("[REDACTED_KEY]");
            out.push_str(ws);
        } else if (lower.contains("api_key=")
            || lower.contains("token=")
            || lower.contains("secret=")
            || lower.contains("password=")
            || trimmed.contains("AIza")
            || trimmed.contains("sk-ant-")
            || trimmed.contains("sk-"))
            && trimmed.contains('=')
        {
            let eq = word.find('=').unwrap_or(0);
            let ws_start = word.trim_end().len();
            out.push_str(&word[..=eq]);
            out.push_str("[REDACTED]");
            out.push_str(&word[ws_start..]);
        } else if let Some(idx) = trimmed
            .find("AIza")
            .or_else(|| trimmed.find("sk-ant-"))
            .or_else(|| trimmed.find("ghp_"))
        {
            if trimmed.len() - idx >= 16 {
                out.push_str(&trimmed[..idx]);
                out.push_str("[REDACTED_KEY]");
                out.push_str(ws);
            } else {
                out.push_str(word);
            }
        } else {
            out.push_str(word);
        }
    }
    out
}

pub fn read_terminal_session_context() -> String {
    let Ok(path) = env::var("TERMINOS_SESSION_LOG") else {
        return String::new();
    };
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return String::new();
    }
    let Ok(raw) = fs::read_to_string(trimmed_path) else {
        return String::new();
    };
    let clean = redact_secrets(raw.trim());
    if clean.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = clean.chars().collect();
    if chars.len() <= MAX_SESSION_CONTEXT_CHARS {
        clean
    } else {
        let tail: String = chars[chars.len() - (MAX_SESSION_CONTEXT_CHARS - 3)..]
            .iter()
            .collect();
        format!("...{tail}")
    }
}

fn read_distro_pretty_name() -> String {
    #[cfg(windows)]
    {
        format!("Windows (native/{})", env::consts::ARCH)
    }
    #[cfg(not(windows))]
    {
        if let Ok(content) = fs::read_to_string("/etc/os-release") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                    return rest.trim().trim_matches('"').to_string();
                }
            }
        }
        format!("{}/{}", env::consts::OS, env::consts::ARCH)
    }
}

fn find_git_info(cwd: &Path) -> String {
    let mut cur: Option<&Path> = Some(cwd);
    while let Some(dir) = cur {
        let git_path = dir.join(".git");
        if git_path.exists() {
            let head_path = if git_path.is_dir() {
                git_path.join("HEAD")
            } else {
                // Submodule/worktree .git file
                let raw = fs::read_to_string(&git_path).unwrap_or_default();
                if let Some(rel) = raw.trim().strip_prefix("gitdir:") {
                    let p = PathBuf::from(rel.trim());
                    if p.is_absolute() {
                        p.join("HEAD")
                    } else {
                        dir.join(p).join("HEAD")
                    }
                } else {
                    git_path.join("HEAD")
                }
            };
            let branch = fs::read_to_string(head_path)
                .ok()
                .map(|h| {
                    let t = h.trim();
                    if let Some(b) = t.strip_prefix("ref: refs/heads/") {
                        b.to_string()
                    } else {
                        t.chars().take(8).collect()
                    }
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "unknown".to_string());
            let scope = if dir == cwd {
                "here".to_string()
            } else {
                format!("parent:{}", dir.display())
            };
            return format!("yes({scope},branch={branch})");
        }
        cur = dir.parent();
    }
    "no".to_string()
}

pub fn extra_user_bin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let home = crate::config::home_dir();
    for sub in [".bun/bin", ".cargo/bin", ".local/bin"] {
        let p = home.join(sub);
        if p.is_dir() {
            dirs.push(p);
        }
    }
    #[cfg(windows)]
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("Terminos");
        if p.is_dir() {
            dirs.push(p);
        }
    }
    dirs
}

fn detect_available_tools() -> String {
    #[cfg(windows)]
    let candidates = [
        "git",
        "gh",
        "bun",
        "node",
        "npm",
        "npx",
        "cargo",
        "rustc",
        "python",
        "uv",
        "docker",
        "winget",
        "pwsh",
        "powershell",
    ];
    #[cfg(not(windows))]
    let candidates = [
        "git", "gh", "bun", "node", "npm", "npx", "cargo", "rustc", "python3", "uv", "docker",
    ];
    let mut search_dirs: Vec<PathBuf> = env::var_os("PATH")
        .map(|p| env::split_paths(&p).collect())
        .unwrap_or_default();
    for extra in extra_user_bin_dirs() {
        if !search_dirs.contains(&extra) {
            search_dirs.push(extra);
        }
    }

    let mut found = Vec::new();
    for tool in candidates {
        let present = search_dirs.iter().any(|dir| {
            #[cfg(windows)]
            {
                ["", ".exe", ".cmd", ".bat"]
                    .iter()
                    .any(|ext| dir.join(format!("{tool}{ext}")).is_file())
            }
            #[cfg(not(windows))]
            {
                dir.join(tool).is_file()
            }
        });
        if present {
            found.push(tool);
        }
    }
    if found.is_empty() {
        "none".to_string()
    } else {
        found.join(",")
    }
}

pub fn build_system_snapshot(cwd: &Path) -> String {
    let os = read_distro_pretty_name();
    let user = env::var("USER")
        .or_else(|_| env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string());
    let shell = env::var("SHELL")
        .or_else(|_| env::var("ComSpec"))
        .unwrap_or_else(|_| {
            if cfg!(windows) {
                "powershell.exe".to_string()
            } else {
                "/bin/sh".to_string()
            }
        });
    let exec_shell = if cfg!(windows) { "powershell" } else { "posix" };
    let git_info = find_git_info(cwd);
    let tools = detect_available_tools();

    let mut entries = Vec::new();
    if let Ok(read_dir) = fs::read_dir(cwd) {
        let mut names: Vec<(String, &'static str)> = Vec::new();
        for entry in read_dir.flatten() {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let marker = match entry.file_type() {
                Ok(ft) if ft.is_dir() => "d",
                Ok(ft) if ft.is_symlink() => "l",
                _ => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        if let Ok(meta) = entry.metadata() {
                            if meta.permissions().mode() & 0o111 != 0 {
                                "x"
                            } else {
                                "f"
                            }
                        } else {
                            "f"
                        }
                    }
                    #[cfg(not(unix))]
                    {
                        "f"
                    }
                }
            };
            names.push((file_name, marker));
        }
        names.sort_by(|a, b| a.0.cmp(&b.0));
        let total = names.len();
        for (name, marker) in names.into_iter().take(MAX_ENTRIES) {
            entries.push(format!("{name}({marker})"));
        }
        if total > MAX_ENTRIES {
            entries.push(format!("...+{}more", total - MAX_ENTRIES));
        }
    }

    let files_str = if entries.is_empty() {
        "(empty)".to_string()
    } else {
        entries.join(", ")
    };

    let raw = format!(
        "os={os}; arch={}; user={user}; login_shell={shell}; exec_shell={exec_shell}; cwd={}; git={git_info}; tools=[{tools}]; files=[{files_str}]",
        env::consts::ARCH,
        cwd.display()
    );

    if raw.chars().count() <= MAX_SNAPSHOT_CHARS {
        raw
    } else {
        let mut truncated: String = raw.chars().take(MAX_SNAPSHOT_CHARS - 3).collect();
        truncated.push_str("...");
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_compact_and_contains_cwd() {
        let cwd = env::current_dir().unwrap();
        let snap = build_system_snapshot(&cwd);
        assert!(snap.contains("cwd="));
        assert!(snap.contains("git="));
        assert!(snap.contains("tools=["));
        assert!(snap.chars().count() <= MAX_SNAPSHOT_CHARS);
    }

    #[test]
    fn redacts_secrets_and_bounds_session_context() {
        let raw = "export GEMINI_API_KEY=AIzaSySecretKey1234567890 key=AIzaAnotherKey99999999 token=mysecret123\n";
        let red = redact_secrets(raw);
        assert!(!red.contains("AIzaSySecretKey"));
        assert!(!red.contains("AIzaAnotherKey"));
        assert!(!red.contains("mysecret123"));
        assert!(red.contains("GEMINI_API_KEY=[REDACTED]"));
        assert!(red.contains("token=[REDACTED]"));

        let standalone = redact_secrets("leaked AIzaStandaloneSecret12345 here");
        assert!(!standalone.contains("AIzaStandaloneSecret"));
        assert!(standalone.contains("[REDACTED_KEY]"));
    }
}
