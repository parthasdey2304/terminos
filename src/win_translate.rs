#![cfg_attr(not(windows), allow(dead_code))]

use std::env;
use std::path::{Path, PathBuf};

/// Translates common Linux shell commands into native Windows PowerShell commands (without WSL).
/// Returns `None` if the input is not a recognized simple Linux command/pipeline so callers can
/// either execute a native Windows command directly or ask Gemini for a PowerShell translation.
pub fn translate_linux_to_windows(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle simple `&&` or `;` chains if every segment translates cleanly.
    if trimmed.contains("&&") && !trimmed.contains('|') {
        let parts: Vec<&str> = trimmed.split("&&").map(str::trim).collect();
        if parts.len() > 1 && parts.iter().all(|p| !p.is_empty()) {
            let mut out = Vec::with_capacity(parts.len());
            for part in parts {
                out.push(translate_single_segment(part)?);
            }
            return Some(
                out.join("; if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; "),
            );
        }
    }

    if trimmed.contains(';') && !trimmed.contains('|') && !trimmed.contains("&&") {
        let parts: Vec<&str> = trimmed.split(';').map(str::trim).collect();
        if parts.len() > 1 && parts.iter().all(|p| !p.is_empty()) {
            let mut out = Vec::with_capacity(parts.len());
            for part in parts {
                out.push(translate_single_segment(part)?);
            }
            return Some(out.join("; "));
        }
    }

    // Reject complex redirections/pipes for Gemini to convert accurately
    if trimmed.contains('|')
        || trimmed.contains('>')
        || trimmed.contains('<')
        || trimmed.contains("$(")
    {
        return None;
    }

    translate_single_segment(trimmed)
}

fn translate_single_segment(seg: &str) -> Option<String> {
    let tokens = split_shell_words(seg);
    if tokens.is_empty() {
        return None;
    }

    let cmd = tokens[0].as_str();
    let args = &tokens[1..];

    match cmd {
        "ls" | "ll" | "la" => {
            let mut show_all = cmd == "ll" || cmd == "la";
            let mut paths = Vec::new();
            for a in args {
                if a.starts_with('-') {
                    if a.contains('a') || a.contains('A') {
                        show_all = true;
                    }
                } else {
                    paths.push(ps_quote(a));
                }
            }
            let force = if show_all { " -Force" } else { "" };
            if paths.is_empty() {
                Some(format!("Get-ChildItem{force}"))
            } else {
                Some(format!("Get-ChildItem{force} -Path {}", paths.join(", ")))
            }
        }
        "pwd" => Some("(Get-Location).Path".to_string()),
        "clear" => Some("Clear-Host".to_string()),
        "whoami" => Some("\"$env:COMPUTERNAME\\$env:USERNAME\"".to_string()),
        "uname" => Some(
            "\"Windows $([System.Environment]::OSVersion.Version) ($([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture))\""
                .to_string(),
        ),
        "env" | "printenv" => {
            if args.is_empty() {
                Some("Get-ChildItem Env:".to_string())
            } else {
                Some(format!("Get-Item Env:{}", ps_quote(&args[0])))
            }
        }
        "export" => {
            if args.len() == 1 {
                if let Some((k, v)) = args[0].split_once('=') {
                    if is_valid_env_name(k) {
                        return Some(format!("$env:{k} = {}", ps_quote(v)));
                    }
                }
            }
            None
        }
        "cat" => {
            let files: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with('-'))
                .map(|a| ps_quote(a))
                .collect();
            if files.is_empty() {
                None
            } else {
                Some(format!("Get-Content -Path {}", files.join(", ")))
            }
        }
        "head" | "tail" => {
            let mut count: usize = 10;
            let mut files = Vec::new();
            let mut i = 0;
            while i < args.len() {
                let a = args[i].as_str();
                if a == "-n" && i + 1 < args.len() {
                    if let Ok(n) = args[i + 1].parse::<usize>() {
                        count = n;
                        i += 2;
                        continue;
                    }
                } else if let Some(rest) = a.strip_prefix("-n") {
                    if let Ok(n) = rest.parse::<usize>() {
                        count = n;
                        i += 1;
                        continue;
                    }
                } else if a.starts_with('-') && a[1..].chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(n) = a[1..].parse::<usize>() {
                        count = n;
                        i += 1;
                        continue;
                    }
                } else if !a.starts_with('-') {
                    files.push(ps_quote(a));
                }
                i += 1;
            }
            if files.is_empty() {
                None
            } else if cmd == "head" {
                Some(format!("Get-Content -Path {} -TotalCount {count}", files.join(", ")))
            } else {
                Some(format!("Get-Content -Path {} -Tail {count}", files.join(", ")))
            }
        }
        "grep" => {
            let mut ignore_case = false;
            let mut recursive = false;
            let mut pos = Vec::new();
            for a in args {
                if a.starts_with('-') {
                    if a.contains('i') {
                        ignore_case = true;
                    }
                    if a.contains('r') || a.contains('R') {
                        recursive = true;
                    }
                } else {
                    pos.push(a.as_str());
                }
            }
            if pos.is_empty() {
                return None;
            }
            let pat = ps_quote(pos[0]);
            let case_flag = if ignore_case { "" } else { " -CaseSensitive" };
            let target = if pos.len() > 1 {
                pos[1..].iter().map(|p| ps_quote(p)).collect::<Vec<_>>().join(", ")
            } else {
                "'*'".to_string()
            };
            if recursive {
                Some(format!(
                    "Get-ChildItem -Path {target} -Recurse -File | Select-String{case_flag} -Pattern {pat}"
                ))
            } else {
                Some(format!("Select-String{case_flag} -Pattern {pat} -Path {target}"))
            }
        }
        "mkdir" => {
            let dirs: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with('-'))
                .map(|a| ps_quote(a))
                .collect();
            if dirs.is_empty() {
                None
            } else {
                Some(format!(
                    "New-Item -ItemType Directory -Force -Path {} | Out-Null",
                    dirs.join(", ")
                ))
            }
        }
        "touch" => {
            let files: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with('-'))
                .map(|a| ps_quote(a))
                .collect();
            if files.is_empty() {
                None
            } else {
                Some(format!(
                    "foreach ($f in @({})) {{ if (Test-Path $f) {{ (Get-Item $f).LastWriteTime = Get-Date }} else {{ New-Item -ItemType File -Force -Path $f | Out-Null }} }}",
                    files.join(", ")
                ))
            }
        }
        "rm" | "rmdir" => {
            let mut recursive = false;
            let mut force = false;
            let mut targets = Vec::new();
            for a in args {
                if a.starts_with('-') {
                    if a.contains('r') || a.contains('R') || a == "--recursive" {
                        recursive = true;
                    }
                    if a.contains('f') || a == "--force" {
                        force = true;
                    }
                } else {
                    targets.push(ps_quote(a));
                }
            }
            if targets.is_empty() {
                None
            } else {
                let mut flags = String::new();
                if recursive {
                    flags.push_str(" -Recurse");
                }
                if force {
                    flags.push_str(" -Force");
                }
                Some(format!("Remove-Item{flags} -Path {}", targets.join(", ")))
            }
        }
        "cp" => {
            let mut recursive = false;
            let mut force = false;
            let mut paths = Vec::new();
            for a in args {
                if a.starts_with('-') {
                    if a.contains('r') || a.contains('R') || a.contains('a') {
                        recursive = true;
                    }
                    if a.contains('f') {
                        force = true;
                    }
                } else {
                    paths.push(ps_quote(a));
                }
            }
            if paths.len() < 2 {
                return None;
            }
            let dst = paths.pop().unwrap();
            let mut flags = String::new();
            if recursive {
                flags.push_str(" -Recurse");
            }
            if force {
                flags.push_str(" -Force");
            }
            Some(format!(
                "Copy-Item{flags} -Path {} -Destination {dst}",
                paths.join(", ")
            ))
        }
        "mv" => {
            let mut force = false;
            let mut paths = Vec::new();
            for a in args {
                if a.starts_with('-') {
                    if a.contains('f') {
                        force = true;
                    }
                } else {
                    paths.push(ps_quote(a));
                }
            }
            if paths.len() < 2 {
                return None;
            }
            let dst = paths.pop().unwrap();
            let flag = if force { " -Force" } else { "" };
            Some(format!(
                "Move-Item{flag} -Path {} -Destination {dst}",
                paths.join(", ")
            ))
        }
        "which" => {
            if args.is_empty() {
                None
            } else {
                Some(format!(
                    "(Get-Command {} -ErrorAction SilentlyContinue).Source",
                    ps_quote(&args[0])
                ))
            }
        }
        "df" => Some("Get-PSDrive -PSProvider FileSystem".to_string()),
        "ps" => Some("Get-Process".to_string()),
        "kill" => {
            let mut force = false;
            let mut pids = Vec::new();
            for a in args {
                if a == "-9" || a == "-KILL" || a == "-SIGKILL" {
                    force = true;
                } else if !a.starts_with('-') && a.chars().all(|c| c.is_ascii_digit()) {
                    pids.push(a.as_str());
                }
            }
            if pids.is_empty() {
                None
            } else {
                let flag = if force { " -Force" } else { "" };
                Some(format!("Stop-Process{flag} -Id {}", pids.join(", ")))
            }
        }
        "wc" => {
            let mut lines_only = false;
            let mut files = Vec::new();
            for a in args {
                if a == "-l" {
                    lines_only = true;
                } else if !a.starts_with('-') {
                    files.push(ps_quote(a));
                }
            }
            if files.is_empty() {
                return None;
            }
            if lines_only {
                Some(format!(
                    "(Get-Content -Path {} | Measure-Object -Line).Lines",
                    files.join(", ")
                ))
            } else {
                Some(format!(
                    "Get-Content -Path {} | Measure-Object -Line -Word -Character",
                    files.join(", ")
                ))
            }
        }
        "du" => {
            let targets: Vec<String> = args
                .iter()
                .filter(|a| !a.starts_with('-'))
                .map(|a| ps_quote(a))
                .collect();
            let path = if targets.is_empty() {
                "'.'".to_string()
            } else {
                targets.join(", ")
            };
            Some(format!(
                "\"{{0:N2}} MB\" -f ((Get-ChildItem -Path {path} -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum / 1MB)"
            ))
        }
        "find" => {
            let mut root = ".".to_string();
            let mut filter: Option<String> = None;
            let mut i = 0;
            let mut saw_flag = false;
            while i < args.len() {
                let a = args[i].as_str();
                if (a == "-name" || a == "-iname") && i + 1 < args.len() {
                    filter = Some(args[i + 1].clone());
                    saw_flag = true;
                    i += 2;
                    continue;
                } else if !a.starts_with('-') && i == 0 {
                    root = a.to_string();
                } else if a.starts_with('-') {
                    return None;
                } else {
                    // Extra positional words without flags (e.g. "find why this failed") -> natural language
                    return None;
                }
                i += 1;
            }
            if !saw_flag
                && root != "."
                && !root.starts_with("./")
                && !root.starts_with(".\\")
                && !root.starts_with('/')
                && !root.contains('\\')
                && !root.contains('/')
            {
                return None;
            }
            if let Some(pat) = filter {
                Some(format!(
                    "Get-ChildItem -Path {} -Recurse -Filter {} -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName",
                    ps_quote(&root),
                    ps_quote(&pat)
                ))
            } else {
                Some(format!(
                    "Get-ChildItem -Path {} -Recurse -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName",
                    ps_quote(&root)
                ))
            }
        }
        "ln" => {
            let paths: Vec<&str> = args
                .iter()
                .filter(|a| !a.starts_with('-'))
                .map(|s| s.as_str())
                .collect();
            if paths.len() == 2 {
                Some(format!(
                    "New-Item -ItemType SymbolicLink -Path {} -Target {}",
                    ps_quote(paths[1]),
                    ps_quote(paths[0])
                ))
            } else {
                None
            }
        }
        "chmod" => {
            let files: Vec<String> = args
                .iter()
                .filter(|a| {
                    !a.starts_with('-')
                        && !a.starts_with('+')
                        && !a.chars().all(|c| c.is_ascii_digit())
                        && !a.contains('=')
                })
                .map(|a| ps_quote(a))
                .collect();
            if files.is_empty() {
                None
            } else {
                Some(format!(
                    "Unblock-File -Path {} -ErrorAction SilentlyContinue",
                    files.join(", ")
                ))
            }
        }
        _ => None,
    }
}

pub fn is_windows_native_command(input: &str, cwd: &Path) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.ends_with('?') {
        return false;
    }
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut idx = 0;
    while idx < tokens.len() {
        if let Some((k, _)) = tokens[idx].split_once('=') {
            if is_valid_env_name(k) {
                idx += 1;
                continue;
            }
        }
        break;
    }
    if idx >= tokens.len() {
        return idx > 0;
    }
    let first = tokens[idx];
    let rest = &tokens[idx + 1..];
    let lower = first.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "find" | "make" | "write" | "test" | "file" | "time" | "date" | "sort" | "start"
    ) && !rest.iter().any(|a| {
        a.starts_with('-')
            || a.starts_with('/')
            || a.contains('\\')
            || a.contains('.')
            || cwd.join(a).exists()
    }) {
        return false;
    }
    if lower == "ls" || lower == "ll" || lower == "la" {
        return true;
    }
    if matches!(
        lower.as_str(),
        "cd" | "dir"
            | "cls"
            | "echo"
            | "where"
            | "whoami"
            | "ipconfig"
            | "tasklist"
            | "taskkill"
            | "winget"
            | "git"
            | "gh"
            | "bun"
            | "node"
            | "npm"
            | "npx"
            | "cargo"
            | "rustc"
            | "python"
            | "python3"
            | "pip"
            | "uv"
            | "docker"
            | "pwsh"
            | "powershell"
            | "cmd"
    ) {
        return true;
    }
    // PowerShell Verb-Noun cmdlets like Get-Process, Set-Location, Test-Path
    if first.contains('-')
        && matches!(
            first
                .split('-')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "get"
                | "set"
                | "new"
                | "remove"
                | "test"
                | "invoke"
                | "select"
                | "start"
                | "stop"
                | "clear"
        )
    {
        return true;
    }

    if first.contains('\\') || first.contains('/') {
        let p = Path::new(first);
        let full = if p.is_absolute() {
            p.to_path_buf()
        } else {
            cwd.join(p)
        };
        return full.is_file();
    }

    let exts = ["", ".exe", ".cmd", ".bat", ".ps1"];
    let mut dirs: Vec<PathBuf> = env::var_os("PATH")
        .map(|p| env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(sysroot) = env::var_os("SystemRoot") {
        dirs.push(PathBuf::from(sysroot).join("System32"));
    }
    dirs.iter().any(|dir| {
        exts.iter()
            .any(|ext| dir.join(format!("{first}{ext}")).is_file())
    })
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn is_valid_env_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn split_shell_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '\\' if !in_single => {
                if let Some(nc) = chars.next() {
                    cur.push(nc);
                }
            }
            c if c.is_whitespace() && !in_single && !in_double => {
                if !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_common_linux_commands_to_powershell() {
        assert_eq!(
            translate_linux_to_windows("ls -la").unwrap(),
            "Get-ChildItem -Force"
        );
        assert_eq!(
            translate_linux_to_windows("pwd").unwrap(),
            "(Get-Location).Path"
        );
        assert_eq!(
            translate_linux_to_windows("cat README.md").unwrap(),
            "Get-Content -Path 'README.md'"
        );
        assert_eq!(
            translate_linux_to_windows("head -n 20 Cargo.toml").unwrap(),
            "Get-Content -Path 'Cargo.toml' -TotalCount 20"
        );
        assert_eq!(
            translate_linux_to_windows("mkdir -p src/utils").unwrap(),
            "New-Item -ItemType Directory -Force -Path 'src/utils' | Out-Null"
        );
        assert_eq!(
            translate_linux_to_windows("rm -rf build").unwrap(),
            "Remove-Item -Recurse -Force -Path 'build'"
        );
        assert_eq!(
            translate_linux_to_windows("grep -ri hello src").unwrap(),
            "Get-ChildItem -Path 'src' -Recurse -File | Select-String -Pattern 'hello'"
        );
        assert_eq!(
            translate_linux_to_windows("find . -name '*.rs'").unwrap(),
            "Get-ChildItem -Path '.' -Recurse -Filter '*.rs' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName"
        );
        assert_eq!(
            translate_linux_to_windows("which git").unwrap(),
            "(Get-Command 'git' -ErrorAction SilentlyContinue).Source"
        );
    }

    #[test]
    fn leaves_natural_language_for_gemini() {
        assert!(translate_linux_to_windows("make a vite app over here").is_none());
        assert!(translate_linux_to_windows("hi").is_none());
    }
}
