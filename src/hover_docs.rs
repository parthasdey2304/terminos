use crate::config::{load_api_key, Config};
use crate::gemini;
use crate::models::{find_model_by_id, ALLOWED_MODELS};
use crate::shell_detect;
use crate::ui::Palette;
use std::collections::HashMap;
use std::path::Path;

pub const TOOLTIP_BOX_WIDTH: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDoc {
    pub cmd: String,
    pub usage: String,
    pub example: String,
    pub output: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooltipRect {
    pub top_row: usize,
    pub left_col: usize,
    pub width: usize,
    pub height: usize,
}

impl TooltipRect {
    pub fn contains(&self, row: usize, col: usize) -> bool {
        row >= self.top_row
            && row < self.top_row + self.height
            && col >= self.left_col
            && col < self.left_col + self.width
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveTooltip {
    pub doc: CommandDoc,
    pub anchor_row: usize,
    pub anchor_col: usize,
    pub expanded: bool,
    pub rect: TooltipRect,
}

#[derive(Debug, Default)]
pub struct HoverDocCache {
    entries: HashMap<String, Option<CommandDoc>>,
}

impl HoverDocCache {
    pub fn resolve(&mut self, raw_token: &str, cwd: &Path, cfg: &Config) -> Option<CommandDoc> {
        let key = normalize_hover_token(raw_token)?;
        if let Some(doc) = lookup_builtin_doc(&key) {
            return Some(doc);
        }
        if let Some(cached) = self.entries.get(&key) {
            return cached.clone();
        }

        // Only query Gemini if it is a real executable/command on this machine
        let is_real_cmd = shell_detect::is_terminal_statement(&key, cwd);
        let doc = if is_real_cmd {
            if let Some(api_key) = load_api_key() {
                let model = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
                gemini::fetch_command_hover_doc(
                    &cfg.effective_api_base_url(),
                    &api_key,
                    model,
                    &key,
                )
                .ok()
                .flatten()
                .or_else(|| Some(fallback_system_doc(&key)))
            } else {
                Some(fallback_system_doc(&key))
            }
        } else {
            None
        };

        if self.entries.len() >= 64 {
            self.entries.clear();
        }
        self.entries.insert(key, doc.clone());
        doc
    }
}

fn fallback_system_doc(cmd: &str) -> CommandDoc {
    CommandDoc {
        cmd: cmd.to_string(),
        usage: format!("System command `{cmd}` available in PATH."),
        example: format!("{cmd} --help"),
        output: format!("Usage: {cmd} [OPTIONS]..."),
    }
}

pub fn normalize_hover_token(raw: &str) -> Option<String> {
    let trimmed = raw
        .trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | '`' | ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>'
            )
        })
        .trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return None;
    }
    if trimmed.starts_with('/') && trimmed.len() > 1 {
        let lower = trimmed.to_ascii_lowercase();
        if lookup_builtin_doc(&lower).is_some() {
            return Some(lower);
        }
        return None;
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

pub fn extract_token_at_col(line: &str, col_1based: usize) -> Option<String> {
    if col_1based == 0 {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let idx = col_1based - 1;
    if idx >= chars.len() || chars[idx].is_whitespace() {
        return None;
    }
    let mut start = idx;
    while start > 0 && !chars[start - 1].is_whitespace() {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < chars.len() && !chars[end].is_whitespace() {
        end += 1;
    }
    let tok: String = chars[start..end].iter().collect();
    normalize_hover_token(&tok)
}

pub fn lookup_builtin_doc(cmd: &str) -> Option<CommandDoc> {
    let (usage, example, output) = match cmd {
        "/model" => (
            "Switch active Gemini model (1-3) and view RPM/TPM limits.",
            "/model 2",
            "✓ Active model: Gemini 3.8 Flash",
        ),
        "/access" => (
            "Toggle Ask (Y/N) safety gate vs Auto Pilot execution.",
            "/access 2",
            "✓ Access mode: Auto Pilot",
        ),
        "/status" => (
            "Show active model, API key status, rate limits, and DB stats.",
            "/status",
            "model: Gemini 3.5 Flash lite | 1/15 RPM",
        ),
        "/memory" => (
            "Inspect or FTS5-search chunked long-term terminal memory.",
            "/memory vite",
            "[2m|action] Q: create vite app",
        ),
        "/history" | "history" => (
            "List numbered prompt & command history; recall with !N.",
            "history",
            "  1  python main.py\n  2  explain Cargo.toml",
        ),
        "/clear" => (
            "Clear visible workspace screen while keeping memory intact.",
            "/clear",
            "(screen cleared, memory preserved)",
        ),
        "/clear-memory" => (
            "Erase all persisted long-term SQLite memory chunks.",
            "/clear-memory",
            "✓ Memory chunks cleared.",
        ),
        "/help" => (
            "Show available terminOS slash commands and shortcuts.",
            "/help",
            "terminOS — Secure Low-RAM Terminal Agent",
        ),
        "/exit" | "/quit" => (
            "Exit terminOS and restore the original terminal screen.",
            "/exit",
            "(restores previous terminal)",
        ),
        "ls" | "dir" => (
            "List directory contents, file permissions, and sizes.",
            "ls -la src/",
            "-rw-r--r-- 1 user 12K main.rs",
        ),
        "cd" => (
            "Change the current working directory of the session.",
            "cd src/",
            "(cwd changed to .../src)",
        ),
        "pwd" => (
            "Print the full path of the current working directory.",
            "pwd",
            "/home/user/projects/terminos",
        ),
        "cat" => (
            "Print and concatenate file contents to standard output.",
            "cat Cargo.toml",
            "[package]\nname = \"terminos\"",
        ),
        "grep" | "rg" => (
            "Search lines matching a text or regex pattern in files.",
            "grep -rn \"fn main\" src/",
            "src/main.rs:29:fn main() -> ExitCode",
        ),
        "find" => (
            "Search for files and directories matching name or type.",
            "find src -name \"*.rs\"",
            "src/main.rs\nsrc/tui.rs",
        ),
        "mkdir" => (
            "Create one or more directories (use -p for parents).",
            "mkdir -p build/assets",
            "(created build/assets)",
        ),
        "rm" => (
            "Remove files or directories (-rf for recursive force).",
            "rm -rf dist/",
            "(removed dist/)",
        ),
        "cp" => (
            "Copy files or directories from source to destination.",
            "cp README.md README.bak",
            "(copied README.md)",
        ),
        "mv" => (
            "Move or rename files and directories.",
            "mv old.txt new.txt",
            "(renamed old.txt -> new.txt)",
        ),
        "touch" => (
            "Create an empty file or update its modification timestamp.",
            "touch notes.md",
            "(updated notes.md)",
        ),
        "head" => (
            "Print the first N lines (default 10) of a file or pipe.",
            "head -n 5 Cargo.toml",
            "[package]\nname = \"terminos\"",
        ),
        "tail" => (
            "Print the last N lines of a file or follow live updates.",
            "tail -n 20 app.log",
            "[INFO] listening on :3000",
        ),
        "wc" => (
            "Count lines, words, and bytes in files or piped input.",
            "wc -l src/*.rs",
            "1221 src/tui.rs",
        ),
        "du" => (
            "Estimate disk space usage of files and directories.",
            "du -sh target/",
            "142M    target/",
        ),
        "df" => (
            "Report mounted filesystem disk space usage.",
            "df -h .",
            "Filesystem  Size  Used Avail Use%",
        ),
        "chmod" => (
            "Change file access permissions (e.g. +x to make executable).",
            "chmod +x install.sh",
            "(mode set to rwxr-xr-x)",
        ),
        "which" | "where" => (
            "Locate the full path of an executable command in PATH.",
            "which cargo",
            "/home/user/.cargo/bin/cargo",
        ),
        "ps" => (
            "Display active running processes and their PIDs.",
            "ps aux | head -n 5",
            "USER   PID %CPU %MEM COMMAND",
        ),
        "kill" => (
            "Send a termination or control signal to a process ID.",
            "kill -9 12345",
            "(process 12345 terminated)",
        ),
        "echo" => (
            "Print text or expand environment variables to stdout.",
            "echo \"hello terminOS\"",
            "hello terminOS",
        ),
        "export" | "env" => (
            "Inspect or set environment variables for child processes.",
            "export PORT=8080",
            "PORT=8080",
        ),
        "curl" => (
            "Transfer data from or to a URL (HTTP, REST APIs, files).",
            "curl -s https://api.github.com",
            "{\"current_user_url\": ...}",
        ),
        "tar" => (
            "Create or extract compressed .tar / .tar.gz archives.",
            "tar -xzf release.tar.gz",
            "(extracted archive files)",
        ),
        "git" => (
            "Distributed version control: status, commit, branch, push.",
            "git status -s",
            " M src/main.rs\n M src/tui.rs",
        ),
        "cargo" => (
            "Rust package manager and build tool (test, clippy, build).",
            "cargo test --quiet",
            "test result: ok. 26 passed",
        ),
        "rustc" => (
            "Official Rust compiler for compiling .rs sources.",
            "rustc --version",
            "rustc 1.99.1",
        ),
        "python" | "python3" => (
            "Run Python scripts or start an interactive Python REPL.",
            "python3 main.py",
            "Server ready on port 8000",
        ),
        "pip" | "pip3" => (
            "Install and manage Python packages from PyPI.",
            "pip install -r requirements.txt",
            "Successfully installed ...",
        ),
        "node" => (
            "Execute JavaScript files with the Node.js runtime.",
            "node index.js",
            "Listening on http://localhost:3000",
        ),
        "npm" | "npx" => (
            "Manage Node.js dependencies and run project scripts.",
            "npm run dev",
            "VITE ready in 210 ms",
        ),
        "bun" => (
            "Fast all-in-one JS/TS runtime, bundler, and package manager.",
            "bun create vite myapp",
            "Done. Now run: cd myapp && bun i",
        ),
        "docker" => (
            "Build, run, and manage isolated Linux containers.",
            "docker ps --format \"{{.Names}}\"",
            "postgres-dev\nredis-cache",
        ),
        "sudo" => (
            "Execute a command with elevated root/administrator privileges.",
            "sudo apt update",
            "Hit:1 http://archive.ubuntu.com ...",
        ),
        "apt" | "apt-get" => (
            "Debian/Ubuntu package manager for installing & updating apps.",
            "sudo apt install terminos -y",
            "Setting up terminos (0.1.0) ...",
        ),
        "pacman" => (
            "Arch Linux package manager for syncing and installing pkgs.",
            "sudo pacman -S terminos",
            ":: Proceed with installation? [Y/n]",
        ),
        "winget" => (
            "Windows Package Manager CLI for installing Windows apps.",
            "winget install terminos",
            "Successfully installed terminOS",
        ),
        "gh" => (
            "GitHub CLI for pull requests, issues, releases, and repos.",
            "gh pr status",
            "Current branch: main (no open PR)",
        ),
        _ => return None,
    };

    Some(CommandDoc {
        cmd: cmd.to_string(),
        usage: usage.to_string(),
        example: example.to_string(),
        output: output.to_string(),
    })
}

pub fn wrap_text_width(text: &str, max_w: usize) -> Vec<String> {
    let mut out = Vec::new();
    for raw_line in text.lines() {
        let mut cur = String::new();
        for word in raw_line.split_whitespace() {
            let wlen = word.chars().count();
            let clen = cur.chars().count();
            if clen == 0 {
                if wlen > max_w {
                    let clipped: String = word.chars().take(max_w).collect();
                    out.push(clipped);
                } else {
                    cur.push_str(word);
                }
            } else if clen + 1 + wlen <= max_w {
                cur.push(' ');
                cur.push_str(word);
            } else {
                out.push(cur);
                cur = word.chars().take(max_w).collect();
            }
        }
        if !cur.is_empty() || raw_line.is_empty() {
            out.push(cur);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// Syntax-highlight a command line using VS Code-inspired ANSI colors.
fn highlight_vscode_command(p: &Palette, cmd_line: &str, max_w: usize) -> String {
    let clipped: String = if cmd_line.chars().count() > max_w {
        let mut s: String = cmd_line.chars().take(max_w.saturating_sub(3)).collect();
        s.push_str("...");
        s
    } else {
        cmd_line.to_string()
    };

    if !p.enabled {
        return format!("{:<width$}", clipped, width = max_w);
    }

    let mut rendered = String::new();
    let mut vis_len = 0usize;
    let mut in_quote: Option<char> = None;
    let mut cur_tok = String::new();
    let mut tok_idx = 0usize;

    let flush_tok = |tok: &str, idx: usize, out: &mut String| {
        if tok.is_empty() {
            return;
        }
        if tok.starts_with('"') || tok.starts_with('\'') {
            // VS Code string literal (peach/emerald)
            out.push_str(&p.emerald(tok));
        } else if idx == 0 {
            // VS Code command / function (bright cyan-blue)
            out.push_str(&p.cyan_cmd(tok));
        } else if tok.starts_with('-') {
            // VS Code flag / option (amber/yellow)
            out.push_str(&p.amber(tok));
        } else if tok == "|" || tok == "&&" || tok == ">" || tok == ">>" {
            out.push_str(&p.steel_bold(tok));
        } else {
            out.push_str(&p.silver(tok));
        }
    };

    for ch in clipped.chars() {
        vis_len += 1;
        if let Some(q) = in_quote {
            cur_tok.push(ch);
            if ch == q {
                in_quote = None;
                flush_tok(&cur_tok, tok_idx, &mut rendered);
                cur_tok.clear();
                tok_idx += 1;
            }
        } else if ch == '"' || ch == '\'' {
            if !cur_tok.is_empty() {
                flush_tok(&cur_tok, tok_idx, &mut rendered);
                cur_tok.clear();
                tok_idx += 1;
            }
            in_quote = Some(ch);
            cur_tok.push(ch);
        } else if ch.is_whitespace() {
            if !cur_tok.is_empty() {
                flush_tok(&cur_tok, tok_idx, &mut rendered);
                cur_tok.clear();
                tok_idx += 1;
            }
            rendered.push(ch);
        } else {
            cur_tok.push(ch);
        }
    }
    if !cur_tok.is_empty() {
        flush_tok(&cur_tok, tok_idx, &mut rendered);
    }

    if vis_len < max_w {
        rendered.push_str(&" ".repeat(max_w - vis_len));
    }
    rendered
}

pub fn compute_tooltip_rect(
    doc: &CommandDoc,
    anchor_row: usize,
    anchor_col: usize,
    expanded: bool,
    term_rows: usize,
    term_cols: usize,
) -> (TooltipRect, Vec<String>, Vec<String>, Vec<String>) {
    let box_w = TOOLTIP_BOX_WIDTH.min(term_cols.saturating_sub(2)).max(24);
    let inner_w = box_w.saturating_sub(4);

    let usage_lines: Vec<String> = wrap_text_width(&doc.usage, inner_w)
        .into_iter()
        .take(2)
        .collect();
    let example_lines: Vec<String> = if expanded {
        wrap_text_width(&doc.example, inner_w)
            .into_iter()
            .take(2)
            .collect()
    } else {
        Vec::new()
    };
    let output_lines: Vec<String> = if expanded {
        wrap_text_width(&doc.output, inner_w)
            .into_iter()
            .take(2)
            .collect()
    } else {
        Vec::new()
    };

    let height = if expanded {
        // top border + usage + mid divider + "Example:" + example + "Output:" + output + bottom border
        1 + usage_lines.len() + 1 + 1 + example_lines.len() + 1 + output_lines.len() + 1
    } else {
        // top border + usage + bottom hint border
        1 + usage_lines.len() + 1
    };

    let top_row = if anchor_row > height {
        anchor_row - height
    } else {
        (anchor_row + 1).min(term_rows.saturating_sub(height).max(1))
    };
    let left_col = anchor_col
        .saturating_sub(2)
        .max(1)
        .min(term_cols.saturating_sub(box_w).max(1));

    (
        TooltipRect {
            top_row,
            left_col,
            width: box_w,
            height,
        },
        usage_lines,
        example_lines,
        output_lines,
    )
}

pub fn render_tooltip_overlay(
    p: &Palette,
    doc: &CommandDoc,
    anchor_row: usize,
    anchor_col: usize,
    expanded: bool,
    term_rows: usize,
    term_cols: usize,
) -> (TooltipRect, String) {
    let (rect, usage_lines, example_lines, output_lines) =
        compute_tooltip_rect(doc, anchor_row, anchor_col, expanded, term_rows, term_cols);
    let inner_w = rect.width.saturating_sub(4);
    let mut out = String::with_capacity(1024);

    // Save cursor position
    out.push_str("\x1b[s");

    let mut r = rect.top_row;
    let title = format!(" {} ", doc.cmd);
    let dash_fill = rect.width.saturating_sub(3 + title.chars().count());
    out.push_str(&format!(
        "\x1b[{r};{}H{}{}{}",
        rect.left_col,
        p.steel_bold("┌─"),
        p.cyan_cmd(&title),
        p.steel_bold(&format!("{}┐", "─".repeat(dash_fill)))
    ));
    r += 1;

    for u in &usage_lines {
        let padded = format!("{:<width$}", u, width = inner_w);
        out.push_str(&format!(
            "\x1b[{r};{}H{} {} {}",
            rect.left_col,
            p.steel_bold("│"),
            p.silver(&padded),
            p.steel_bold("│")
        ));
        r += 1;
    }

    if expanded {
        out.push_str(&format!(
            "\x1b[{r};{}H{}",
            rect.left_col,
            p.steel_bold(&format!("├{}┤", "─".repeat(rect.width.saturating_sub(2))))
        ));
        r += 1;

        let ex_hdr = format!("{:<width$}", "Example:", width = inner_w);
        out.push_str(&format!(
            "\x1b[{r};{}H{} {} {}",
            rect.left_col,
            p.steel_bold("│"),
            p.slate(&ex_hdr),
            p.steel_bold("│")
        ));
        r += 1;

        for ex in &example_lines {
            let colored = highlight_vscode_command(p, ex, inner_w);
            out.push_str(&format!(
                "\x1b[{r};{}H{} {} {}",
                rect.left_col,
                p.steel_bold("│"),
                colored,
                p.steel_bold("│")
            ));
            r += 1;
        }

        let out_hdr = format!("{:<width$}", "Output:", width = inner_w);
        out.push_str(&format!(
            "\x1b[{r};{}H{} {} {}",
            rect.left_col,
            p.steel_bold("│"),
            p.slate(&out_hdr),
            p.steel_bold("│")
        ));
        r += 1;

        for o in &output_lines {
            let padded = format!("{:<width$}", o, width = inner_w);
            out.push_str(&format!(
                "\x1b[{r};{}H{} {} {}",
                rect.left_col,
                p.steel_bold("│"),
                p.slate(&padded),
                p.steel_bold("│")
            ));
            r += 1;
        }

        out.push_str(&format!(
            "\x1b[{r};{}H{}",
            rect.left_col,
            p.steel_bold(&format!("└{}┘", "─".repeat(rect.width.saturating_sub(2))))
        ));
    } else {
        let hint = " hover box for example ";
        let hlen = hint.chars().count();
        let rem = rect.width.saturating_sub(3 + hlen);
        out.push_str(&format!(
            "\x1b[{r};{}H{}{}{}",
            rect.left_col,
            p.steel_bold("└─"),
            p.slate(hint),
            p.steel_bold(&format!("{}┘", "─".repeat(rem)))
        ));
    }

    // Restore cursor position
    out.push_str("\x1b[u");
    (rect, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_command_token_under_cursor() {
        let line = "terminos❯ grep -rn \"fn main\" src/";
        assert_eq!(extract_token_at_col(line, 12), Some("grep".to_string()));
        assert_eq!(extract_token_at_col(line, 1), None);
        assert_eq!(extract_token_at_col(line, 10), None); // space
    }

    #[test]
    fn tooltip_compact_vs_expanded_dimensions_stay_bounded() {
        let doc = lookup_builtin_doc("grep").unwrap();
        let (compact, u1, e1, o1) = compute_tooltip_rect(&doc, 12, 15, false, 30, 100);
        assert_eq!(compact.width, 40);
        assert!(compact.height <= 4);
        assert!(!u1.is_empty());
        assert!(e1.is_empty() && o1.is_empty());

        let (expanded, _, e2, o2) = compute_tooltip_rect(&doc, 12, 15, true, 30, 100);
        assert_eq!(expanded.width, 40);
        assert!(expanded.height > compact.height);
        assert!(!e2.is_empty() && !o2.is_empty());
    }
}
