use crate::context::extra_user_bin_dirs;
use std::env;
use std::path::{Path, PathBuf};

const BUILTIN_COMMANDS: &[&str] = &[
    "cd", "pwd", "clear", "export", "unset", "alias", "echo", "printf", "which", "type", "true",
    "false", "history",
];

const UNAMBIGUOUS_CLI_TOOLS: &[&str] = &[
    "ls",
    "ll",
    "la",
    "git",
    "gh",
    "bun",
    "npm",
    "npx",
    "pnpm",
    "yarn",
    "cargo",
    "rustc",
    "rustup",
    "python",
    "python3",
    "pip",
    "pip3",
    "uv",
    "node",
    "deno",
    "go",
    "docker",
    "podman",
    "kubectl",
    "helm",
    "terraform",
    "mkdir",
    "rmdir",
    "rm",
    "cp",
    "mv",
    "ln",
    "chmod",
    "chown",
    "chgrp",
    "touch",
    "cat",
    "bat",
    "less",
    "more",
    "head",
    "tail",
    "grep",
    "rg",
    "ag",
    "fd",
    "fzf",
    "sed",
    "awk",
    "jq",
    "yq",
    "curl",
    "wget",
    "ssh",
    "scp",
    "rsync",
    "tar",
    "gzip",
    "zip",
    "unzip",
    "sudo",
    "doas",
    "su",
    "pacman",
    "yay",
    "paru",
    "apt",
    "apt-get",
    "dpkg",
    "dnf",
    "yum",
    "zypper",
    "apk",
    "systemctl",
    "journalctl",
    "service",
    "kill",
    "killall",
    "pkill",
    "ps",
    "htop",
    "top",
    "btop",
    "du",
    "df",
    "lsblk",
    "ip",
    "ss",
    "ping",
    "dig",
    "nc",
    "nmap",
    "nvim",
    "vim",
    "vi",
    "nano",
    "code",
    "hx",
    "emacs",
    "tmux",
    "screen",
    "whereis",
    "uname",
    "whoami",
    "tree",
    "eza",
    "exa",
    "zoxide",
    "fastfetch",
    "neofetch",
    "env",
    "printenv",
    "id",
    "free",
];

const BARE_AMBIGUOUS_WORDS: &[&str] = &["write", "test", "look", "wait", "read", "file"];

fn is_env_assignment(tok: &str) -> bool {
    if let Some((k, _)) = tok.split_once('=') {
        !k.is_empty()
            && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !k.starts_with(|c: char| c.is_ascii_digit())
    } else {
        false
    }
}

fn is_executable_file(path: &Path) -> bool {
    #[cfg(unix)]
    {
        if !path.is_file() {
            return false;
        }
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn binary_exists_in_system(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }

    let mut search_dirs: Vec<PathBuf> = vec![
        PathBuf::from("/usr/bin"),
        PathBuf::from("/usr/sbin"),
        PathBuf::from("/bin"),
        PathBuf::from("/sbin"),
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/usr/local/sbin"),
    ];

    if let Some(path_env) = env::var_os("PATH") {
        for dir in env::split_paths(&path_env) {
            if !search_dirs.contains(&dir) {
                search_dirs.push(dir);
            }
        }
    }
    for dir in extra_user_bin_dirs() {
        if !search_dirs.contains(&dir) {
            search_dirs.push(dir);
        }
    }

    search_dirs
        .iter()
        .any(|dir| is_executable_file(&dir.join(name)))
}

fn has_shell_operator(input: &str) -> bool {
    input.contains("&&")
        || input.contains("||")
        || input.contains('|')
        || input.contains(';')
        || input.contains('>')
        || input.contains('<')
        || input.contains("$(")
        || input.contains('`')
}

fn looks_like_arg_or_path(tok: &str, cwd: &Path) -> bool {
    if tok.starts_with('-') || tok.starts_with("./") || tok.starts_with("../") || tok == ".." {
        return true;
    }
    if tok.starts_with('/') || tok.starts_with("~/") || tok == "." || tok == "~" {
        return true;
    }
    if tok.contains('/') || tok.contains('*') || tok.contains('=') {
        return true;
    }
    if cwd.join(tok).exists() {
        return true;
    }
    false
}

/// Checks whether a line typed in the interactive prompt is already a direct terminal command
/// (e.g., matching a binary in `/usr/bin`, `/usr/sbin`, `/bin`, `/sbin`, `$PATH`, or a shell builtin)
/// rather than a natural-language instruction for Gemini.
pub fn is_terminal_statement(input: &str, cwd: &Path) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('/')
            && !Path::new(trimmed.split_whitespace().next().unwrap_or("")).is_file()
    {
        return false;
    }
    if trimmed.ends_with('?') {
        return false;
    }

    #[cfg(windows)]
    {
        if crate::win_translate::is_windows_native_command(trimmed, cwd)
            || crate::win_translate::translate_linux_to_windows(trimmed).is_some()
        {
            return true;
        }
    }

    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut idx = 0;
    while idx < tokens.len() && is_env_assignment(tokens[idx]) {
        idx += 1;
    }
    if idx >= tokens.len() {
        // Pure env assignment like FOO=bar
        return idx > 0;
    }

    let cmd = tokens[idx];
    let rest = &tokens[idx + 1..];

    // Explicit path invocation (e.g., ./install.sh, /usr/bin/ls, ~/bin/tool)
    if cmd.contains('/') {
        let expanded = if let Some(sub) = cmd.strip_prefix("~/") {
            env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(sub))
                .unwrap_or_else(|| PathBuf::from(cmd))
        } else {
            let p = Path::new(cmd);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                cwd.join(p)
            }
        };
        return is_executable_file(&expanded);
    }

    let is_builtin = BUILTIN_COMMANDS.contains(&cmd);
    let in_system_bin = binary_exists_in_system(cmd);
    if !is_builtin && !in_system_bin {
        return false;
    }

    if rest.is_empty() {
        return !BARE_AMBIGUOUS_WORDS.contains(&cmd);
    }

    if has_shell_operator(trimmed) {
        return true;
    }

    if UNAMBIGUOUS_CLI_TOOLS.contains(&cmd) || is_builtin {
        // Avoid catching obvious prose like "cat please tell me what is inside"
        let first_arg = rest[0].to_ascii_lowercase();
        if matches!(
            first_arg.as_str(),
            "please" | "can" | "could" | "would" | "should" | "how" | "why" | "what"
        ) && !looks_like_arg_or_path(rest[0], cwd)
        {
            return false;
        }
        return true;
    }

    // Ambiguous binaries (e.g., make, find, write, test, file, time, date):
    // require CLI flags, path/existing file arguments, or Makefile target.
    if cmd == "make" && cwd.join("Makefile").exists() && rest.len() == 1 {
        return true;
    }
    rest.iter().any(|arg| looks_like_arg_or_path(arg, cwd))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn detects_usr_bin_commands_and_builtins() {
        let cwd = env::current_dir().unwrap();
        assert!(is_terminal_statement("ls", &cwd));
        assert!(is_terminal_statement("ls -la", &cwd));
        assert!(is_terminal_statement("pwd", &cwd));
        assert!(is_terminal_statement("cd src", &cwd));
        assert!(is_terminal_statement("git status", &cwd));
        assert!(is_terminal_statement("echo hello", &cwd));
        assert!(is_terminal_statement("chmod +x install.sh", &cwd));
        assert!(is_terminal_statement("find . -name '*.rs'", &cwd));
        assert!(is_terminal_statement("FOO=1 ls -la", &cwd));
    }

    #[test]
    fn sends_natural_language_to_gemini() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp = env::temp_dir().join(format!("terminos_sd_{nanos}"));
        fs::create_dir_all(&tmp).unwrap();

        assert!(!is_terminal_statement("hi", &tmp));
        assert!(!is_terminal_statement("write outside", &tmp));
        assert!(!is_terminal_statement("read missing_note_42.txt", &tmp));
        assert!(!is_terminal_statement("make a vite app over here", &tmp));
        assert!(!is_terminal_statement("find why this failed", &tmp));
        assert!(!is_terminal_statement("ls?", &tmp));
        assert!(!is_terminal_statement("/model", &tmp));

        let _ = fs::remove_dir_all(&tmp);
    }
}
