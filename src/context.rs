use std::env;
use std::fs;
use std::path::Path;

const MAX_ENTRIES: usize = 35;
const MAX_SNAPSHOT_CHARS: usize = 900;

fn read_distro_pretty_name() -> String {
    if let Ok(content) = fs::read_to_string("/etc/os-release") {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                return rest.trim().trim_matches('"').to_string();
            }
        }
    }
    format!("{}/{}", env::consts::OS, env::consts::ARCH)
}

pub fn build_system_snapshot(cwd: &Path) -> String {
    let os = read_distro_pretty_name();
    let user = env::var("USER").unwrap_or_else(|_| "unknown".to_string());
    let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());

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
        "os={os}; arch={}; user={user}; login_shell={shell}; exec_shell=posix; cwd={}; files=[{files_str}]",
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
        assert!(snap.chars().count() <= MAX_SNAPSHOT_CHARS);
    }
}
