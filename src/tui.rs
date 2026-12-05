use crate::config::Config;
use crate::hover_docs::{
    extract_token_at_col, render_tooltip_overlay, ActiveTooltip, HoverDocCache,
};
use crate::memory::HistoryEntry;
use crate::path_complete::{
    complete_path_token, format_fish_grid_lines, longest_common_prefix, replace_token_in_buf,
    PathMatch,
};
use crate::ui::Palette;
use std::collections::VecDeque;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_SCROLLBACK_LINES: usize = 1500;
const MAX_SUGGESTIONS_SHOWN: usize = 6;
pub const MAX_GHOST_SUFFIX_CHARS: usize = 20;
pub static EXIT_ON_SIGINT: AtomicBool = AtomicBool::new(false);

pub const SLASH_COMMANDS: &[(&str, &str)] = &[
    (
        "/settings",
        "Open interactive Settings (UI, mode, model, API keys, access)",
    ),
    ("/plan", "Switch to PLAN mode (read-only) or plan a task"),
    ("/build", "Switch to BUILD mode (read/write/exec)"),
    (
        "/system-design",
        "System Design Expert mode: intake -> security scan -> low-cost/RAM design + graph",
    ),
    (
        "/ui",
        "Switch UI layout (opencode, minimal, split, custom, template)",
    ),
    (
        "/model",
        "Switch or add model (Gemini, Anthropic, OpenAI, Custom)",
    ),
    (
        "/connect",
        "Save or update per-provider API key (chmod 600)",
    ),
    (
        "/access",
        "Switch execution mode (1 Ask Y/N or 2 Auto Pilot)",
    ),
    ("/plugin", "Manage ECC plugins (list, add, enable, disable)"),
    ("/skill", "Search, load, or add ECC skills"),
    ("/rule", "List, add, or toggle ECC rules"),
    ("/agent", "List, add, or run specialized sub-agents"),
    ("/workflow", "List, add, or run ECC workflows"),
    (
        "/hooks",
        "Inspect or toggle PreToolUse/PostToolUse/Stop hooks",
    ),
    (
        "/mcp",
        "Manage MCP servers (list, add, test, enable, disable)",
    ),
    ("/tdd", "Run ECC Test-Driven Development workflow"),
    ("/build-fix", "Diagnose and fix build/test errors"),
    ("/code-review", "Run multi-angle code review on changes"),
    (
        "/security-scan",
        "Run zero-skip security audit on workspace",
    ),
    ("/eval", "Run capability/regression evals (pass@k / pass^k)"),
    (
        "/a11y-audit",
        "Audit UI/TUI code for WCAG 2.2 AA accessibility",
    ),
    ("/pr", "Review diff & open/push PR via GitHub CLI/MCP"),
    (
        "/compact",
        "Compact conversation context to keep RAM minimal",
    ),
    (
        "/status",
        "Show active provider, model, UI/agent mode, ECC & MCP stats",
    ),
    ("/memory", "Inspect or search chunked long-term memory"),
    (
        "/history",
        "Show numbered command & prompt history (!N to recall)",
    ),
    ("/clear", "Clear the terminal screen"),
    ("/clear-memory", "Clear stored memory chunks"),
    ("/help", "Show available commands and usage"),
    ("/exit", "Exit terminOS and restore previous terminal"),
    ("/quit", "Exit terminOS and restore previous terminal"),
];

pub fn parse_bang_history_num(input: &str) -> Option<usize> {
    let rest = input.trim().strip_prefix('!')?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse::<usize>().ok().filter(|&n| n > 0)
}

pub fn lookup_bang_history<'a>(input: &str, entries: &'a [HistoryEntry]) -> Option<&'a str> {
    let n = parse_bang_history_num(input)?;
    entries
        .iter()
        .find(|e| e.num == n)
        .map(|e| e.prompt.as_str())
}

pub fn cap_ghost_suffix(suffix: &str, max_chars: usize) -> String {
    let count = suffix.chars().count();
    if count <= max_chars {
        suffix.to_string()
    } else {
        let head: String = suffix.chars().take(max_chars).collect();
        format!("{head}...")
    }
}

pub fn strip_ansi_plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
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
        } else if !c.is_control() {
            out.push(c);
        }
    }
    out
}

pub fn matching_slash_commands(input: &str) -> Vec<(&'static str, &'static str)> {
    if !input.starts_with('/') || input.contains(char::is_whitespace) {
        return Vec::new();
    }
    let lower = input.to_ascii_lowercase();
    SLASH_COMMANDS
        .iter()
        .copied()
        .filter(|(cmd, _)| cmd.starts_with(&lower))
        .collect()
}

pub fn matching_history_suggestion<'a>(input: &str, history: &'a [String]) -> Option<&'a str> {
    if input.is_empty() || input.starts_with('/') {
        return None;
    }
    history
        .iter()
        .rev()
        .find(|h| h.len() > input.len() && h.starts_with(input))
        .map(|s| s.as_str())
}

pub struct Scrollback {
    lines: VecDeque<String>,
    pub scroll_offset: usize,
}

impl Scrollback {
    pub fn new(initial: Vec<String>) -> Self {
        let mut lines = VecDeque::with_capacity(initial.len().min(MAX_SCROLLBACK_LINES));
        for l in initial {
            lines.push_back(l);
        }
        Self {
            lines,
            scroll_offset: 0,
        }
    }

    pub fn push_line(&mut self, line: impl Into<String>) {
        if self.lines.len() >= MAX_SCROLLBACK_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(line.into());
        self.scroll_offset = 0;
    }

    pub fn push_captured(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        for part in raw.split('\n') {
            let line = part.strip_suffix('\r').unwrap_or(part);
            self.push_line(line.to_string());
        }
        // Remove trailing empty line produced by trailing newline
        if self.lines.back().map(|s| s.is_empty()).unwrap_or(false) && raw.ends_with('\n') {
            self.lines.pop_back();
        }
    }

    pub fn clear_with(&mut self, initial: Vec<String>) {
        self.lines.clear();
        for l in initial {
            self.lines.push_back(l);
        }
        self.scroll_offset = 0;
    }

    pub fn scroll_up(&mut self, delta: usize, visible_rows: usize) {
        let max_off = self.lines.len().saturating_sub(visible_rows.max(1));
        self.scroll_offset = (self.scroll_offset + delta).min(max_off);
    }

    pub fn scroll_down(&mut self, delta: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(delta);
    }

    pub fn is_scrolled(&self) -> bool {
        self.scroll_offset > 0
    }

    pub fn render_viewport(
        &self,
        p: &Palette,
        prompt_prefix: &str,
        input: &str,
        cursor_chars: usize,
    ) {
        let (rows, cols) = terminal_size();
        let avail_rows = rows.saturating_sub(2).max(1);
        let end_idx = self.lines.len().saturating_sub(self.scroll_offset);

        // Pick lines from end_idx backwards up to avail_rows visual rows
        let mut chosen: Vec<&str> = Vec::new();
        let mut used_rows = 0usize;
        for line in self.lines.iter().take(end_idx).rev() {
            let vlen = visible_char_len(line);
            let wrapped = (vlen.max(1)).div_ceil(cols.max(1));
            if used_rows + wrapped > avail_rows && !chosen.is_empty() {
                break;
            }
            used_rows += wrapped;
            chosen.push(line.as_str());
            if used_rows >= avail_rows {
                break;
            }
        }
        chosen.reverse();

        let mut out = String::with_capacity(4096);
        out.push_str("\x1b[H\x1b[J");
        for l in &chosen {
            out.push_str(l);
            out.push_str("\r\n");
        }

        if self.scroll_offset > 0 {
            let badge = p.amber(&format!(
                "[scrolled +{} lines — trackpad/wheel down to resume]",
                self.scroll_offset
            ));
            out.push_str(&format!(
                "\x1b[{rows};1H\x1b[2K{badge}  {prompt_prefix} {input}"
            ));
            let badge_len = visible_char_len(&badge) + 2;
            let prefix_len = visible_char_len(prompt_prefix) + 1;
            let col = badge_len + prefix_len + cursor_chars + 1;
            out.push_str(&format!("\x1b[{rows};{col}H"));
        } else {
            out.push_str(&format!("\x1b[2K{prompt_prefix} {input}"));
            let prefix_len = visible_char_len(prompt_prefix) + 1;
            let col = prefix_len + cursor_chars + 1;
            out.push_str(&format!("\x1b[{col}G"));
        }

        let mut stdout = io::stdout().lock();
        let _ = stdout.write_all(out.as_bytes());
        let _ = stdout.flush();
    }

    pub fn visible_screen_rows(
        &self,
        rows: usize,
        cols: usize,
        prompt_prefix: &str,
        prompt_lines: &[String],
    ) -> Vec<String> {
        let prompt_h = prompt_lines.len().max(1);
        let avail_rows = rows.saturating_sub(prompt_h).max(1);
        let end_idx = self.lines.len().saturating_sub(self.scroll_offset);

        let mut chosen: Vec<&str> = Vec::new();
        let mut used_rows = 0usize;
        for line in self.lines.iter().take(end_idx).rev() {
            let vlen = visible_char_len(line);
            let wrapped = (vlen.max(1)).div_ceil(cols.max(1));
            if used_rows + wrapped > avail_rows && !chosen.is_empty() {
                break;
            }
            used_rows += wrapped;
            chosen.push(line.as_str());
            if used_rows >= avail_rows {
                break;
            }
        }
        chosen.reverse();

        let mut screen = Vec::with_capacity(rows);
        let plain_pref = strip_ansi_plain(prompt_prefix);
        for l in chosen {
            let plain = strip_ansi_plain(l);
            if plain.is_empty() {
                screen.push(String::new());
            } else {
                let mut idx = 0usize;
                let chars: Vec<char> = plain.chars().collect();
                while idx < chars.len() {
                    let end = (idx + cols.max(1)).min(chars.len());
                    screen.push(chars[idx..end].iter().collect());
                    idx = end;
                }
            }
        }
        for (i, pl) in prompt_lines.iter().enumerate() {
            if i == 0 {
                screen.push(format!("{plain_pref} {pl}"));
            } else {
                screen.push(format!("  {pl}"));
            }
        }
        screen
    }
}

pub enum PromptOutcome {
    Line(String),
    ToggleMode,
    Exit,
}

#[cfg(unix)]
mod raw_console {
    use std::io::{self, Write};
    use std::os::raw::{c_int, c_void};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct TermiosRaw {
        c_iflag: u32,
        c_oflag: u32,
        c_cflag: u32,
        c_lflag: u32,
        c_line: u8,
        c_cc: [u8; 32],
        c_ispeed: u32,
        c_ospeed: u32,
    }

    const STDIN_FILENO: c_int = 0;
    const TCSANOW: c_int = 0;

    extern "C" {
        fn tcgetattr(fd: c_int, termios_p: *mut TermiosRaw) -> c_int;
        fn tcsetattr(fd: c_int, optional_actions: c_int, termios_p: *const TermiosRaw) -> c_int;
        fn cfmakeraw(termios_p: *mut TermiosRaw);
        fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    }

    impl Drop for RawGuard {
        fn drop(&mut self) {
            if self.active {
                unsafe {
                    tcsetattr(STDIN_FILENO, TCSANOW, &self.orig);
                }
            }
            if self.mouse_enabled {
                let mut out = io::stdout().lock();
                let _ = out.write_all(b"\x1b[?1006l\x1b[?1003l\x1b[?1000l");
                let _ = out.flush();
            }
        }
    }

    pub struct RawGuard {
        orig: TermiosRaw,
        active: bool,
        mouse_enabled: bool,
    }

    pub fn enter_raw_mode(enable_mouse: bool) -> Option<RawGuard> {
        let mut orig = TermiosRaw {
            c_iflag: 0,
            c_oflag: 0,
            c_cflag: 0,
            c_lflag: 0,
            c_line: 0,
            c_cc: [0; 32],
            c_ispeed: 0,
            c_ospeed: 0,
        };
        if unsafe { tcgetattr(STDIN_FILENO, &mut orig) } != 0 {
            return None;
        }
        let mut raw = orig;
        unsafe { cfmakeraw(&mut raw) };
        raw.c_oflag = orig.c_oflag;
        let active = unsafe { tcsetattr(STDIN_FILENO, TCSANOW, &raw) } == 0;
        if active {
            let mut out = io::stdout().lock();
            if enable_mouse {
                let _ = out.write_all(b"\x1b[?1007l\x1b[?1000h\x1b[?1003h\x1b[?1006h");
            } else {
                let _ = out.write_all(b"\x1b[?1007l\x1b[?1006l\x1b[?1003l\x1b[?1000l");
            }
            let _ = out.flush();
        }
        Some(RawGuard {
            orig,
            active,
            mouse_enabled: enable_mouse,
        })
    }

    pub fn enter_raw() -> Option<RawGuard> {
        enter_raw_mode(true)
    }

    pub fn read_raw_byte() -> Option<u8> {
        let mut byte = [0u8; 1];
        let n = unsafe { read(STDIN_FILENO, byte.as_mut_ptr() as *mut c_void, 1) };
        if n <= 0 {
            None
        } else {
            Some(byte[0])
        }
    }
}

#[cfg(windows)]
mod raw_console {
    use std::io::{self, Write};
    use std::os::raw::c_void;

    const STD_INPUT_HANDLE: u32 = (-10i32) as u32;
    const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
    const ENABLE_LINE_INPUT: u32 = 0x0002;
    const ENABLE_ECHO_INPUT: u32 = 0x0004;
    const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;

    extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> *mut c_void;
        fn GetConsoleMode(hConsoleHandle: *mut c_void, lpMode: *mut u32) -> i32;
        fn SetConsoleMode(hConsoleHandle: *mut c_void, dwMode: u32) -> i32;
        fn ReadFile(
            hFile: *mut c_void,
            lpBuffer: *mut c_void,
            nNumberOfBytesToRead: u32,
            lpNumberOfBytesRead: *mut u32,
            lpOverlapped: *mut c_void,
        ) -> i32;
    }

    pub struct RawGuard {
        handle: *mut c_void,
        orig_mode: u32,
        active: bool,
        mouse_enabled: bool,
    }

    impl Drop for RawGuard {
        fn drop(&mut self) {
            if self.active && !self.handle.is_null() {
                unsafe {
                    SetConsoleMode(self.handle, self.orig_mode);
                }
            }
            if self.mouse_enabled {
                let mut out = io::stdout().lock();
                let _ = out.write_all(b"\x1b[?1006l\x1b[?1003l\x1b[?1000l");
                let _ = out.flush();
            }
        }
    }

    pub fn enter_raw_mode(enable_mouse: bool) -> Option<RawGuard> {
        let handle = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        if handle.is_null() || handle == (-1isize as *mut c_void) {
            return None;
        }
        let mut orig_mode = 0u32;
        if unsafe { GetConsoleMode(handle, &mut orig_mode) } == 0 {
            return None;
        }
        let raw_mode = (orig_mode
            & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT))
            | ENABLE_VIRTUAL_TERMINAL_INPUT;
        let active = unsafe { SetConsoleMode(handle, raw_mode) } != 0;
        if active {
            let mut out = io::stdout().lock();
            if enable_mouse {
                let _ = out.write_all(b"\x1b[?1007l\x1b[?1000h\x1b[?1003h\x1b[?1006h");
            } else {
                let _ = out.write_all(b"\x1b[?1007l\x1b[?1006l\x1b[?1003l\x1b[?1000l");
            }
            let _ = out.flush();
        }
        Some(RawGuard {
            handle,
            orig_mode,
            active,
            mouse_enabled: enable_mouse,
        })
    }

    pub fn enter_raw() -> Option<RawGuard> {
        enter_raw_mode(true)
    }

    pub fn read_raw_byte() -> Option<u8> {
        let handle = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        if handle.is_null() || handle == (-1isize as *mut c_void) {
            return None;
        }
        let mut byte = [0u8; 1];
        let mut read_len = 0u32;
        let ok = unsafe {
            ReadFile(
                handle,
                byte.as_mut_ptr() as *mut c_void,
                1,
                &mut read_len,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || read_len == 0 {
            None
        } else {
            Some(byte[0])
        }
    }
}

pub fn read_line_tty() -> io::Result<String> {
    read_line_tty_inner(true)
}

pub fn read_secret_line() -> io::Result<String> {
    let line = read_line_tty_inner(false)?;
    if !io::stdin().is_terminal() {
        eprintln!();
    }
    Ok(line)
}

fn read_line_tty_inner(echo: bool) -> io::Result<String> {
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line)?;
        return Ok(line);
    }
    let Some(_guard) = raw_console::enter_raw_mode(false) else {
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line)?;
        return Ok(line);
    };
    let mut out = io::stdout().lock();
    let line = read_line_from_bytes(echo, read_raw_byte, &mut out);
    Ok(line)
}

/// Reads one line in raw terminal mode, absorbing mouse/arrow escape sequences so trackpad or
/// mouse wheel scrolling never leaks `^[[A` / `^[[B` into sub-prompts.
fn read_line_from_bytes<F, W>(echo: bool, mut next_byte: F, out: &mut W) -> String
where
    F: FnMut() -> Option<u8>,
    W: Write,
{
    let mut buf = String::new();
    while let Some(b) = next_byte() {
        match b {
            b'\r' | b'\n' => {
                if echo {
                    let _ = out.write_all(b"\r\n");
                } else {
                    let _ = out.write_all(b"\n");
                }
                let _ = out.flush();
                return buf;
            }
            0x03 | 0x04 => {
                if echo {
                    let _ = out.write_all(b"\r\n");
                    let _ = out.flush();
                } else {
                    let _ = out.write_all(b"\n");
                    let _ = out.flush();
                }
                return String::new();
            }
            0x7f | 0x08 => {
                if buf.pop().is_some() && echo {
                    let _ = out.write_all(b"\x08 \x08");
                    let _ = out.flush();
                }
            }
            0x15 => {
                if echo {
                    let erase = "\x08 \x08".repeat(buf.chars().count());
                    let _ = out.write_all(erase.as_bytes());
                    let _ = out.flush();
                }
                buf.clear();
            }
            0x1b => {
                if let Some(seq) = read_escape_sequence(&mut next_byte) {
                    if seq == b"[M" {
                        consume_x10_mouse_tail(&mut next_byte);
                    }
                }
            }
            _ if b >= 0x20 => {
                if let Some(ch) = decode_utf8_char(b, &mut next_byte) {
                    buf.push(ch);
                    if echo {
                        let mut enc = [0u8; 4];
                        let s = ch.encode_utf8(&mut enc);
                        let _ = out.write_all(s.as_bytes());
                        let _ = out.flush();
                    }
                }
            }
            _ => {}
        }
    }
    buf
}

#[cfg(not(any(unix, windows)))]
mod raw_console {
    use std::io::Read;

    pub struct RawGuard;
    pub fn enter_raw_mode(_enable_mouse: bool) -> Option<RawGuard> {
        None
    }
    pub fn enter_raw() -> Option<RawGuard> {
        None
    }
    pub fn read_raw_byte() -> Option<u8> {
        let mut byte = [0u8; 1];
        let n = std::io::stdin().read(&mut byte).ok()?;
        if n == 0 {
            None
        } else {
            Some(byte[0])
        }
    }
}

use raw_console::{enter_raw, read_raw_byte};

#[allow(clippy::too_many_arguments)]
pub fn read_prompt_tty(
    p: &Palette,
    scrollback: &mut Scrollback,
    history: &[String],
    numbered_history: &[HistoryEntry],
    prompt_prefix: &str,
    footer_line: &str,
    cwd: &Path,
    cfg: &Config,
) -> PromptOutcome {
    let _guard = enter_raw();

    let mut buf = String::new();
    let mut cursor = 0usize; // char index
    let mut hist_idx: Option<usize> = None;
    let mut saved_draft = String::new();
    let mut suggest_idx = 0usize;
    let mut render_state = PromptRenderState::default();
    let mut hover_cache = HoverDocCache::default();
    let mut active_tooltip: Option<ActiveTooltip> = None;
    let mut path_grid: Option<(Vec<PathMatch>, Option<usize>)> = None;

    macro_rules! redraw {
        ($buf:expr, $cursor:expr, $suggest:expr) => {
            redraw_prompt_with_suggestions(
                p,
                prompt_prefix,
                footer_line,
                $buf,
                $cursor,
                $suggest,
                history,
                numbered_history,
                cwd,
                path_grid.as_ref(),
                &mut render_state,
            );
        };
    }

    macro_rules! dismiss_tooltip {
        () => {
            if active_tooltip.take().is_some() {
                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                render_state = PromptRenderState::default();
                redraw!(&buf, cursor, suggest_idx);
            }
        };
    }

    redraw!(&buf, cursor, suggest_idx);

    loop {
        if EXIT_ON_SIGINT.load(Ordering::SeqCst) {
            return PromptOutcome::Exit;
        }
        let Some(b) = read_raw_byte() else {
            return PromptOutcome::Exit;
        };
        if b != 0x1b && active_tooltip.is_some() {
            dismiss_tooltip!();
        }
        if b != b'\t' && b != 0x1b {
            path_grid = None;
        }
        match b {
            // Ctrl+C -> restore old terminal screen and exit cleanly
            0x03 => return PromptOutcome::Exit,
            // Ctrl+D on empty buffer -> exit cleanly
            0x04 if buf.is_empty() => return PromptOutcome::Exit,
            // Ctrl+P -> toggle PLAN / BUILD mode
            0x10 => {
                clear_suggestions_and_draw_plain(prompt_prefix, &buf, cursor, &mut render_state);
                let mut out = io::stdout().lock();
                let _ = out.write_all(b"\r\n");
                let _ = out.flush();
                return PromptOutcome::ToggleMode;
            }
            // Tab -> slash-command, !N recall, Fish case-insensitive path completion, or history
            b'\t' => {
                let matches = matching_slash_commands(&buf);
                if !matches.is_empty() {
                    path_grid = None;
                    let sel = suggest_idx % matches.len();
                    let chosen = matches[sel].0;
                    if buf.eq_ignore_ascii_case(chosen) && matches.len() > 1 {
                        suggest_idx = (sel + 1) % matches.len();
                        buf = matches[suggest_idx].0.to_string();
                    } else {
                        buf = chosen.to_string();
                    }
                    cursor = buf.chars().count();
                    redraw!(&buf, cursor, suggest_idx);
                } else if let Some(recalled) = lookup_bang_history(&buf, numbered_history) {
                    path_grid = None;
                    buf = recalled.to_string();
                    cursor = buf.chars().count();
                    redraw!(&buf, cursor, suggest_idx);
                } else if let Some((ref grid_matches, sel_opt)) = path_grid.clone() {
                    if !grid_matches.is_empty() {
                        let next_sel = match sel_opt {
                            Some(s) => (s + 1) % grid_matches.len(),
                            None => 0,
                        };
                        let (tok_start, tok_end, _) =
                            crate::path_complete::active_token_range(&buf, cursor);
                        cursor = replace_token_in_buf(
                            &mut buf,
                            tok_start,
                            tok_end,
                            &grid_matches[next_sel].insert_token,
                        );
                        path_grid = Some((grid_matches.clone(), Some(next_sel)));
                        redraw!(&buf, cursor, suggest_idx);
                    }
                } else if let Some(res) = complete_path_token(&buf, cursor, cwd, true) {
                    if res.matches.len() == 1 {
                        cursor = replace_token_in_buf(
                            &mut buf,
                            res.token_start_char,
                            res.token_end_char,
                            &res.matches[0].insert_token,
                        );
                        path_grid = None;
                    } else {
                        let lcp = longest_common_prefix(&res.matches);
                        let expanded_lcp = lcp.as_ref().filter(|p| {
                            p.chars().count() > res.active_token.chars().count()
                                || *p != &res.active_token
                        });
                        if let Some(prefix) = expanded_lcp {
                            cursor = replace_token_in_buf(
                                &mut buf,
                                res.token_start_char,
                                res.token_end_char,
                                prefix,
                            );
                            path_grid = Some((res.matches, None));
                        } else {
                            cursor = replace_token_in_buf(
                                &mut buf,
                                res.token_start_char,
                                res.token_end_char,
                                &res.matches[0].insert_token,
                            );
                            path_grid = Some((res.matches, Some(0)));
                        }
                    }
                    redraw!(&buf, cursor, suggest_idx);
                } else if let Some(full) = matching_history_suggestion(&buf, history) {
                    buf = full.to_string();
                    cursor = buf.chars().count();
                    redraw!(&buf, cursor, suggest_idx);
                }
            }
            // Enter
            b'\r' | b'\n' => {
                if scrollback.is_scrolled() {
                    scrollback.scroll_offset = 0;
                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    render_state = PromptRenderState::default();
                }
                clear_suggestions_and_draw_plain(prompt_prefix, &buf, cursor, &mut render_state);
                let mut out = io::stdout().lock();
                let _ = out.write_all(b"\r\n");
                let _ = out.flush();
                return PromptOutcome::Line(buf);
            }
            // Ctrl+L -> redraw viewport
            0x0c => {
                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                render_state = PromptRenderState::default();
                redraw!(&buf, cursor, suggest_idx);
            }
            // Backspace / DEL
            0x7f | 0x08 => {
                if cursor > 0 {
                    if scrollback.is_scrolled() {
                        scrollback.scroll_offset = 0;
                    }
                    let byte_idx = char_to_byte_idx(&buf, cursor - 1);
                    let next_byte = char_to_byte_idx(&buf, cursor);
                    buf.replace_range(byte_idx..next_byte, "");
                    cursor -= 1;
                    suggest_idx = 0;
                    if scrollback.is_scrolled() {
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                        render_state = PromptRenderState::default();
                    } else {
                        redraw!(&buf, cursor, suggest_idx);
                    }
                }
            }
            // Ctrl+A / Home
            0x01 => {
                cursor = 0;
                redraw!(&buf, cursor, suggest_idx);
            }
            // Ctrl+E / End
            0x05 => {
                cursor = buf.chars().count();
                redraw!(&buf, cursor, suggest_idx);
            }
            // Ctrl+U -> clear line
            0x15 => {
                buf.clear();
                cursor = 0;
                suggest_idx = 0;
                redraw!(&buf, cursor, suggest_idx);
            }
            // Escape sequence (arrows, PgUp/PgDn, SGR mouse wheel)
            0x1b => {
                let Some(seq) = read_escape_sequence(read_raw_byte) else {
                    continue;
                };

                // SGR mouse events: \x1b[<btn;col;rowM
                // btn 64 = wheel up, 65 = wheel down, 35 = motion (hover)
                if seq.starts_with(b"[<") {
                    if let Ok(s) = std::str::from_utf8(&seq[2..]) {
                        let s_clean = s.trim_end_matches(['M', 'm']);
                        let mut parts = s_clean.split(';');
                        let btn = parts.next().and_then(|v| v.parse::<u32>().ok());
                        let m_col = parts
                            .next()
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(0);
                        let m_row = parts
                            .next()
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(0);
                        let (rows, cols) = terminal_size();
                        match decode_wheel_direction(btn) {
                            Some(WheelDirection::Up) => {
                                active_tooltip = None;
                                scrollback.scroll_up(3, rows.saturating_sub(1));
                                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                                render_state = PromptRenderState::default();
                            }
                            Some(WheelDirection::Down) => {
                                active_tooltip = None;
                                scrollback.scroll_down(3);
                                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                                render_state = PromptRenderState::default();
                            }
                            None => match btn {
                                Some(66) | Some(67) => {}
                                Some(35) | Some(32..=34) => {
                                    if let Some(ref mut tip) = active_tooltip {
                                        if tip.rect.contains(m_row, m_col) {
                                            if !tip.expanded {
                                                tip.expanded = true;
                                                let (new_rect, overlay) = render_tooltip_overlay(
                                                    p,
                                                    &tip.doc,
                                                    tip.anchor_row,
                                                    tip.anchor_col,
                                                    true,
                                                    rows,
                                                    cols,
                                                );
                                                tip.rect = new_rect;
                                                let mut out = io::stdout().lock();
                                                let _ = out.write_all(overlay.as_bytes());
                                                let _ = out.flush();
                                            }
                                            continue;
                                        }
                                    }

                                    let layout =
                                        compute_prompt_layout(prompt_prefix, &buf, cursor, cols);
                                    let screen = scrollback.visible_screen_rows(
                                        rows,
                                        cols,
                                        prompt_prefix,
                                        &layout.lines,
                                    );
                                    let hovered_tok = m_row
                                        .checked_sub(1)
                                        .and_then(|r| screen.get(r))
                                        .and_then(|line| extract_token_at_col(line, m_col));

                                    if let Some(tok) = hovered_tok {
                                        let already_same = active_tooltip
                                            .as_ref()
                                            .map(|t| t.doc.cmd == tok && !t.expanded)
                                            .unwrap_or(false);
                                        if !already_same {
                                            if active_tooltip.is_some() {
                                                active_tooltip = None;
                                                scrollback.render_viewport(
                                                    p,
                                                    prompt_prefix,
                                                    &buf,
                                                    cursor,
                                                );
                                                render_state = PromptRenderState::default();
                                                redraw!(&buf, cursor, suggest_idx);
                                            }
                                            if let Some(doc) = hover_cache.resolve(&tok, cwd, cfg) {
                                                let (rect, overlay) = render_tooltip_overlay(
                                                    p, &doc, m_row, m_col, false, rows, cols,
                                                );
                                                let mut out = io::stdout().lock();
                                                let _ = out.write_all(overlay.as_bytes());
                                                let _ = out.flush();
                                                active_tooltip = Some(ActiveTooltip {
                                                    doc,
                                                    anchor_row: m_row,
                                                    anchor_col: m_col,
                                                    expanded: false,
                                                    rect,
                                                });
                                            }
                                        }
                                    } else {
                                        dismiss_tooltip!();
                                    }
                                }
                                _ => {}
                            },
                        }
                    }
                    continue;
                }

                // X10 mouse fallback: \x1b[M <btn> <x> <y>
                if seq == b"[M" {
                    let m3 = consume_x10_mouse_tail(read_raw_byte);
                    let btn = m3[0].saturating_sub(32) as u32;
                    let (rows, _) = terminal_size();
                    match decode_wheel_direction(Some(btn)) {
                        Some(WheelDirection::Up) => {
                            scrollback.scroll_up(3, rows.saturating_sub(1));
                            scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            render_state = PromptRenderState::default();
                        }
                        Some(WheelDirection::Down) => {
                            scrollback.scroll_down(3);
                            scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            render_state = PromptRenderState::default();
                        }
                        None => {}
                    }
                    continue;
                }

                match seq.as_slice() {
                    b"[5~" => {
                        let (rows, _) = terminal_size();
                        scrollback.scroll_up(rows.saturating_sub(3).max(3), rows.saturating_sub(1));
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                        render_state = PromptRenderState::default();
                    }
                    b"[6~" => {
                        let (rows, _) = terminal_size();
                        scrollback.scroll_down(rows.saturating_sub(3).max(3));
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                        render_state = PromptRenderState::default();
                    }
                    b"[Z" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + matches.len() - 1) % matches.len();
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    b"[A" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + matches.len() - 1) % matches.len();
                            redraw!(&buf, cursor, suggest_idx);
                        } else if !history.is_empty() {
                            let next = match hist_idx {
                                None => {
                                    saved_draft = buf.clone();
                                    history.len() - 1
                                }
                                Some(i) => i.saturating_sub(1),
                            };
                            hist_idx = Some(next);
                            buf = history[next].clone();
                            cursor = buf.chars().count();
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    b"[B" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + 1) % matches.len();
                            redraw!(&buf, cursor, suggest_idx);
                        } else if let Some(i) = hist_idx {
                            if i + 1 < history.len() {
                                let next = i + 1;
                                hist_idx = Some(next);
                                buf = history[next].clone();
                            } else {
                                hist_idx = None;
                                buf = saved_draft.clone();
                            }
                            cursor = buf.chars().count();
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    b"[C" => {
                        if cursor < buf.chars().count() {
                            cursor += 1;
                            redraw!(&buf, cursor, suggest_idx);
                        } else if let Some(full) = matching_history_suggestion(&buf, history) {
                            buf = full.to_string();
                            cursor = buf.chars().count();
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    b"[D" => {
                        if cursor > 0 {
                            cursor -= 1;
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    b"[H" | b"OH" => {
                        cursor = 0;
                        redraw!(&buf, cursor, suggest_idx);
                    }
                    b"[F" | b"OF" => {
                        cursor = buf.chars().count();
                        redraw!(&buf, cursor, suggest_idx);
                    }
                    b"[3~" => {
                        let len = buf.chars().count();
                        if cursor < len {
                            let b0 = char_to_byte_idx(&buf, cursor);
                            let b1 = char_to_byte_idx(&buf, cursor + 1);
                            buf.replace_range(b0..b1, "");
                            suggest_idx = 0;
                            redraw!(&buf, cursor, suggest_idx);
                        }
                    }
                    _ => {}
                }
            }
            // Printable ASCII or UTF-8
            _ if b >= 0x20 => {
                let Some(ch) = decode_utf8_char(b, read_raw_byte) else {
                    continue;
                };
                suggest_idx = 0;
                if scrollback.is_scrolled() {
                    scrollback.scroll_offset = 0;
                    let byte_idx = char_to_byte_idx(&buf, cursor);
                    buf.insert(byte_idx, ch);
                    cursor += 1;
                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    render_state = PromptRenderState::default();
                } else {
                    let byte_idx = char_to_byte_idx(&buf, cursor);
                    buf.insert(byte_idx, ch);
                    cursor += 1;
                    redraw!(&buf, cursor, suggest_idx);
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WheelDirection {
    Up,
    Down,
}

fn decode_wheel_direction(btn: Option<u32>) -> Option<WheelDirection> {
    let base = btn? & !0x1c;
    match base {
        64 => Some(WheelDirection::Up),
        65 => Some(WheelDirection::Down),
        _ => None,
    }
}

fn read_escape_sequence<F: FnMut() -> Option<u8>>(mut next_byte: F) -> Option<Vec<u8>> {
    let first_seq = next_byte()?;
    let mut seq = vec![first_seq];
    if first_seq == b'[' || first_seq == b'O' {
        while seq.len() < 32 {
            let Some(nb) = next_byte() else {
                break;
            };
            seq.push(nb);
            if (0x40..=0x7e).contains(&nb) {
                break;
            }
        }
    }
    Some(seq)
}

fn consume_x10_mouse_tail<F: FnMut() -> Option<u8>>(mut next_byte: F) -> [u8; 3] {
    let mut m3 = [32u8; 3];
    for item in &mut m3 {
        *item = next_byte().unwrap_or(32);
    }
    m3
}

fn decode_utf8_char<F: FnMut() -> Option<u8>>(first: u8, mut next_byte: F) -> Option<char> {
    if first < 0x80 {
        return Some(first as char);
    }
    let width = utf8_width(first);
    let mut ubuf = vec![first];
    for _ in 1..width {
        let Some(nb) = next_byte() else {
            break;
        };
        ubuf.push(nb);
    }
    std::str::from_utf8(&ubuf).ok()?.chars().next()
}

fn utf8_width(first: u8) -> usize {
    if first & 0b1110_0000 == 0b1100_0000 {
        2
    } else if first & 0b1111_0000 == 0b1110_0000 {
        3
    } else if first & 0b1111_1000 == 0b1111_0000 {
        4
    } else {
        1
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(idx, _)| idx)
        .unwrap_or(s.len())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PromptRenderState {
    pub cursor_row: usize,
    pub total_rows: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptWrappedLayout {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

pub fn compute_prompt_layout(
    prompt_prefix: &str,
    input: &str,
    cursor_chars: usize,
    terminal_cols: usize,
) -> PromptWrappedLayout {
    let prefix_w = visible_char_len(prompt_prefix) + 1;
    let cols = terminal_cols.max(20);
    let max_w_0 = cols.saturating_sub(prefix_w).max(10);
    let max_w_cont = cols.saturating_sub(2).max(10);

    if input.is_empty() {
        return PromptWrappedLayout {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: prefix_w + 1,
        };
    }

    struct Token<'a> {
        text: &'a str,
        start: usize,
        len: usize,
        is_whitespace: bool,
    }

    let mut tokens: Vec<Token> = Vec::new();
    let mut cur_start = 0usize;
    let mut cur_is_ws = false;
    let mut cur_byte_start = 0usize;

    for (char_idx, (byte_idx, ch)) in input.char_indices().enumerate() {
        let is_ws = ch.is_whitespace();
        if char_idx == 0 {
            cur_start = 0;
            cur_is_ws = is_ws;
            cur_byte_start = byte_idx;
        } else if is_ws != cur_is_ws {
            tokens.push(Token {
                text: &input[cur_byte_start..byte_idx],
                start: cur_start,
                len: char_idx - cur_start,
                is_whitespace: cur_is_ws,
            });
            cur_start = char_idx;
            cur_is_ws = is_ws;
            cur_byte_start = byte_idx;
        }
    }
    let total_chars = input.chars().count();
    if total_chars > cur_start {
        tokens.push(Token {
            text: &input[cur_byte_start..],
            start: cur_start,
            len: total_chars - cur_start,
            is_whitespace: cur_is_ws,
        });
    }

    let mut lines: Vec<String> = Vec::new();
    let mut cur_line = String::new();
    let mut cur_line_w = 0usize;
    let mut cur_row = 0usize;
    let mut cursor_pos: Option<(usize, usize)> = None;

    let get_pref_w = |row: usize| if row == 0 { prefix_w } else { 2 };
    let get_max_w = |row: usize| if row == 0 { max_w_0 } else { max_w_cont };

    for tok in tokens {
        let mut max_w = get_max_w(cur_row);
        let pref_w = get_pref_w(cur_row);

        if !tok.is_whitespace {
            if cur_line_w + tok.len <= max_w {
                if cursor_pos.is_none()
                    && cursor_chars >= tok.start
                    && cursor_chars <= tok.start + tok.len
                {
                    cursor_pos = Some((
                        cur_row,
                        pref_w + cur_line_w + (cursor_chars - tok.start) + 1,
                    ));
                }
                cur_line.push_str(tok.text);
                cur_line_w += tok.len;
            } else {
                if cur_line_w > 0 {
                    lines.push(cur_line.trim_end().to_string());
                    cur_line.clear();
                    cur_row += 1;
                    max_w = get_max_w(cur_row);
                }
                let cur_pref = get_pref_w(cur_row);

                let mut rem_text = tok.text;
                let mut rem_start = tok.start;
                let mut rem_len = tok.len;

                while rem_len > max_w {
                    let split_byte = rem_text
                        .char_indices()
                        .nth(max_w)
                        .map(|(i, _)| i)
                        .unwrap_or(rem_text.len());
                    let chunk = &rem_text[..split_byte];
                    if cursor_pos.is_none()
                        && cursor_chars >= rem_start
                        && cursor_chars <= rem_start + max_w
                    {
                        cursor_pos = Some((cur_row, cur_pref + (cursor_chars - rem_start) + 1));
                    }
                    lines.push(chunk.to_string());
                    cur_row += 1;
                    rem_start += max_w;
                    rem_len -= max_w;
                    rem_text = &rem_text[split_byte..];
                    max_w = get_max_w(cur_row);
                }

                let cur_pref = get_pref_w(cur_row);
                if cursor_pos.is_none()
                    && cursor_chars >= rem_start
                    && cursor_chars <= rem_start + rem_len
                {
                    cursor_pos = Some((cur_row, cur_pref + (cursor_chars - rem_start) + 1));
                }
                cur_line.push_str(rem_text);
                cur_line_w = rem_len;
            }
        } else {
            if cur_line_w + tok.len <= max_w {
                if cursor_pos.is_none()
                    && cursor_chars >= tok.start
                    && cursor_chars <= tok.start + tok.len
                {
                    cursor_pos = Some((
                        cur_row,
                        pref_w + cur_line_w + (cursor_chars - tok.start) + 1,
                    ));
                }
                cur_line.push_str(tok.text);
                cur_line_w += tok.len;
            } else {
                if cursor_pos.is_none()
                    && cursor_chars >= tok.start
                    && cursor_chars <= tok.start + tok.len
                {
                    let capped = (cursor_chars - tok.start).min(max_w.saturating_sub(cur_line_w));
                    cursor_pos = Some((cur_row, pref_w + cur_line_w + capped + 1));
                }
                lines.push(cur_line.trim_end().to_string());
                cur_line.clear();
                cur_row += 1;
                cur_line_w = 0;
            }
        }
    }

    lines.push(cur_line);

    let (cursor_row, cursor_col) = cursor_pos.unwrap_or_else(|| {
        let last_row = lines.len().saturating_sub(1);
        let pref = get_pref_w(last_row);
        let last_chars = lines.last().map(|l| l.chars().count()).unwrap_or(0);
        (last_row, pref + last_chars + 1)
    });

    PromptWrappedLayout {
        lines,
        cursor_row,
        cursor_col,
    }
}

fn clear_suggestions_and_draw_plain(
    prompt_prefix: &str,
    input: &str,
    cursor_chars: usize,
    render_state: &mut PromptRenderState,
) {
    let (_, cols) = terminal_size();
    let layout = compute_prompt_layout(prompt_prefix, input, cursor_chars, cols);
    let mut out = io::stdout().lock();
    if render_state.cursor_row > 0 {
        let _ = write!(out, "\x1b[{}A", render_state.cursor_row);
    }
    let _ = write!(out, "\r\x1b[J");
    for (i, line) in layout.lines.iter().enumerate() {
        if i == 0 {
            let _ = write!(out, "{prompt_prefix} {line}");
        } else {
            let _ = write!(out, "\r\n  {line}");
        }
    }
    let _ = out.flush();
    *render_state = PromptRenderState::default();
}

#[allow(clippy::too_many_arguments)]
fn redraw_prompt_with_suggestions(
    p: &Palette,
    prompt_prefix: &str,
    footer_line: &str,
    input: &str,
    cursor_chars: usize,
    suggest_idx: usize,
    history: &[String],
    numbered_history: &[HistoryEntry],
    cwd: &Path,
    path_grid: Option<&(Vec<PathMatch>, Option<usize>)>,
    render_state: &mut PromptRenderState,
) {
    let (rows, cols) = terminal_size();
    let layout = compute_prompt_layout(prompt_prefix, input, cursor_chars, cols);

    let mut out_str = String::with_capacity(4096);

    // 1. Move cursor UP to row 0 of previous render if it was on a wrapped row
    if render_state.cursor_row > 0 {
        out_str.push_str(&format!("\x1b[{}A", render_state.cursor_row));
    }
    // 2. Move to column 1 and clear to bottom of screen
    out_str.push_str("\r\x1b[J");

    // 3. Print the wrapped prompt lines
    let last_idx = layout.lines.len().saturating_sub(1);
    for (i, line) in layout.lines.iter().enumerate() {
        if i == 0 {
            out_str.push_str(&format!("{prompt_prefix} {line}"));
        } else {
            out_str.push_str(&format!("\r\n  {line}"));
        }
    }

    // 4. Ghost text or slash command suggestions
    let matches = matching_slash_commands(input);
    let mut extra_rows = 0usize;

    if !matches.is_empty() {
        let sel = suggest_idx % matches.len();
        let (sel_cmd, _) = matches[sel];
        if cursor_chars == input.chars().count() && sel_cmd.len() > input.len() {
            let suffix = &sel_cmd[input.len()..];
            out_str.push_str(&p.slate(&format!("{suffix}  [Tab]")));
        }

        let shown = matches.len().min(MAX_SUGGESTIONS_SHOWN);
        let start = if sel >= shown { sel + 1 - shown } else { 0 };
        for (offset, (cmd, desc)) in matches.iter().skip(start).take(shown).enumerate() {
            let i = start + offset;
            out_str.push_str("\r\n");
            let line_plain = format!("  {cmd:<14} — {desc}");
            let max_w = cols.saturating_sub(3);
            let clipped: String = if line_plain.chars().count() > max_w {
                let mut t: String = line_plain.chars().take(max_w.saturating_sub(3)).collect();
                t.push_str("...");
                t
            } else {
                line_plain
            };
            if i == sel {
                out_str.push_str(&p.cyan_cmd(&format!("▸{}", &clipped[1..])));
            } else {
                out_str.push_str(&p.slate(&clipped));
            }
        }
        extra_rows = shown;
    } else if let Some((grid_matches, sel_opt)) = path_grid {
        let grid_lines = format_fish_grid_lines(p, grid_matches, *sel_opt, cols);
        extra_rows = grid_lines.len();
        for gl in grid_lines {
            out_str.push_str("\r\n");
            out_str.push_str(&gl);
        }
    } else if cursor_chars == input.chars().count() {
        let max_avail = if layout.lines.len() == 1 {
            cols.saturating_sub(visible_char_len(prompt_prefix) + 1)
        } else {
            cols.saturating_sub(2)
        };
        let last_len = layout.lines.last().map(|l| l.chars().count()).unwrap_or(0);
        // Leave at least 1 cell before terminal right edge so ghost text NEVER wraps.
        let rem_w = max_avail.saturating_sub(last_len).saturating_sub(1);

        if rem_w >= 4 {
            let raw_ghost = if let Some(recalled) = lookup_bang_history(input, numbered_history) {
                Some(format!(" -> {recalled}"))
            } else if let Some(path_res) = complete_path_token(input, cursor_chars, cwd, false) {
                let top = &path_res.matches[0].insert_token;
                if let Some(rest) = top.strip_prefix(&path_res.active_token) {
                    if !rest.is_empty() {
                        Some(rest.to_string())
                    } else {
                        None
                    }
                } else {
                    Some(format!(" -> {top}"))
                }
            } else {
                matching_history_suggestion(input, history)
                    .map(|full| full[input.len()..].to_string())
            };

            if let Some(suffix) = raw_ghost {
                let capped = cap_ghost_suffix(&suffix, MAX_GHOST_SUFFIX_CHARS);
                let disp = if capped.chars().count() + 6 <= rem_w {
                    format!("{capped} [Tab]")
                } else if capped.chars().count() <= rem_w {
                    capped
                } else {
                    let take_n = rem_w.saturating_sub(3);
                    if take_n > 0 {
                        let s: String = suffix.chars().take(take_n).collect();
                        format!("{s}...")
                    } else {
                        String::new()
                    }
                };
                if !disp.is_empty() {
                    out_str.push_str(&p.slate(&disp));
                }
            }
        }
    }

    // 5. Position cursor exactly at (layout.cursor_row, layout.cursor_col)
    let current_row = last_idx + extra_rows;
    let up_moves = current_row.saturating_sub(layout.cursor_row);
    if up_moves > 0 {
        out_str.push_str(&format!("\x1b[{}A", up_moves));
    }
    out_str.push_str(&format!("\x1b[{}G", layout.cursor_col));

    // 6. Pin OpenCode status bar at the very bottom row of the terminal
    if !footer_line.trim().is_empty() && rows >= 4 {
        let plain_len = visible_char_len(footer_line);
        let rendered_footer = if plain_len <= cols {
            let pad = cols.saturating_sub(plain_len);
            if p.enabled {
                format!("{footer_line}\x1b[48;5;235m{}\x1b[0m", " ".repeat(pad))
            } else {
                footer_line.to_string()
            }
        } else {
            let clipped: String = strip_ansi_plain(footer_line)
                .chars()
                .take(cols.saturating_sub(3))
                .collect();
            p.slate(&format!("{clipped}..."))
        };
        out_str.push_str(&format!(
            "\x1b[s\x1b[{rows};1H\x1b[2K{rendered_footer}\x1b[u"
        ));
    }

    let mut out = io::stdout().lock();
    let _ = out.write_all(out_str.as_bytes());
    let _ = out.flush();

    render_state.cursor_row = layout.cursor_row;
    render_state.total_rows = layout.lines.len() + extra_rows;
}

pub fn visible_char_len(s: &str) -> usize {
    let mut count = 0usize;
    let mut chars = s.chars().peekable();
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
        } else if !c.is_control() {
            count += 1;
        }
    }
    count
}

#[cfg(unix)]
pub fn terminal_size() -> (usize, usize) {
    use std::os::raw::{c_int, c_ulong, c_ushort};
    #[repr(C)]
    struct WinSize {
        ws_row: c_ushort,
        ws_col: c_ushort,
        ws_xpixel: c_ushort,
        ws_ypixel: c_ushort,
    }
    const STDOUT_FILENO: c_int = 1;
    const TIOCGWINSZ: c_ulong = 0x5413;
    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }
    let mut ws = WinSize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    unsafe {
        ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut ws);
    }
    ((ws.ws_row as usize).max(6), (ws.ws_col as usize).max(20))
}

#[cfg(windows)]
pub fn terminal_size() -> (usize, usize) {
    #[repr(C)]
    struct Coord {
        x: i16,
        y: i16,
    }
    #[repr(C)]
    struct SmallRect {
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
    }
    #[repr(C)]
    struct ConsoleScreenBufferInfo {
        dw_size: Coord,
        dw_cursor_position: Coord,
        w_attributes: u16,
        sr_window: SmallRect,
        dw_maximum_window_size: Coord,
    }
    use std::os::raw::c_void;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> *mut c_void;
        fn GetConsoleScreenBufferInfo(
            hConsoleOutput: *mut c_void,
            lpConsoleScreenBufferInfo: *mut ConsoleScreenBufferInfo,
        ) -> i32;
    }
    let mut info = ConsoleScreenBufferInfo {
        dw_size: Coord { x: 80, y: 24 },
        dw_cursor_position: Coord { x: 0, y: 0 },
        w_attributes: 0,
        sr_window: SmallRect {
            left: 0,
            top: 0,
            right: 79,
            bottom: 23,
        },
        dw_maximum_window_size: Coord { x: 80, y: 24 },
    };
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if !h.is_null() && h as isize != -1 && GetConsoleScreenBufferInfo(h, &mut info) != 0 {
            let rows = (info.sr_window.bottom - info.sr_window.top + 1) as usize;
            let cols = (info.sr_window.right - info.sr_window.left + 1) as usize;
            return (rows.max(6), cols.max(20));
        }
    }
    (24, 80)
}

#[cfg(all(not(unix), not(windows)))]
pub fn terminal_size() -> (usize, usize) {
    (24, 80)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollback_scrolls_up_and_down_cleanly() {
        let initial: Vec<String> = (0..50).map(|i| format!("line {i}")).collect();
        let mut sb = Scrollback::new(initial);
        assert_eq!(sb.scroll_offset, 0);
        sb.scroll_up(6, 20);
        assert_eq!(sb.scroll_offset, 6);
        sb.scroll_up(100, 20);
        assert_eq!(sb.scroll_offset, 30);
        sb.scroll_down(5);
        assert_eq!(sb.scroll_offset, 25);
        sb.push_line("new output");
        assert_eq!(sb.scroll_offset, 0);
    }

    #[test]
    fn visible_len_strips_ansi() {
        assert_eq!(visible_char_len("\x1b[1;38;5;33mterminos❯\x1b[0m"), 9);
    }

    #[test]
    fn slash_command_matching_filters_cleanly() {
        let all = matching_slash_commands("/");
        assert_eq!(all.len(), SLASH_COMMANDS.len());

        let cl = matching_slash_commands("/cl");
        assert_eq!(cl.len(), 2);
        assert_eq!(cl[0].0, "/clear");
        assert_eq!(cl[1].0, "/clear-memory");

        let mo = matching_slash_commands("/m");
        assert_eq!(mo.len(), 3);
        assert_eq!(mo[0].0, "/model");
        assert_eq!(mo[1].0, "/mcp");
        assert_eq!(mo[2].0, "/memory");

        assert!(matching_slash_commands("/model 2").is_empty());
        assert!(matching_slash_commands("ls").is_empty());
    }

    #[test]
    fn history_autosuggestion_picks_most_recent_match() {
        let hist = vec![
            "git status".to_string(),
            "ls -la".to_string(),
            "git commit -m fix".to_string(),
        ];
        assert_eq!(
            matching_history_suggestion("git ", &hist),
            Some("git commit -m fix")
        );
        assert_eq!(matching_history_suggestion("ls", &hist), Some("ls -la"));
        assert_eq!(matching_history_suggestion("ls -la", &hist), None);
        assert_eq!(matching_history_suggestion("/m", &hist), None);
    }

    #[test]
    fn prompt_layout_wraps_long_input_cleanly_on_word_boundaries() {
        let prefix = "terminos❯"; // visible len 9 + 1 = 10
        let input = "ok so I am using omarchy over here in the VMWare and in the bar of the";
        // Terminal width 40 cols:
        // Line 0 avail: 40 - 10 = 30 chars
        // Line 1+ avail: 40 - 2 = 38 chars
        let layout = compute_prompt_layout(prefix, input, input.chars().count(), 40);
        assert!(layout.lines.len() >= 2);
        // Ensure no line exceeds available width
        assert!(layout.lines[0].chars().count() <= 30);
        for line in &layout.lines[1..] {
            assert!(line.chars().count() <= 38);
        }
        // Words should not be split in half if they can fit on the next line
        assert_eq!(layout.cursor_row, layout.lines.len() - 1);
    }

    #[test]
    fn prompt_layout_positions_cursor_across_wrapped_lines() {
        let prefix = "terminos❯";
        let input = "first line text that will trigger wrapping to second line";
        // cursor at 0 -> line 0, column 11
        let l0 = compute_prompt_layout(prefix, input, 0, 35);
        assert_eq!(l0.cursor_row, 0);
        assert_eq!(l0.cursor_col, 11);

        // cursor at end -> last line, appropriate column
        let end_idx = input.chars().count();
        let lend = compute_prompt_layout(prefix, input, end_idx, 35);
        assert_eq!(lend.cursor_row, lend.lines.len() - 1);
        let expected_col = 2 + lend.lines.last().unwrap().chars().count() + 1;
        assert_eq!(lend.cursor_col, expected_col);
    }

    #[test]
    fn ghost_suffix_is_capped_to_20_chars_and_bang_history_parses() {
        let long = "abcdefghijklmnopqrstuvwxyz0123456789";
        let capped = cap_ghost_suffix(long, MAX_GHOST_SUFFIX_CHARS);
        assert_eq!(capped, "abcdefghijklmnopqrst...");
        assert_eq!(cap_ghost_suffix("status", MAX_GHOST_SUFFIX_CHARS), "status");

        assert_eq!(parse_bang_history_num("!34"), Some(34));
        assert_eq!(parse_bang_history_num("!0"), None);
        assert_eq!(parse_bang_history_num("!abc"), None);
    }

    #[test]
    fn read_line_ignores_trackpad_and_mouse_scroll_escapes() {
        let mut bytes = b"3\x1b[B\x1b[B\x1b[A\x1b[A\x1bOA\x1bOB\x1b[<65;40;12M\x1b[<64;40;12M\x1b[M\x60\x2a\x28\r"
            .iter()
            .copied();
        let mut echo_buf = Vec::new();
        let out = read_line_from_bytes(true, || bytes.next(), &mut echo_buf);
        assert_eq!(out, "3");
        let echoed = String::from_utf8_lossy(&echo_buf);
        assert_eq!(echoed, "3\r\n");
        assert!(!echoed.contains("[A"));
        assert!(!echoed.contains("[B"));
    }

    #[test]
    fn wheel_decoder_handles_plain_and_modified_scroll() {
        assert_eq!(decode_wheel_direction(Some(64)), Some(WheelDirection::Up));
        assert_eq!(decode_wheel_direction(Some(65)), Some(WheelDirection::Down));
        // With Ctrl/Shift modifier bits (4 | 16)
        assert_eq!(
            decode_wheel_direction(Some(64 | 16)),
            Some(WheelDirection::Up)
        );
        assert_eq!(
            decode_wheel_direction(Some(65 | 4)),
            Some(WheelDirection::Down)
        );
        // Horizontal trackpad scroll (66/67) or motion (35) ignored cleanly
        assert_eq!(decode_wheel_direction(Some(66)), None);
        assert_eq!(decode_wheel_direction(Some(67)), None);
        assert_eq!(decode_wheel_direction(Some(35)), None);
    }
}
