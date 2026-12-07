use crate::config::{Config, UiMode};
use crate::hover_docs::{
    extract_token_at_col, render_tooltip_overlay, ActiveTooltip, HoverDocCache,
};
use crate::memory::HistoryEntry;
use crate::path_complete::{
    complete_path_token, format_fish_grid_lines, longest_common_prefix, replace_token_in_buf,
    PathMatch,
};
use crate::subagent::{hub, hub_version, MouseSplitAction, SplitPaneLayout, SubagentStatus};
use crate::theme::{
    compute_stock_box_geometry, render_stock_composer_meta_row, render_stock_footer_line,
    stock_composer_bg_seq,
};
use crate::ui::{render_centered_hero, LogoInfo, Palette};
use std::collections::VecDeque;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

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
        "Switch UI layout (terminos/stock, opencode, minimal, split, custom)",
    ),
    (
        "/themes",
        "Switch surface theme (stock, stock-transparent, opencode-slate, nord)",
    ),
    (
        "/model",
        "Switch or add model (Gemini, Anthropic, OpenAI, Custom)",
    ),
    ("/new", "Start a new persistent session"),
    (
        "/session",
        "List, resume, fork, rename, export, or import sessions",
    ),
    ("/undo", "Revert file edits made in the last turn"),
    ("/redo", "Reapply previously undone turn file edits"),
    (
        "/diff",
        "Open scrollable diff viewer for uncommitted / session changes",
    ),
    (
        "/stats",
        "Show token usage, RPM, session counts, and live RAM",
    ),
    ("/editor", "Compose prompt in external $EDITOR / $VISUAL"),
    (
        "/btw",
        "Ask a quick side question without changing session context",
    ),
    ("/init", "Generate or update project AGENTS.md instructions"),
    ("/copy", "Copy last assistant reply to clipboard"),
    (
        "/timeline",
        "Inspect message & turn timeline in the current session",
    ),
    ("/stash", "Save or pop stashed prompt draft (Ctrl+S)"),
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
    (
        "/subagent",
        "Manage split-pane subagent terminals, tabs, and parallel spawns",
    ),
    (
        "/rate-limit",
        "View or set shared RPM limit cap for subagents (default 10 RPM)",
    ),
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

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = needle.chars();
    let Some(mut cur) = chars.next() else {
        return true;
    };
    for h in haystack.chars() {
        if h == cur {
            if let Some(next) = chars.next() {
                cur = next;
            } else {
                return true;
            }
        }
    }
    false
}

fn normalize_slash_token(s: &str) -> String {
    s.trim_start_matches('/')
        .chars()
        .filter(|c| *c != '-' && *c != '_')
        .collect()
}

pub fn matching_slash_commands(input: &str) -> Vec<(&'static str, &'static str)> {
    if !input.starts_with('/') || input.contains(char::is_whitespace) {
        return Vec::new();
    }
    let lower = input.to_ascii_lowercase();
    let query_norm = normalize_slash_token(&lower);
    if query_norm.is_empty() {
        return SLASH_COMMANDS.to_vec();
    }

    let mut out = Vec::new();
    fn push_unique(
        out: &mut Vec<(&'static str, &'static str)>,
        item: (&'static str, &'static str),
    ) {
        if !out.iter().any(|(c, _)| *c == item.0) {
            out.push(item);
        }
    }

    // Tier 1: exact prefix match (e.g. "/cl" -> "/clear", "/clear-memory")
    for &item in SLASH_COMMANDS {
        if item.0.starts_with(&lower) {
            push_unique(&mut out, item);
        }
    }
    // Tier 2: hyphen/underscore-insensitive prefix (e.g. "/clearm" -> "/clear-memory")
    for &item in SLASH_COMMANDS {
        if normalize_slash_token(item.0).starts_with(&query_norm) {
            push_unique(&mut out, item);
        }
    }
    // Tier 3: contiguous substring for 2+ char queries (e.g. "/mem" -> "/memory", "/clear-memory")
    if query_norm.chars().count() >= 2 {
        for &item in SLASH_COMMANDS {
            if normalize_slash_token(item.0).contains(&query_norm) {
                push_unique(&mut out, item);
            }
        }
    }
    // Tier 4: ordered subsequence fallback for 2+ char queries (e.g. "/clm" -> "/clear-memory")
    if out.is_empty() && query_norm.chars().count() >= 2 {
        for &item in SLASH_COMMANDS {
            if is_subsequence(&query_norm, &normalize_slash_token(item.0)) {
                push_unique(&mut out, item);
            }
        }
    }
    out
}

/// Filters all slash commands by name OR description substring for the Ctrl+P Command Palette.
pub fn matching_palette_commands(query: &str) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return SLASH_COMMANDS.to_vec();
    }
    SLASH_COMMANDS
        .iter()
        .copied()
        .filter(|(cmd, desc)| {
            cmd.to_ascii_lowercase().contains(&q) || desc.to_ascii_lowercase().contains(&q)
        })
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

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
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

    pub fn max_scroll_offset(&self, visible_rows: usize, cols: usize) -> usize {
        let avail = visible_rows.max(1);
        let wrap_w = cols.max(1);
        let mut total_visual = 0usize;
        for line in &self.lines {
            total_visual +=
                crate::ui::expand_scrollback_line(&Palette { enabled: false }, line, wrap_w, "")
                    .len()
                    .max(1);
        }
        if total_visual <= avail {
            return 0;
        }
        // Count how many leading logical lines fill the top viewport (leaving 1 row for badge)
        let top_budget = avail.saturating_sub(1).max(1);
        let mut used = 0usize;
        let mut top_count = 0usize;
        for line in &self.lines {
            let h =
                crate::ui::expand_scrollback_line(&Palette { enabled: false }, line, wrap_w, "")
                    .len()
                    .max(1);
            if used + h > top_budget && top_count > 0 {
                break;
            }
            used += h;
            top_count += 1;
            if used >= top_budget {
                break;
            }
        }
        self.lines.len().saturating_sub(top_count.max(1))
    }

    pub fn scroll_up(&mut self, delta: usize, visible_rows: usize) -> bool {
        let cols = terminal_size().1;
        let max_off = self.max_scroll_offset(visible_rows, cols);
        let next = (self.scroll_offset + delta).min(max_off);
        let changed = next != self.scroll_offset;
        self.scroll_offset = next;
        changed
    }

    pub fn scroll_down(&mut self, delta: usize) -> bool {
        let next = self.scroll_offset.saturating_sub(delta);
        let changed = next != self.scroll_offset;
        self.scroll_offset = next;
        changed
    }

    pub fn is_scrolled(&self) -> bool {
        self.scroll_offset > 0
    }

    pub fn visual_row_count(&self, avail_rows: usize, cols: usize) -> usize {
        let avail = avail_rows.max(1);
        let wrap_w = cols.max(1);
        let end_idx = self.lines.len().saturating_sub(self.scroll_offset);
        let mut used_rows = 0usize;
        for line in self.lines.iter().take(end_idx).rev() {
            let h =
                crate::ui::expand_scrollback_line(&Palette { enabled: false }, line, wrap_w, "")
                    .len()
                    .max(1);
            if used_rows + h > avail && used_rows > 0 {
                break;
            }
            used_rows += h;
            if used_rows >= avail {
                break;
            }
        }
        let top_gap = if self.scroll_offset > 0 { 1 } else { 0 };
        (used_rows + top_gap).min(avail)
    }

    pub fn render_stock_region_into(
        &self,
        out: &mut String,
        p: &Palette,
        scroll_bottom: usize,
        cols: usize,
        partial_width: bool,
        accent_ansi: &str,
    ) {
        let avail_rows = scroll_bottom.max(1);
        let wrap_w = cols.max(1);
        let end_idx = self.lines.len().saturating_sub(self.scroll_offset);
        let mut chosen_wrapped: Vec<Vec<String>> = Vec::new();
        let mut used_rows = 0usize;
        for line in self.lines.iter().take(end_idx).rev() {
            let wrapped = crate::ui::expand_scrollback_line(p, line, wrap_w, accent_ansi);
            let h = wrapped.len().max(1);
            if used_rows + h > avail_rows && !chosen_wrapped.is_empty() {
                break;
            }
            used_rows += h;
            chosen_wrapped.push(wrapped);
            if used_rows >= avail_rows {
                break;
            }
        }
        chosen_wrapped.reverse();
        let visual_lines: Vec<String> = chosen_wrapped.into_iter().flatten().collect();

        let top_gap = if self.scroll_offset > 0 { 1 } else { 0 };
        let max_lines = avail_rows.saturating_sub(top_gap);
        let skip = visual_lines.len().saturating_sub(max_lines);
        let mut row = 1usize;
        let emit_row = |out: &mut String, r: usize, text: &str| {
            if partial_width {
                let vis = visible_char_len(text).min(cols);
                let pad = cols.saturating_sub(vis);
                out.push_str(&format!("\x1b[{r};1H{text}\x1b[0m{}", " ".repeat(pad)));
            } else {
                out.push_str(&format!("\x1b[{r};1H\x1b[2K{text}"));
            }
        };
        if self.scroll_offset > 0 && row <= scroll_bottom {
            let raw_badge = format!(
                "[scrolled +{} lines — trackpad/wheel down to resume]",
                self.scroll_offset
            );
            let clipped: String = raw_badge.chars().take(cols).collect();
            emit_row(out, row, &p.amber(&clipped));
            row += 1;
        }
        for l in visual_lines.iter().skip(skip) {
            if row > scroll_bottom {
                break;
            }
            emit_row(out, row, l);
            row += 1;
        }
        while row <= scroll_bottom {
            emit_row(out, row, "");
            row += 1;
        }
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
        let wrap_w = cols.max(1);
        let end_idx = self.lines.len().saturating_sub(self.scroll_offset);

        // Pick lines from end_idx backwards up to avail_rows visual rows, word-wrapped to `cols`
        let mut chosen_wrapped: Vec<Vec<String>> = Vec::new();
        let mut used_rows = 0usize;
        for line in self.lines.iter().take(end_idx).rev() {
            let wrapped = crate::markdown::wrap_ansi_line(line, wrap_w);
            let h = wrapped.len().max(1);
            if used_rows + h > avail_rows && !chosen_wrapped.is_empty() {
                break;
            }
            used_rows += h;
            chosen_wrapped.push(wrapped);
            if used_rows >= avail_rows {
                break;
            }
        }
        chosen_wrapped.reverse();
        let visual_lines: Vec<String> = chosen_wrapped.into_iter().flatten().collect();
        let skip = visual_lines.len().saturating_sub(avail_rows);

        let mut out = String::with_capacity(4096);
        out.push_str("\x1b[H\x1b[J");
        for l in visual_lines.iter().skip(skip) {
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
    SubagentFollowup { tab_idx: usize, message: String },
    ToggleMode,
    CycleRecentModel { reverse: bool },
    LeaderCmd(String),
    OpenEditor(String),
    StashToggle(String),
    Exit,
}

pub struct StockDockContext<'a> {
    pub hero_info: LogoInfo<'a>,
    pub has_conversation: bool,
    pub rpm_used: u32,
    pub rpm_limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerLayout {
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

pub fn compute_composer_lines(input: &str, cursor_chars: usize, max_w: usize) -> ComposerLayout {
    let w = max_w.max(12);
    if input.is_empty() {
        return ComposerLayout {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
        };
    }

    let mut lines: Vec<String> = Vec::new();
    let mut cur_line = String::new();
    let mut cur_w = 0usize;
    let mut cursor_row = 0usize;
    let mut cursor_col = 0usize;
    let mut found_cursor = false;

    for (idx, ch) in input.chars().enumerate() {
        if idx == cursor_chars {
            cursor_row = lines.len();
            cursor_col = cur_w;
            found_cursor = true;
        }
        if ch == '\n' {
            lines.push(cur_line);
            cur_line = String::new();
            cur_w = 0;
            continue;
        }
        if cur_w >= w {
            lines.push(cur_line);
            cur_line = String::new();
            cur_w = 0;
            if idx == cursor_chars {
                cursor_row = lines.len();
                cursor_col = 0;
            }
        }
        cur_line.push(ch);
        cur_w += 1;
    }
    if !found_cursor {
        cursor_row = lines.len();
        cursor_col = cur_w;
    }
    lines.push(cur_line);
    ComposerLayout {
        lines,
        cursor_row,
        cursor_col,
    }
}

pub fn compute_dock_geometry(
    rows: usize,
    visible_input_rows: usize,
) -> (usize, usize, usize, usize) {
    let input_h = visible_input_rows.clamp(1, 6);
    let pad_top = if rows >= 10 { 1 } else { 0 };
    let pad_mid = if rows >= 14 { 1 } else { 0 };
    let pad_box_bottom = if rows >= 14 { 1 } else { 0 };
    // Footer sits directly on the final terminal row `rows` (no blank row below footer)
    let pad_below = 0;
    // Keep 1 clean breathing row between chat scroll_bottom and composer_top so chat never touches Ask anything...
    let chat_gap = if rows >= 14 { 1 } else { 0 };
    let dock_h = pad_top + input_h + pad_mid + 1 + pad_box_bottom + pad_below + 1;
    let scroll_bottom = rows.saturating_sub(dock_h + chat_gap).max(2);
    let composer_top = scroll_bottom + 1 + chat_gap;
    (pad_top, input_h, scroll_bottom, composer_top)
}

pub fn decode_leader_key(byte: u8) -> Option<&'static str> {
    match byte.to_ascii_lowercase() {
        b'm' => Some("/model"),
        b'n' => Some("/new"),
        b'l' => Some("/session list"),
        b'u' => Some("/undo"),
        b'r' => Some("/redo"),
        b'd' => Some("/diff"),
        b'c' => Some("/compact"),
        b's' => Some("/stats"),
        b't' => Some("/themes"),
        b'y' => Some("/copy"),
        b'g' => Some("/timeline"),
        b'h' => Some("/help"),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapeAction {
    F2,
    ShiftF2,
    ShiftEnter,
    ShiftTab,
}

pub fn decode_special_escape(seq: &[u8]) -> Option<EscapeAction> {
    match seq {
        b"OQ" | b"[12~" => Some(EscapeAction::F2),
        b"[1;2Q" | b"O1;2Q" | b"[1;2R" => Some(EscapeAction::ShiftF2),
        b"[13;2u" | b"[13;5u" | b"[27;2;13~" | b"\r" | b"\n" => Some(EscapeAction::ShiftEnter),
        b"[Z" => Some(EscapeAction::ShiftTab),
        _ => None,
    }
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

    pub fn read_raw_byte_timeout(timeout_ms: i32) -> Option<u8> {
        match poll_raw_byte_timeout(timeout_ms) {
            super::PollByte::Byte(b) => Some(b),
            _ => None,
        }
    }

    pub fn poll_raw_byte_timeout(timeout_ms: i32) -> super::PollByte {
        #[repr(C)]
        struct PollFd {
            fd: c_int,
            events: i16,
            revents: i16,
        }
        extern "C" {
            fn poll(fds: *mut PollFd, nfds: std::os::raw::c_ulong, timeout: c_int) -> c_int;
        }
        let mut pfd = PollFd {
            fd: STDIN_FILENO,
            events: 0x0001,
            revents: 0,
        };
        let rc = unsafe { poll(&mut pfd, 1, timeout_ms) };
        if rc <= 0 {
            return super::PollByte::Timeout;
        }
        if (pfd.revents & 0x0001) != 0 {
            match read_raw_byte() {
                Some(b) => super::PollByte::Byte(b),
                None => super::PollByte::Eof,
            }
        } else if (pfd.revents & 0x0018) != 0 {
            super::PollByte::Eof
        } else {
            super::PollByte::Timeout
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
        fn GetNumberOfConsoleInputEvents(
            hConsoleInput: *mut c_void,
            lpcNumberOfEvents: *mut u32,
        ) -> i32;
        fn Sleep(dwMilliseconds: u32);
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

    pub fn read_raw_byte_timeout(timeout_ms: i32) -> Option<u8> {
        match poll_raw_byte_timeout(timeout_ms) {
            super::PollByte::Byte(b) => Some(b),
            _ => None,
        }
    }

    pub fn poll_raw_byte_timeout(timeout_ms: i32) -> super::PollByte {
        let handle = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        if handle.is_null() || handle == (-1isize as *mut c_void) {
            return super::PollByte::Eof;
        }
        let mut count = 0u32;
        unsafe {
            if GetNumberOfConsoleInputEvents(handle, &mut count) != 0 && count > 0 {
                return match read_raw_byte() {
                    Some(b) => super::PollByte::Byte(b),
                    None => super::PollByte::Eof,
                };
            }
            if timeout_ms > 0 {
                Sleep(timeout_ms as u32);
                if GetNumberOfConsoleInputEvents(handle, &mut count) != 0 && count > 0 {
                    return match read_raw_byte() {
                        Some(b) => super::PollByte::Byte(b),
                        None => super::PollByte::Eof,
                    };
                }
            }
        }
        super::PollByte::Timeout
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
    pub fn read_raw_byte_timeout(_timeout_ms: i32) -> Option<u8> {
        None
    }
    pub fn poll_raw_byte_timeout(_timeout_ms: i32) -> super::PollByte {
        match read_raw_byte() {
            Some(b) => super::PollByte::Byte(b),
            None => super::PollByte::Eof,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollByte {
    Byte(u8),
    Timeout,
    Eof,
}

use raw_console::{enter_raw, poll_raw_byte_timeout, read_raw_byte, read_raw_byte_timeout};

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
    dock_ctx: Option<&StockDockContext<'_>>,
) -> PromptOutcome {
    if cfg.ui_mode == UiMode::Terminos {
        if let Some(ctx) = dock_ctx {
            return read_prompt_tty_docked(p, scrollback, history, numbered_history, cwd, cfg, ctx);
        }
    }
    if let Some(queued) = hub()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .queued_left_prompts
        .pop_front()
    {
        if !queued.trim().is_empty() {
            scrollback.push_line(format!(
                "{}{}",
                crate::ui::USER_BUBBLE_MARKER,
                queued.trim()
            ));
            scrollback.push_line(String::new());
        }
        return PromptOutcome::Line(queued);
    }

    let _guard = enter_raw();

    let mut buf = {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut h.left_draft_carry)
    };
    let mut cursor = buf.chars().count(); // char index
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
                let Some(seq) = read_escape_sequence(|| read_raw_byte_timeout(25)) else {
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
                                if scrollback.scroll_up(3, rows.saturating_sub(1)) {
                                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                                    render_state = PromptRenderState::default();
                                }
                            }
                            Some(WheelDirection::Down) => {
                                active_tooltip = None;
                                if scrollback.scroll_down(3) {
                                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                                    render_state = PromptRenderState::default();
                                }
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
                            if scrollback.scroll_up(3, rows.saturating_sub(1)) {
                                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                                render_state = PromptRenderState::default();
                            }
                        }
                        Some(WheelDirection::Down) if scrollback.scroll_down(3) => {
                            scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            render_state = PromptRenderState::default();
                        }
                        _ => {}
                    }
                    continue;
                }

                match seq.as_slice() {
                    b"[5~" => {
                        let (rows, _) = terminal_size();
                        if scrollback
                            .scroll_up(rows.saturating_sub(3).max(3), rows.saturating_sub(1))
                        {
                            scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            render_state = PromptRenderState::default();
                        }
                    }
                    b"[6~" => {
                        let (rows, _) = terminal_size();
                        if scrollback.scroll_down(rows.saturating_sub(3).max(3)) {
                            scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            render_state = PromptRenderState::default();
                        }
                    }
                    b"[Z" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + matches.len() - 1) % matches.len();
                            redraw!(&buf, cursor, suggest_idx);
                        } else {
                            clear_suggestions_and_draw_plain(
                                prompt_prefix,
                                &buf,
                                cursor,
                                &mut render_state,
                            );
                            let mut out = io::stdout().lock();
                            let _ = out.write_all(b"\r\n");
                            let _ = out.flush();
                            return PromptOutcome::ToggleMode;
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

pub fn compute_upward_overlay_rows(composer_top: usize, total_items: usize) -> (usize, usize) {
    let max_box_h = composer_top.saturating_sub(1);
    if max_box_h < 3 || total_items == 0 {
        return (1, 0);
    }
    let shown = total_items.min(8).min(max_box_h.saturating_sub(2));
    let box_h = shown + 2;
    let top_row = composer_top.saturating_sub(box_h).max(1);
    (top_row, shown)
}

#[allow(clippy::too_many_arguments)]
fn render_upward_overlay(
    p: &Palette,
    out: &mut String,
    composer_top: usize,
    left_col: usize,
    area_w: usize,
    title: &str,
    items: &[(&str, &str)],
    sel_idx: usize,
) {
    let (top_row, shown) = compute_upward_overlay_rows(composer_top, items.len());
    if shown == 0 {
        return;
    }
    let sel = sel_idx % items.len();
    let start = if sel >= shown { sel + 1 - shown } else { 0 };
    let box_w = area_w.clamp(28, 78);
    let inner_w = box_w.saturating_sub(2);
    let bg = if p.enabled { "\x1b[48;5;235m" } else { "" };
    let rst = if p.enabled { "\x1b[0m" } else { "" };

    let hint = "TAB / ENTER";
    let hdr_gap = inner_w.saturating_sub(title.chars().count() + hint.len() + 4);
    let header_line = format!(
        "{bg}┌─ \x1b[1;38;5;44m{title}\x1b[0m{bg}{} \x1b[38;5;244m{hint}\x1b[0m{bg} ┐{rst}",
        "─".repeat(hdr_gap)
    );
    let header_plain = format!("┌─ {title}{} {hint} ┐", "─".repeat(hdr_gap));
    let header_render = if p.enabled { header_line } else { header_plain };
    out.push_str(&format!("\x1b[{top_row};{left_col}H{header_render}"));

    let col_w = items
        .iter()
        .map(|(c, _)| c.chars().count())
        .max()
        .unwrap_or(16)
        .clamp(14, (inner_w / 2).max(16));

    for (offset, (cmd, desc)) in items.iter().skip(start).take(shown).enumerate() {
        let row = top_row + 1 + offset;
        let idx = start + offset;
        let is_sel = idx == sel;
        let row_bg = if p.enabled {
            if is_sel {
                "\x1b[48;5;237m"
            } else {
                "\x1b[48;5;235m"
            }
        } else {
            ""
        };
        let cmd_clipped: String = cmd.chars().take(col_w).collect();
        let content_raw = format!("{:<w$} - {desc}", cmd_clipped, w = col_w);
        let max_content = inner_w.saturating_sub(3);
        let clipped: String = if content_raw.chars().count() > max_content {
            let take = max_content.saturating_sub(3);
            let s: String = content_raw.chars().take(take).collect();
            format!("{s}...")
        } else {
            content_raw
        };
        let pad = inner_w.saturating_sub(clipped.chars().count() + 2);
        if p.enabled {
            let marker = if is_sel {
                "\x1b[1;38;5;44m▸\x1b[0m"
            } else {
                " "
            };
            let cmd_part = format!("{:<w$}", cmd_clipped, w = col_w);
            let rest = clipped.chars().skip(col_w).collect::<String>();
            let text_style = if is_sel {
                "\x1b[1;38;5;255m"
            } else {
                "\x1b[38;5;245m"
            };
            out.push_str(&format!(
                "\x1b[{row};{left_col}H{row_bg}│{marker}{row_bg} \x1b[38;5;44m{cmd_part}{text_style}{rest}{row_bg}{}│{rst}",
                " ".repeat(pad)
            ));
        } else {
            let marker = if is_sel { ">" } else { " " };
            out.push_str(&format!(
                "\x1b[{row};{left_col}H│{marker} {clipped}{}│",
                " ".repeat(pad)
            ));
        }
    }

    let bottom_row = top_row + 1 + shown;
    out.push_str(&format!(
        "\x1b[{bottom_row};{left_col}H{bg}└{}┘{rst}",
        "─".repeat(inner_w)
    ));
}

#[allow(clippy::too_many_arguments)]
fn redraw_stock_dock_screen(
    p: &Palette,
    scrollback: &Scrollback,
    buf: &str,
    cursor_chars: usize,
    cwd: &Path,
    cfg: &Config,
    ctx: &StockDockContext<'_>,
    suggest_idx: usize,
    palette_open: bool,
    palette_query: &str,
    leader_pending: bool,
    refresh_region: bool,
) {
    redraw_stock_dock_screen_with_overlay(
        p,
        scrollback,
        buf,
        cursor_chars,
        cwd,
        cfg,
        ctx,
        suggest_idx,
        palette_open,
        palette_query,
        leader_pending,
        refresh_region,
        None,
    );
}

type OverlaySpec<'a> = (&'a str, &'a [(&'a str, &'a str)], usize);

fn parse_sgr_mouse_fields(seq: &[u8]) -> Option<(u32, usize, usize, bool)> {
    let s = std::str::from_utf8(seq.strip_prefix(b"[<")?).ok()?;
    let is_release = s.ends_with('m');
    let clean = s.trim_end_matches(['M', 'm']);
    let mut parts = clean.split(';');
    let btn = parts.next()?.parse::<u32>().ok()?;
    let col = parts.next()?.parse::<usize>().ok()?;
    let row = parts.next()?.parse::<usize>().ok()?;
    Some((btn, col, row, is_release))
}

fn tab_status_badge(status: &SubagentStatus) -> (&'static str, &'static str, String) {
    match status {
        SubagentStatus::Running => ("●", "\x1b[1;38;5;44m", "RUN".to_string()),
        SubagentStatus::WaitingLimit {
            rpm_used,
            rpm_limit,
            wait_secs,
        } => (
            "⏳",
            "\x1b[1;38;5;214m",
            format!("WAIT {rpm_used}/{rpm_limit} RPM {wait_secs}s"),
        ),
        SubagentStatus::Done => ("✓", "\x1b[1;38;5;42m", "DONE".to_string()),
        SubagentStatus::Failed => ("✗", "\x1b[1;38;5;196m", "ERR".to_string()),
    }
}

pub fn render_right_subagent_pane(
    p: &Palette,
    out: &mut String,
    layout: SplitPaneLayout,
    rows: usize,
) -> Option<(usize, usize)> {
    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
    let right_w = layout.right_cols;
    let right_col = layout.right_start_col;
    let div_col = layout.div_col;
    let dragging = h.dragging_divider;
    let right_focused = h.right_input_focused;
    let right_buf = h.right_input_buf.clone();
    let right_cur = h.right_input_cursor;

    // Draggable vertical divider across the entire height of the split view
    let div_ch = if dragging { '┃' } else { '│' };
    let div_style = if p.enabled {
        if dragging {
            "\x1b[1;38;5;44m"
        } else {
            "\x1b[38;5;240m"
        }
    } else {
        ""
    };
    let rst = if p.enabled { "\x1b[0m" } else { "" };
    for r in 1..=rows {
        out.push_str(&format!("\x1b[{r};{div_col}H{div_style}{div_ch}{rst}"));
    }

    let blk = if p.enabled { "\x1b[48;5;232m" } else { "" };
    let close_w = 3usize; // " × "
    let tabs_budget = right_w.saturating_sub(close_w);
    h.tab_hitboxes.clear();

    // Row 1: Clickable Subagent Tab Bar + [×] close button
    out.push_str(&format!("\x1b[1;{right_col}H{blk}"));
    let total_tabs = h.tabs.len();
    let active_idx = h.active_tab.min(total_tabs.saturating_sub(1));
    let mut labels: Vec<(usize, String)> = Vec::with_capacity(total_tabs);
    for (idx, t) in h.tabs.iter().enumerate() {
        let (icon, _, _) = tab_status_badge(&t.status);
        let short_name: String = t.name.chars().take(16).collect();
        labels.push((idx, format!(" {icon} {short_name} ")));
    }
    // Slide visible window so active_idx stays inside the tab bar
    let mut start_idx = 0usize;
    let total_label_len: usize = labels.iter().map(|(_, s)| s.chars().count() + 1).sum();
    if total_label_len > tabs_budget && active_idx > 0 {
        let mut acc = labels
            .get(active_idx)
            .map(|(_, s)| s.chars().count() + 1)
            .unwrap_or(0);
        start_idx = active_idx;
        while start_idx > 0 {
            let w = labels[start_idx - 1].1.chars().count() + 1;
            if acc + w > tabs_budget {
                break;
            }
            acc += w;
            start_idx -= 1;
        }
    }

    let mut used_w = 0usize;
    for (idx, raw_lbl) in labels.iter().skip(start_idx) {
        let lbl_len = raw_lbl.chars().count();
        if used_w + lbl_len > tabs_budget {
            break;
        }
        let s_col = right_col + used_w;
        let e_col = s_col + lbl_len.saturating_sub(1);
        h.tab_hitboxes.push((*idx, s_col, e_col));

        let is_act = *idx == active_idx;
        let (_, icon_ansi, _) = tab_status_badge(&h.tabs[*idx].status);
        if p.enabled {
            if is_act {
                out.push_str(&format!("\x1b[48;5;237;1;38;5;255m{}\x1b[0m{blk}", raw_lbl));
            } else {
                out.push_str(&format!("\x1b[48;5;233m{icon_ansi}{raw_lbl}\x1b[0m{blk}"));
            }
        } else if is_act {
            out.push_str(&format!("[{}]", raw_lbl.trim()));
        } else {
            out.push_str(raw_lbl);
        }
        used_w += lbl_len;
        if used_w < tabs_budget {
            out.push(' ');
            used_w += 1;
        }
    }
    if used_w < tabs_budget {
        out.push_str(&" ".repeat(tabs_budget - used_w));
    }
    if right_w >= close_w {
        let close_start = right_col + right_w - close_w;
        let close_end = close_start + close_w - 1;
        h.close_hitbox = Some((close_start, close_end));
        if p.enabled {
            out.push_str("\x1b[48;5;233;38;5;245m × \x1b[0m");
        } else {
            out.push_str(" × ");
        }
    } else {
        h.close_hitbox = None;
        out.push_str(rst);
    }

    let Some(active) = h.tabs.get(active_idx).cloned() else {
        h.right_input_rows = None;
        for r in 2..=rows {
            out.push_str(&format!(
                "\x1b[{r};{right_col}H{blk}{}{rst}",
                " ".repeat(right_w)
            ));
        }
        return None;
    };

    // Row 2: Active subagent status, model, parent link, RPM meter
    if rows >= 2 {
        let (_, status_ansi, status_txt) = tab_status_badge(&active.status);
        let parent_seg = active
            .parent_name
            .as_deref()
            .map(|pn| format!(" ↳ {pn}"))
            .unwrap_or_default();
        let meta_left = format!(" {}{} · {}", active.name, parent_seg, active.model_name);
        let meta_right = format!(
            "[{status_txt}] {}/{} RPM ",
            active.rpm_used, active.rpm_limit
        );
        let l_clip: String = meta_left
            .chars()
            .take(right_w.saturating_sub(meta_right.chars().count() + 1))
            .collect();
        let gap = right_w.saturating_sub(l_clip.chars().count() + meta_right.chars().count());
        if p.enabled {
            out.push_str(&format!(
                "\x1b[2;{right_col}H{blk}\x1b[38;5;252m{l_clip}{}\x1b[0m{blk}{status_ansi}{meta_right}{rst}",
                " ".repeat(gap)
            ));
        } else {
            out.push_str(&format!(
                "\x1b[2;{right_col}H{l_clip}{}{meta_right}",
                " ".repeat(gap)
            ));
        }
    }

    // Row 3: Thin separator rule
    if rows >= 3 {
        let rule = "─".repeat(right_w);
        if p.enabled {
            out.push_str(&format!(
                "\x1b[3;{right_col}H{blk}\x1b[38;5;238m{rule}{rst}"
            ));
        } else {
            out.push_str(&format!("\x1b[3;{right_col}H{rule}"));
        }
    }

    // Reserve generous top & bottom vertical padding inside the right subagent window
    // and multi-row padded input box when terminal height >= 14.
    let padded_layout = rows >= 14;
    let has_sub_input = rows >= 8;
    let body_start = if padded_layout { 5usize } else { 4usize };
    let sep_row = if padded_layout {
        rows.saturating_sub(5)
    } else if has_sub_input {
        rows.saturating_sub(2)
    } else {
        rows
    };
    let body_end = if has_sub_input {
        if padded_layout {
            sep_row.saturating_sub(2)
        } else {
            sep_row.saturating_sub(1)
        }
    } else {
        rows.saturating_sub(1)
    }
    .max(body_start.saturating_sub(1));

    if padded_layout {
        for pad_r in 4..body_start {
            out.push_str(&format!(
                "\x1b[{pad_r};{right_col}H{blk}{}{rst}",
                " ".repeat(right_w)
            ));
        }
    }
    let avail_rows = body_end.saturating_sub(body_start - 1);
    if avail_rows > 0 {
        let wrap_w = right_w.saturating_sub(2).max(12);
        let end_idx = active.lines.len().saturating_sub(active.scroll_offset);
        let mut chosen_wrapped: Vec<Vec<String>> = Vec::new();
        let mut used_rows = 0usize;
        for line in active.lines.iter().take(end_idx).rev() {
            let wrapped = crate::markdown::wrap_ansi_line(line, wrap_w);
            let h_lines = wrapped.len().max(1);
            if used_rows + h_lines > avail_rows && !chosen_wrapped.is_empty() {
                break;
            }
            used_rows += h_lines;
            chosen_wrapped.push(wrapped);
            if used_rows >= avail_rows {
                break;
            }
        }
        chosen_wrapped.reverse();
        let visual_lines: Vec<String> = chosen_wrapped.into_iter().flatten().collect();

        let top_gap = if active.scroll_offset > 0 { 1 } else { 0 };
        let max_lines = avail_rows.saturating_sub(top_gap);
        let skip = visual_lines.len().saturating_sub(max_lines);
        let mut r = body_start;
        if active.scroll_offset > 0 && r <= body_end {
            let badge_raw = format!("[scrolled +{} — wheel down]", active.scroll_offset);
            let badge_clip: String = badge_raw.chars().take(right_w.saturating_sub(2)).collect();
            let pad = right_w.saturating_sub(1 + badge_clip.chars().count());
            if p.enabled {
                out.push_str(&format!(
                    "\x1b[{r};{right_col}H{blk} \x1b[38;5;214m{badge_clip}\x1b[0m{blk}{}{rst}",
                    " ".repeat(pad)
                ));
            } else {
                out.push_str(&format!(
                    "\x1b[{r};{right_col}H {badge_clip}{}",
                    " ".repeat(pad)
                ));
            }
            r += 1;
        }
        for line in visual_lines.iter().skip(skip) {
            if r > body_end {
                break;
            }
            let vis = visible_char_len(line).min(right_w.saturating_sub(1));
            let pad = right_w.saturating_sub(1 + vis);
            if p.enabled {
                out.push_str(&format!(
                    "\x1b[{r};{right_col}H{blk} {line}\x1b[0m{blk}{}{rst}",
                    " ".repeat(pad)
                ));
            } else {
                out.push_str(&format!("\x1b[{r};{right_col}H {line}{}", " ".repeat(pad)));
            }
            r += 1;
        }
        while r <= body_end {
            out.push_str(&format!(
                "\x1b[{r};{right_col}H{blk}{}{rst}",
                " ".repeat(right_w)
            ));
            r += 1;
        }
    }

    let mut right_cursor_pos = None;
    if has_sub_input {
        if padded_layout {
            for pad_r in (body_end + 1)..sep_row {
                out.push_str(&format!(
                    "\x1b[{pad_r};{right_col}H{blk}{}{rst}",
                    " ".repeat(right_w)
                ));
            }
        }
        let box_top_row = if padded_layout { sep_row + 1 } else { rows - 1 };
        let box_bot_row = rows - 1;
        h.right_input_rows = Some((box_top_row, box_bot_row));

        let sep = "─".repeat(right_w);
        if p.enabled {
            out.push_str(&format!(
                "\x1b[{sep_row};{right_col}H{blk}\x1b[38;5;238m{sep}{rst}"
            ));
        } else {
            out.push_str(&format!("\x1b[{sep_row};{right_col}H{sep}"));
        }

        let prompt_tag: String = format!(" {}> ", active.name.chars().take(14).collect::<String>());
        let prompt_len = prompt_tag.chars().count();
        let avail_inp = right_w.saturating_sub(prompt_len + 1).max(4);
        let inp_bg = if p.enabled {
            if right_focused {
                "\x1b[48;5;236m"
            } else {
                "\x1b[48;5;234m"
            }
        } else {
            ""
        };
        let prompt_fg = if p.enabled {
            if right_focused {
                "\x1b[1;38;5;44m"
            } else {
                "\x1b[38;5;244m"
            }
        } else {
            ""
        };
        let txt_fg = if !p.enabled {
            ""
        } else if right_buf.is_empty() {
            "\x1b[38;5;243m"
        } else {
            "\x1b[38;5;255m"
        };

        if padded_layout {
            // Top & bottom padding rows inside subagent input box + 2 wrapped typing lines
            let inp_row1 = sep_row + 2;
            let inp_row2 = sep_row + 3;
            let inp_bot_pad = rows - 1;

            out.push_str(&format!(
                "\x1b[{box_top_row};{right_col}H{inp_bg}{}{rst}",
                " ".repeat(right_w)
            ));

            let (line1, line2, cur_row, cur_col_off) = if right_buf.is_empty() {
                let ph = format!("Message {}... (click or Ctrl+G)", active.name);
                (
                    ph.chars().take(avail_inp).collect::<String>(),
                    String::new(),
                    inp_row1,
                    0usize,
                )
            } else {
                let chars: Vec<char> = right_buf.chars().collect();
                let cpos = right_cur.min(chars.len());
                let max_win = avail_inp * 2;
                let win_start = cpos.saturating_sub(max_win.saturating_sub(1));
                let l1: String = chars.iter().skip(win_start).take(avail_inp).collect();
                let l2: String = chars
                    .iter()
                    .skip(win_start + avail_inp)
                    .take(avail_inp)
                    .collect();
                let rel = cpos.saturating_sub(win_start);
                if rel < avail_inp {
                    (l1, l2, inp_row1, rel)
                } else {
                    (l1, l2, inp_row2, (rel - avail_inp).min(avail_inp))
                }
            };

            let pad1 = right_w.saturating_sub(prompt_len + line1.chars().count());
            out.push_str(&format!(
                "\x1b[{inp_row1};{right_col}H{inp_bg}{prompt_fg}{prompt_tag}\x1b[0m{inp_bg}{txt_fg}{line1}{}{rst}",
                " ".repeat(pad1)
            ));

            let pad2 = right_w.saturating_sub(prompt_len + line2.chars().count());
            out.push_str(&format!(
                "\x1b[{inp_row2};{right_col}H{inp_bg}{}{txt_fg}{line2}{}{rst}",
                " ".repeat(prompt_len),
                " ".repeat(pad2)
            ));

            out.push_str(&format!(
                "\x1b[{inp_bot_pad};{right_col}H{inp_bg}{}{rst}",
                " ".repeat(right_w)
            ));

            if right_focused {
                right_cursor_pos = Some((cur_row, right_col + prompt_len + cur_col_off));
            }
        } else {
            let inp_row = rows - 1;
            let (shown_txt, shown_cursor_off) = if right_buf.is_empty() {
                let ph = format!("Message {}... (click or Ctrl+G)", active.name);
                (ph.chars().take(avail_inp).collect::<String>(), 0usize)
            } else {
                let chars: Vec<char> = right_buf.chars().collect();
                let cpos = right_cur.min(chars.len());
                let start = cpos.saturating_sub(avail_inp.saturating_sub(1));
                let slice: String = chars.iter().skip(start).take(avail_inp).collect();
                (slice, cpos.saturating_sub(start))
            };
            let pad = right_w.saturating_sub(prompt_len + shown_txt.chars().count());
            out.push_str(&format!(
                "\x1b[{inp_row};{right_col}H{inp_bg}{prompt_fg}{prompt_tag}\x1b[0m{inp_bg}{txt_fg}{shown_txt}{}{rst}",
                " ".repeat(pad)
            ));
            if right_focused {
                right_cursor_pos = Some((inp_row, right_col + prompt_len + shown_cursor_off));
            }
        }
    } else {
        h.right_input_rows = None;
    }

    // Final row: Right pane interactive hint bar
    if rows >= 4 {
        let hint_raw =
            " drag │ resize · click tab/input · Ctrl+G focus · Ctrl+] tab · Ctrl+\\ hide";
        let hint_clip: String = hint_raw.chars().take(right_w).collect();
        let pad = right_w.saturating_sub(hint_clip.chars().count());
        if p.enabled {
            out.push_str(&format!(
                "\x1b[{rows};{right_col}H{blk}\x1b[38;5;242m{hint_clip}{}{rst}",
                " ".repeat(pad)
            ));
        } else {
            out.push_str(&format!(
                "\x1b[{rows};{right_col}H{hint_clip}{}",
                " ".repeat(pad)
            ));
        }
    }

    right_cursor_pos
}

#[allow(clippy::too_many_arguments)]
fn draw_left_composer_and_footer(
    out: &mut String,
    p: &Palette,
    buf: &str,
    cursor_chars: usize,
    cwd: &Path,
    cfg: &Config,
    rpm_used: u32,
    rpm_limit: u32,
    leader_pending: bool,
    rows: usize,
    left_w: usize,
    partial: bool,
) -> (usize, usize, usize, usize) {
    let geo = compute_stock_box_geometry(left_w);
    let box_w = geo.box_w.min(left_w);
    let left_col = geo.left_col;
    let max_input_w = box_w.saturating_sub(3).max(12);
    let comp_layout = compute_composer_lines(buf, cursor_chars, max_input_w);
    let (pad_top, input_h, scroll_bottom, composer_top) =
        compute_dock_geometry(rows, comp_layout.lines.len());

    let clear_row_prefix = |out: &mut String, r: usize| {
        if partial {
            out.push_str(&format!("\x1b[{r};1H{}", " ".repeat(left_w)));
        } else {
            out.push_str(&format!("\x1b[{r};1H\x1b[2K"));
        }
    };

    for gap_r in (scroll_bottom + 1)..composer_top {
        clear_row_prefix(out, gap_r);
    }

    let bg = if p.enabled {
        stock_composer_bg_seq(cfg.theme_surface, &cfg.theme_preset)
    } else {
        ""
    };
    let rst = if p.enabled { "\x1b[0m" } else { "" };
    let bar = if p.enabled {
        format!("\x1b[{}m┃\x1b[0m{bg}", cfg.agent_mode.accent_ansi())
    } else {
        "┃".to_string()
    };

    if pad_top > 0 {
        let spaces = " ".repeat(box_w.saturating_sub(1));
        clear_row_prefix(out, composer_top);
        out.push_str(&format!(
            "\x1b[{composer_top};{left_col}H{bg}{bar}{spaces}{rst}"
        ));
    }

    let win_start = if comp_layout.cursor_row >= input_h {
        comp_layout.cursor_row + 1 - input_h
    } else {
        0
    };
    let input_first_row = composer_top + pad_top;
    for slot in 0..input_h {
        let r = input_first_row + slot;
        let line_txt = comp_layout
            .lines
            .get(win_start + slot)
            .map(|s| s.as_str())
            .unwrap_or("");
        clear_row_prefix(out, r);
        if buf.is_empty() && slot == 0 {
            let ph = "Ask anything... \"Fix broken tests\" or type /";
            let clipped_ph: String = ph.chars().take(box_w.saturating_sub(3)).collect();
            let pad = box_w.saturating_sub(2 + clipped_ph.chars().count());
            if p.enabled {
                out.push_str(&format!(
                    "\x1b[{r};{left_col}H{bg}{bar} \x1b[38;5;242m{clipped_ph}\x1b[0m{bg}{}{rst}",
                    " ".repeat(pad)
                ));
            } else {
                out.push_str(&format!("\x1b[{r};{left_col}H{bar} {clipped_ph}"));
            }
        } else {
            let clipped: String = line_txt.chars().take(box_w.saturating_sub(2)).collect();
            let pad = box_w.saturating_sub(2 + clipped.chars().count());
            out.push_str(&format!(
                "\x1b[{r};{left_col}H{bg}{bar} {clipped}{}{rst}",
                " ".repeat(pad)
            ));
        }
    }

    let pad_mid = if rows >= 14 { 1 } else { 0 };
    let pad_box_bottom = if rows >= 14 { 1 } else { 0 };
    let pad_below = 0;
    let meta_row = (input_first_row + input_h + pad_mid)
        .min(rows.saturating_sub(1 + pad_box_bottom + pad_below));
    for r in (input_first_row + input_h)..meta_row {
        let spaces = " ".repeat(box_w.saturating_sub(1));
        clear_row_prefix(out, r);
        out.push_str(&format!("\x1b[{r};{left_col}H{bg}{bar}{spaces}{rst}"));
    }
    let meta_rendered =
        render_stock_composer_meta_row(p, cfg, box_w, rpm_used, rpm_limit, leader_pending);
    clear_row_prefix(out, meta_row);
    out.push_str(&format!("\x1b[{meta_row};{left_col}H{meta_rendered}"));
    let box_end_row = (meta_row + pad_box_bottom).min(rows.saturating_sub(1));
    for r in (meta_row + 1)..=box_end_row {
        let spaces = " ".repeat(box_w.saturating_sub(1));
        clear_row_prefix(out, r);
        out.push_str(&format!("\x1b[{r};{left_col}H{bg}{bar}{spaces}{rst}"));
    }
    for r in (box_end_row + 1)..rows {
        clear_row_prefix(out, r);
    }

    {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        h.left_composer_rows = Some((composer_top, box_end_row));
    }

    let footer_rendered = render_stock_footer_line(p, cwd, cfg, box_w);
    clear_row_prefix(out, rows);
    out.push_str(&format!("\x1b[{rows};{left_col}H{footer_rendered}"));

    let vis_row = comp_layout.cursor_row.saturating_sub(win_start);
    let term_cursor_row = input_first_row + vis_row;
    let term_cursor_col =
        (left_col + 2 + comp_layout.cursor_col).min(left_col + box_w.saturating_sub(1));
    (
        scroll_bottom,
        composer_top,
        term_cursor_row,
        term_cursor_col,
    )
}

fn edit_text_buffer(buf: &mut String, cursor: &mut usize, b: u8) -> bool {
    match b {
        0x7f | 0x08 => {
            if *cursor > 0 {
                let b0 = char_to_byte_idx(buf, *cursor - 1);
                let b1 = char_to_byte_idx(buf, *cursor);
                buf.replace_range(b0..b1, "");
                *cursor -= 1;
                return true;
            }
            false
        }
        0x15 => {
            if !buf.is_empty() {
                buf.clear();
                *cursor = 0;
                return true;
            }
            false
        }
        0x01 => {
            *cursor = 0;
            true
        }
        0x05 => {
            *cursor = buf.chars().count();
            true
        }
        _ if b >= 0x20 => {
            if let Some(ch) = decode_utf8_char(b, read_raw_byte) {
                let byte_idx = char_to_byte_idx(buf, *cursor);
                buf.insert(byte_idx, ch);
                *cursor += 1;
                return true;
            }
            false
        }
        _ => false,
    }
}

pub fn render_live_split_frame_with_draft(
    p: &Palette,
    left_lines: &[String],
    left_scroll: usize,
    left_draft: &str,
    left_cursor: usize,
    cfg: &Config,
    cwd: &Path,
) {
    let (rows, cols) = terminal_size();
    let split = crate::subagent::current_split_layout(cols);
    let left_w = split.map(|s| s.left_cols).unwrap_or(cols);
    let partial = split.is_some();

    let mut display_lines = left_lines.to_vec();
    let running = hub()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .running_summary();
    if !running.is_empty() {
        let items: Vec<String> = running
            .iter()
            .map(|(n, desc, used, lim)| format!("[{n}: {desc} · {used}/{lim} RPM]"))
            .collect();
        display_lines.push(p.emerald(&format!(
            "◆ [Working] Subagent activity: {}",
            items.join(" ")
        )));
    }

    let mut sb = Scrollback::new(display_lines);
    sb.scroll_offset = left_scroll.min(sb.lines.len());
    let mut out = String::with_capacity(8192);
    out.push_str("\x1b[?2026h\x1b[?25l");
    if partial {
        out.push_str("\x1b[r");
    }

    let lim = cfg.limits_for(&cfg.active_resolved_model().id);
    let (scroll_bottom, _composer_top, left_cur_row, left_cur_col) = draw_left_composer_and_footer(
        &mut out,
        p,
        left_draft,
        left_cursor,
        cwd,
        cfg,
        0,
        lim.rpm,
        false,
        rows,
        left_w,
        partial,
    );
    sb.render_stock_region_into(
        &mut out,
        p,
        scroll_bottom,
        left_w,
        partial,
        cfg.agent_mode.accent_ansi(),
    );

    let right_cur = split.and_then(|layout| render_right_subagent_pane(p, &mut out, layout, rows));
    let (cur_r, cur_c) = right_cur.unwrap_or((left_cur_row, left_cur_col));
    out.push_str(&format!("\x1b[{cur_r};{cur_c}H\x1b[?25h\x1b[?2026l"));
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}

pub fn monitor_live_split_until(
    p: &Palette,
    left_lines: &Arc<Mutex<Vec<String>>>,
    cfg: &Config,
    cwd: &Path,
    done: &AtomicBool,
) {
    let _guard = enter_raw();
    let mut left_scroll = 0usize;
    let mut left_draft = {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut h.left_draft_carry)
    };
    let mut left_cursor = left_draft.chars().count();
    let mut last_ver = u64::MAX;
    let mut last_left_len = usize::MAX;
    let mut last_size = (0usize, 0usize);

    loop {
        let cur_size = terminal_size();
        let cur_ver = hub_version();
        let snapshot_left = left_lines.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if cur_ver != last_ver || snapshot_left.len() != last_left_len || cur_size != last_size {
            last_ver = cur_ver;
            last_left_len = snapshot_left.len();
            last_size = cur_size;
            render_live_split_frame_with_draft(
                p,
                &snapshot_left,
                left_scroll,
                &left_draft,
                left_cursor,
                cfg,
                cwd,
            );
        }

        if done.load(Ordering::Acquire) {
            break;
        }

        match poll_raw_byte_timeout(50) {
            PollByte::Byte(0x07) => {
                // Ctrl+G toggles keyboard focus between Left Composer and Right Subagent Input
                let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                h.right_input_focused = !h.right_input_focused;
                h.version += 1;
            }
            PollByte::Byte(0x1c) => {
                let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                if !h.tabs.is_empty() {
                    h.pane_open = !h.pane_open;
                    if !h.pane_open {
                        h.right_input_focused = false;
                    }
                    h.version += 1;
                }
            }
            PollByte::Byte(0x1d) => {
                hub().lock().unwrap_or_else(|e| e.into_inner()).next_tab();
            }
            PollByte::Byte(0x1b) => {
                if let Some(seq) = read_escape_sequence(|| read_raw_byte_timeout(20)) {
                    if let Some((btn, col, row, is_release)) = parse_sgr_mouse_fields(&seq) {
                        let (rows, cols) = terminal_size();
                        let right_vis = rows.saturating_sub(6).max(1);
                        let action = hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .handle_mouse_sgr(btn, col, row, is_release, cols, right_vis);
                        match action {
                            MouseSplitAction::Redraw => {
                                last_ver = u64::MAX;
                            }
                            MouseSplitAction::ScrollLeftUp => {
                                let sb = Scrollback::new(snapshot_left.clone());
                                let vis = rows.saturating_sub(6).max(2);
                                let max_off = sb.max_scroll_offset(vis, cols);
                                left_scroll = (left_scroll + 3).min(max_off);
                                last_ver = u64::MAX;
                            }
                            MouseSplitAction::ScrollLeftDown => {
                                left_scroll = left_scroll.saturating_sub(3);
                                last_ver = u64::MAX;
                            }
                            MouseSplitAction::None => {}
                        }
                    } else if seq == b"[1;3D" || seq == b"[1;5D" {
                        hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .adjust_split_pct(-4);
                    } else if seq == b"[1;3C" || seq == b"[1;5C" {
                        hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .adjust_split_pct(4);
                    } else if seq == b"[C" {
                        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                        if h.right_input_focused {
                            let len = h.right_input_buf.chars().count();
                            if h.right_input_cursor < len {
                                h.right_input_cursor += 1;
                                h.version += 1;
                            }
                        } else if left_cursor < left_draft.chars().count() {
                            left_cursor += 1;
                            last_ver = u64::MAX;
                        }
                    } else if seq == b"[D" {
                        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                        if h.right_input_focused {
                            if h.right_input_cursor > 0 {
                                h.right_input_cursor -= 1;
                                h.version += 1;
                            }
                        } else if left_cursor > 0 {
                            left_cursor -= 1;
                            last_ver = u64::MAX;
                        }
                    }
                }
            }
            PollByte::Byte(b'\r') | PollByte::Byte(b'\n') => {
                let is_right = hub()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .right_input_focused;
                if is_right {
                    let submitted = hub()
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .submit_right_input();
                    if let Some((_tid, tname, msg, _was_running)) = submitted {
                        let mut guard = left_lines.lock().unwrap_or_else(|e| e.into_inner());
                        guard.push(p.cyan_cmd(&format!("↳ Sent to [{tname}]: {msg}")));
                        last_ver = u64::MAX;
                    }
                } else {
                    let trimmed = left_draft.trim().to_string();
                    if !trimmed.is_empty() {
                        left_draft.clear();
                        left_cursor = 0;
                        hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .queued_left_prompts
                            .push_back(trimmed.clone());
                        left_lines
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .push(p.slate(&format!("↳ Queued left prompt: {trimmed}")));
                        last_ver = u64::MAX;
                    }
                }
            }
            PollByte::Byte(b) => {
                let is_right = hub()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .right_input_focused;
                if is_right {
                    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    let mut c = h.right_input_cursor;
                    let mut tmp = std::mem::take(&mut h.right_input_buf);
                    let changed = edit_text_buffer(&mut tmp, &mut c, b);
                    h.right_input_buf = tmp;
                    h.right_input_cursor = c;
                    if changed {
                        h.version += 1;
                    }
                } else if edit_text_buffer(&mut left_draft, &mut left_cursor, b) {
                    last_ver = u64::MAX;
                }
            }
            _ => {}
        }
    }

    if !left_draft.is_empty() {
        hub()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .left_draft_carry = left_draft.clone();
    }
    let snapshot_left = left_lines.lock().unwrap_or_else(|e| e.into_inner()).clone();
    render_live_split_frame_with_draft(
        p,
        &snapshot_left,
        left_scroll,
        &left_draft,
        left_cursor,
        cfg,
        cwd,
    );
}

#[allow(clippy::too_many_arguments)]
fn redraw_stock_dock_screen_with_overlay(
    p: &Palette,
    scrollback: &Scrollback,
    buf: &str,
    cursor_chars: usize,
    cwd: &Path,
    cfg: &Config,
    ctx: &StockDockContext<'_>,
    suggest_idx: usize,
    palette_open: bool,
    palette_query: &str,
    leader_pending: bool,
    refresh_region: bool,
    custom_overlay: Option<OverlaySpec<'_>>,
) {
    let (rows, cols) = terminal_size();
    let split = crate::subagent::current_split_layout(cols);
    let left_w = split.map(|s| s.left_cols).unwrap_or(cols);
    let partial = split.is_some();

    let geo = compute_stock_box_geometry(left_w);
    let box_w = geo.box_w.min(left_w);
    let left_col = geo.left_col;

    let mut out = String::with_capacity(8192);
    out.push_str("\x1b[?2026h");
    if !partial {
        let (_, _, sb, _) = compute_dock_geometry(
            rows,
            compute_composer_lines(buf, cursor_chars, box_w.saturating_sub(3).max(12))
                .lines
                .len(),
        );
        out.push_str(&format!("\x1b[1;{sb}r"));
    } else {
        out.push_str("\x1b[r");
    }

    let (scroll_bottom, composer_top, left_cur_row, left_cur_col) = draw_left_composer_and_footer(
        &mut out,
        p,
        buf,
        cursor_chars,
        cwd,
        cfg,
        ctx.rpm_used,
        ctx.rpm_limit,
        leader_pending,
        rows,
        left_w,
        partial,
    );

    if refresh_region && !ctx.has_conversation && scrollback.is_empty() && !scrollback.is_scrolled()
    {
        let hero = render_centered_hero(p, scroll_bottom, left_w, &ctx.hero_info);
        for (idx, line) in hero.iter().enumerate() {
            let r = idx + 1;
            if partial {
                let vis = visible_char_len(line).min(left_w);
                let pad = left_w.saturating_sub(vis);
                out.push_str(&format!("\x1b[{r};1H{line}\x1b[0m{}", " ".repeat(pad)));
            } else {
                out.push_str(&format!("\x1b[{r};1H\x1b[2K{line}"));
            }
        }
    } else if refresh_region {
        scrollback.render_stock_region_into(
            &mut out,
            p,
            scroll_bottom,
            left_w,
            partial,
            cfg.agent_mode.accent_ansi(),
        );
    }

    if let Some((ov_title, ov_items, ov_sel)) = custom_overlay {
        if !ov_items.is_empty() {
            render_upward_overlay(
                p,
                &mut out,
                composer_top,
                left_col,
                box_w,
                ov_title,
                ov_items,
                ov_sel,
            );
        }
    } else if palette_open {
        let items = matching_palette_commands(palette_query);
        let title = if palette_query.is_empty() {
            "COMMAND PALETTE".to_string()
        } else {
            format!("COMMAND PALETTE: {palette_query}")
        };
        render_upward_overlay(
            p,
            &mut out,
            composer_top,
            left_col,
            box_w,
            &title,
            &items,
            suggest_idx,
        );
    } else {
        let matches = matching_slash_commands(buf);
        if !matches.is_empty() {
            render_upward_overlay(
                p,
                &mut out,
                composer_top,
                left_col,
                box_w,
                "SLASH COMMANDS",
                &matches,
                suggest_idx,
            );
        }
    }

    let right_cur = split.and_then(|layout| render_right_subagent_pane(p, &mut out, layout, rows));
    let (cur_r, cur_c) = right_cur.unwrap_or((left_cur_row, left_cur_col));
    out.push_str(&format!("\x1b[{cur_r};{cur_c}H\x1b[?2026l"));

    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}

#[allow(clippy::too_many_arguments)]
fn read_prompt_tty_docked(
    p: &Palette,
    scrollback: &mut Scrollback,
    history: &[String],
    numbered_history: &[HistoryEntry],
    cwd: &Path,
    cfg: &Config,
    ctx: &StockDockContext<'_>,
) -> PromptOutcome {
    if let Some(queued) = hub()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .queued_left_prompts
        .pop_front()
    {
        if !queued.trim().is_empty() {
            scrollback.push_line(format!(
                "{}{}",
                crate::ui::USER_BUBBLE_MARKER,
                queued.trim()
            ));
            scrollback.push_line(String::new());
        }
        return PromptOutcome::Line(queued);
    }

    let _guard = enter_raw();

    let mut buf = {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut h.left_draft_carry)
    };
    let mut cursor = buf.chars().count();
    let mut hist_idx: Option<usize> = None;
    let mut saved_draft = String::new();
    let mut suggest_idx = 0usize;
    let mut palette_open = false;
    let mut palette_query = String::new();
    let mut leader_pending = false;
    let mut had_overlay = false;
    let mut last_size = terminal_size();
    let mut last_hub_ver = hub_version();

    macro_rules! redraw_dock {
        ($refresh:expr) => {
            redraw_stock_dock_screen(
                p,
                scrollback,
                &buf,
                cursor,
                cwd,
                cfg,
                ctx,
                suggest_idx,
                palette_open,
                &palette_query,
                leader_pending,
                $refresh,
            );
        };
    }

    let clear_hero = !ctx.has_conversation && scrollback.is_empty();
    let transition_to_stream = |sb: &Scrollback, buf_len_rows: usize| {
        let (rows, cols) = terminal_size();
        if crate::subagent::current_split_layout(cols).is_some() {
            return;
        }
        let (_, _, scroll_bottom, _) = compute_dock_geometry(rows, buf_len_rows);
        let mut out = io::stdout().lock();
        // Reset DECSTBM scroll region so streaming output flows naturally top-to-bottom
        // right after the user's message without colliding with the bottom composer.
        let _ = write!(out, "\x1b[r");
        if clear_hero {
            let _ = write!(out, "\x1b[2J\x1b[1;1H");
        } else {
            let used = sb.visual_row_count(scroll_bottom, cols);
            if used < scroll_bottom {
                let target_row = used + 1;
                let _ = write!(out, "\x1b[{target_row};1H\x1b[J");
            } else {
                let _ = write!(out, "\x1b[{scroll_bottom};1H\x1b[J\r\n");
            }
        }
        let _ = out.flush();
    };

    redraw_dock!(true);

    loop {
        if EXIT_ON_SIGINT.load(Ordering::SeqCst) {
            return PromptOutcome::Exit;
        }
        let b = match poll_raw_byte_timeout(120) {
            PollByte::Byte(byte) => {
                let cur_size = terminal_size();
                if cur_size != last_size {
                    last_size = cur_size;
                    redraw_dock!(true);
                }
                byte
            }
            PollByte::Timeout => {
                let cur_size = terminal_size();
                let cur_ver = hub_version();
                if cur_size != last_size {
                    last_size = cur_size;
                    last_hub_ver = cur_ver;
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(b"\x1b[2J\x1b[H");
                    let _ = out.flush();
                    redraw_dock!(true);
                } else if cur_ver != last_hub_ver {
                    last_hub_ver = cur_ver;
                    redraw_dock!(true);
                }
                continue;
            }
            PollByte::Eof => return PromptOutcome::Exit,
        };

        if leader_pending {
            leader_pending = false;
            if b == 0x1b {
                let _ = read_escape_sequence(|| read_raw_byte_timeout(25));
                redraw_dock!(false);
                continue;
            }
            match b.to_ascii_lowercase() {
                b'a' => {
                    redraw_dock!(false);
                    return PromptOutcome::ToggleMode;
                }
                b'e' => {
                    transition_to_stream(scrollback, 1);
                    return PromptOutcome::OpenEditor(buf);
                }
                _ => {
                    if let Some(cmd) = decode_leader_key(b) {
                        transition_to_stream(scrollback, 1);
                        return PromptOutcome::LeaderCmd(cmd.to_string());
                    }
                    redraw_dock!(false);
                    continue;
                }
            }
        }

        if palette_open {
            match b {
                0x1b => {
                    if let Some(seq) = read_escape_sequence(|| read_raw_byte_timeout(25)) {
                        match seq.as_slice() {
                            b"[A" | b"[Z" => {
                                let m = matching_palette_commands(&palette_query);
                                if !m.is_empty() {
                                    suggest_idx = (suggest_idx + m.len() - 1) % m.len();
                                }
                                redraw_dock!(false);
                            }
                            b"[B" => {
                                let m = matching_palette_commands(&palette_query);
                                if !m.is_empty() {
                                    suggest_idx = (suggest_idx + 1) % m.len();
                                }
                                redraw_dock!(false);
                            }
                            _ => {
                                palette_open = false;
                                palette_query.clear();
                                redraw_dock!(true);
                            }
                        }
                    } else {
                        palette_open = false;
                        palette_query.clear();
                        redraw_dock!(true);
                    }
                    continue;
                }
                0x10 => {
                    palette_open = false;
                    palette_query.clear();
                    redraw_dock!(true);
                    continue;
                }
                0x03 | 0x04 => {
                    palette_open = false;
                    palette_query.clear();
                    redraw_dock!(true);
                    continue;
                }
                b'\t' => {
                    let m = matching_palette_commands(&palette_query);
                    if !m.is_empty() {
                        buf = m[suggest_idx % m.len()].0.to_string();
                        cursor = buf.chars().count();
                    }
                    palette_open = false;
                    palette_query.clear();
                    redraw_dock!(true);
                    continue;
                }
                b'\r' | b'\n' => {
                    let m = matching_palette_commands(&palette_query);
                    palette_open = false;
                    palette_query.clear();
                    if !m.is_empty() {
                        let chosen = m[suggest_idx % m.len()].0.to_string();
                        transition_to_stream(scrollback, 1);
                        return PromptOutcome::Line(chosen);
                    }
                    redraw_dock!(true);
                    continue;
                }
                0x7f | 0x08 => {
                    palette_query.pop();
                    suggest_idx = 0;
                    redraw_dock!(true);
                    continue;
                }
                _ if b >= 0x20 => {
                    if let Some(ch) = decode_utf8_char(b, read_raw_byte) {
                        palette_query.push(ch);
                        suggest_idx = 0;
                        redraw_dock!(true);
                    }
                    continue;
                }
                _ => continue,
            }
        }

        let overlay_now = !matching_slash_commands(&buf).is_empty();
        if had_overlay && !overlay_now {
            had_overlay = false;
        }

        match b {
            // Ctrl+C: clear draft if non-empty (OpenCode prompt.clear parity), else exit cleanly
            0x03 => {
                if !buf.is_empty() {
                    buf.clear();
                    cursor = 0;
                    suggest_idx = 0;
                    redraw_dock!(true);
                } else {
                    return PromptOutcome::Exit;
                }
            }
            0x04 if buf.is_empty() => return PromptOutcome::Exit,
            // Ctrl+X leader prefix
            0x18 => {
                leader_pending = true;
                redraw_dock!(false);
            }
            // Ctrl+P opens Command Palette
            0x10 => {
                palette_open = true;
                palette_query.clear();
                suggest_idx = 0;
                redraw_dock!(false);
            }
            // Ctrl+O recent sessions
            0x0f => {
                transition_to_stream(scrollback, 1);
                return PromptOutcome::LeaderCmd("/session list".to_string());
            }
            // Ctrl+S stash or pop draft
            0x13 => {
                let draft = buf.clone();
                transition_to_stream(scrollback, 1);
                return PromptOutcome::StashToggle(draft);
            }
            // Ctrl+J -> insert newline in composer
            0x0a => {
                let byte_idx = char_to_byte_idx(&buf, cursor);
                buf.insert(byte_idx, '\n');
                cursor += 1;
                redraw_dock!(true);
            }
            // Ctrl+L -> redraw viewport
            0x0c => {
                redraw_dock!(true);
            }
            // Ctrl+G -> switch focus between Left Composer and Right Subagent Input
            0x07 => {
                let changed = {
                    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    if !h.tabs.is_empty() && h.pane_open {
                        h.right_input_focused = !h.right_input_focused;
                        h.version += 1;
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    redraw_dock!(false);
                }
            }
            b'\r' => {
                let is_right_focused = {
                    let h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    h.right_input_focused && h.pane_open && !h.tabs.is_empty()
                };
                if is_right_focused {
                    let (tab_idx, submitted) = {
                        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                        (h.active_tab, h.submit_right_input())
                    };
                    if let Some((_tid, _tname, msg, _)) = submitted {
                        return PromptOutcome::SubagentFollowup {
                            tab_idx,
                            message: msg,
                        };
                    }
                    redraw_dock!(false);
                    continue;
                }
                let matches = matching_slash_commands(&buf);
                let out_line = if buf.starts_with('/')
                    && !buf.contains(char::is_whitespace)
                    && !matches.is_empty()
                    && !matches.iter().any(|(c, _)| c.eq_ignore_ascii_case(&buf))
                {
                    matches[suggest_idx % matches.len()].0.to_string()
                } else {
                    buf.clone()
                };
                let (_, cols) = terminal_size();
                let left_cols = crate::subagent::current_split_layout(cols)
                    .map(|l| l.left_cols)
                    .unwrap_or(cols);
                let box_w = compute_stock_box_geometry(left_cols).box_w;
                let max_input_w = box_w.saturating_sub(3).max(12);
                let comp = compute_composer_lines(&out_line, 0, max_input_w);
                transition_to_stream(scrollback, comp.lines.len());
                if !out_line.trim().is_empty() {
                    if left_cols == cols {
                        let bubble_lines = crate::ui::format_user_message_right(
                            p,
                            out_line.trim(),
                            left_cols,
                            cfg.agent_mode.accent_ansi(),
                        );
                        for bl in bubble_lines {
                            println!("{bl}");
                        }
                        println!();
                    }
                    scrollback.push_line(format!(
                        "{}{}",
                        crate::ui::USER_BUBBLE_MARKER,
                        out_line.trim()
                    ));
                    scrollback.push_line(String::new());
                }
                return PromptOutcome::Line(out_line);
            }
            b'\t' => {
                let matches = matching_slash_commands(&buf);
                if !matches.is_empty() {
                    let sel = suggest_idx % matches.len();
                    let chosen = matches[sel].0;
                    if buf.eq_ignore_ascii_case(chosen) && matches.len() > 1 {
                        suggest_idx = (sel + 1) % matches.len();
                        buf = matches[suggest_idx].0.to_string();
                    } else {
                        buf = chosen.to_string();
                    }
                    cursor = buf.chars().count();
                    redraw_dock!(true);
                } else if let Some(recalled) = lookup_bang_history(&buf, numbered_history) {
                    buf = recalled.to_string();
                    cursor = buf.chars().count();
                    redraw_dock!(false);
                } else if let Some(res) = complete_path_token(&buf, cursor, cwd, true) {
                    cursor = replace_token_in_buf(
                        &mut buf,
                        res.token_start_char,
                        res.token_end_char,
                        &res.matches[0].insert_token,
                    );
                    redraw_dock!(false);
                } else if let Some(full) = matching_history_suggestion(&buf, history) {
                    buf = full.to_string();
                    cursor = buf.chars().count();
                    redraw_dock!(false);
                }
            }
            0x7f | 0x08 => {
                let right_focused = hub()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .right_input_focused;
                if right_focused {
                    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    let mut c = h.right_input_cursor;
                    let mut tmp = std::mem::take(&mut h.right_input_buf);
                    let changed = edit_text_buffer(&mut tmp, &mut c, b);
                    h.right_input_buf = tmp;
                    h.right_input_cursor = c;
                    if changed {
                        h.version += 1;
                    }
                    drop(h);
                    if changed {
                        redraw_dock!(false);
                    }
                    continue;
                }
                if cursor > 0 {
                    let prev_slash_count = matching_slash_commands(&buf).len();
                    let b0 = char_to_byte_idx(&buf, cursor - 1);
                    let b1 = char_to_byte_idx(&buf, cursor);
                    buf.replace_range(b0..b1, "");
                    cursor -= 1;
                    suggest_idx = 0;
                    let next_slash_count = matching_slash_commands(&buf).len();
                    had_overlay = next_slash_count > 0;
                    redraw_dock!(next_slash_count < prev_slash_count);
                }
            }
            0x01 => {
                cursor = 0;
                redraw_dock!(false);
            }
            0x05 => {
                cursor = buf.chars().count();
                redraw_dock!(false);
            }
            0x15 => {
                let was_slash = !matching_slash_commands(&buf).is_empty();
                buf.clear();
                cursor = 0;
                suggest_idx = 0;
                redraw_dock!(was_slash);
            }
            // Ctrl+\ toggles right subagent split pane
            0x1c => {
                let changed = {
                    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    if !h.tabs.is_empty() {
                        h.pane_open = !h.pane_open;
                        h.version += 1;
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    redraw_dock!(true);
                }
            }
            // Ctrl+] cycles active subagent tab
            0x1d => {
                if hub().lock().unwrap_or_else(|e| e.into_inner()).next_tab() {
                    redraw_dock!(true);
                }
            }
            0x1b => {
                let Some(seq) = read_escape_sequence(|| read_raw_byte_timeout(25)) else {
                    continue;
                };
                if seq.starts_with(b"[<") {
                    if let Some((btn, col, row, is_release)) = parse_sgr_mouse_fields(&seq) {
                        let (rows, cols) = terminal_size();
                        let (_, _, scroll_bottom, _) = compute_dock_geometry(rows, 1);
                        let right_vis = rows.saturating_sub(6).max(1);
                        let action = hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .handle_mouse_sgr(btn, col, row, is_release, cols, right_vis);
                        match action {
                            MouseSplitAction::Redraw => {
                                redraw_dock!(true);
                            }
                            MouseSplitAction::ScrollLeftUp => {
                                if scrollback.scroll_up(3, scroll_bottom) {
                                    redraw_dock!(true);
                                }
                            }
                            MouseSplitAction::ScrollLeftDown if scrollback.scroll_down(3) => {
                                redraw_dock!(true);
                            }
                            _ => {}
                        }
                    }
                    continue;
                }
                if seq == b"[M" {
                    let m3 = consume_x10_mouse_tail(read_raw_byte);
                    let btn = m3[0].saturating_sub(32) as u32;
                    let (rows, _) = terminal_size();
                    let (_, _, scroll_bottom, _) = compute_dock_geometry(rows, 1);
                    match decode_wheel_direction(Some(btn)) {
                        Some(WheelDirection::Up) => {
                            if scrollback.scroll_up(3, scroll_bottom) {
                                redraw_dock!(true);
                            }
                        }
                        Some(WheelDirection::Down) if scrollback.scroll_down(3) => {
                            redraw_dock!(true);
                        }
                        _ => {}
                    }
                    continue;
                }
                if let Some(action) = decode_special_escape(&seq) {
                    match action {
                        EscapeAction::ShiftTab => {
                            let matches = matching_slash_commands(&buf);
                            if !matches.is_empty() {
                                suggest_idx = (suggest_idx + matches.len() - 1) % matches.len();
                                redraw_dock!(false);
                            } else {
                                return PromptOutcome::ToggleMode;
                            }
                        }
                        EscapeAction::F2 => {
                            return PromptOutcome::CycleRecentModel { reverse: false };
                        }
                        EscapeAction::ShiftF2 => {
                            return PromptOutcome::CycleRecentModel { reverse: true };
                        }
                        EscapeAction::ShiftEnter => {
                            let byte_idx = char_to_byte_idx(&buf, cursor);
                            buf.insert(byte_idx, '\n');
                            cursor += 1;
                            redraw_dock!(true);
                        }
                    }
                    continue;
                }
                match seq.as_slice() {
                    b"[5~" => {
                        let (rows, _) = terminal_size();
                        let (_, _, scroll_bottom, _) = compute_dock_geometry(rows, 1);
                        if scrollback
                            .scroll_up(scroll_bottom.saturating_sub(2).max(2), scroll_bottom)
                        {
                            redraw_dock!(true);
                        }
                    }
                    b"[6~" => {
                        let (rows, _) = terminal_size();
                        let (_, _, scroll_bottom, _) = compute_dock_geometry(rows, 1);
                        if scrollback.scroll_down(scroll_bottom.saturating_sub(2).max(2)) {
                            redraw_dock!(true);
                        }
                    }
                    b"[A" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + matches.len() - 1) % matches.len();
                            redraw_dock!(false);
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
                            redraw_dock!(true);
                        }
                    }
                    b"[B" => {
                        let matches = matching_slash_commands(&buf);
                        if !matches.is_empty() {
                            suggest_idx = (suggest_idx + 1) % matches.len();
                            redraw_dock!(false);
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
                            redraw_dock!(true);
                        }
                    }
                    b"[C" => {
                        let right_focused = hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .right_input_focused;
                        if right_focused {
                            let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                            let len = h.right_input_buf.chars().count();
                            if h.right_input_cursor < len {
                                h.right_input_cursor += 1;
                                h.version += 1;
                            }
                            drop(h);
                            redraw_dock!(false);
                        } else if cursor < buf.chars().count() {
                            cursor += 1;
                            redraw_dock!(false);
                        } else if let Some(full) = matching_history_suggestion(&buf, history) {
                            buf = full.to_string();
                            cursor = buf.chars().count();
                            redraw_dock!(false);
                        }
                    }
                    b"[D" => {
                        let right_focused = hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .right_input_focused;
                        if right_focused {
                            let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                            if h.right_input_cursor > 0 {
                                h.right_input_cursor -= 1;
                                h.version += 1;
                            }
                            drop(h);
                            redraw_dock!(false);
                        } else if cursor > 0 {
                            cursor -= 1;
                            redraw_dock!(false);
                        }
                    }
                    b"[H" | b"OH" => {
                        cursor = 0;
                        redraw_dock!(false);
                    }
                    b"[F" | b"OF" => {
                        cursor = buf.chars().count();
                        redraw_dock!(false);
                    }
                    b"[1;3D" | b"[1;5D" => {
                        if hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .adjust_split_pct(-4)
                        {
                            redraw_dock!(true);
                        }
                    }
                    b"[1;3C" | b"[1;5C" => {
                        if hub()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .adjust_split_pct(4)
                        {
                            redraw_dock!(true);
                        }
                    }
                    b"[3~" if cursor < buf.chars().count() => {
                        let b0 = char_to_byte_idx(&buf, cursor);
                        let b1 = char_to_byte_idx(&buf, cursor + 1);
                        buf.replace_range(b0..b1, "");
                        suggest_idx = 0;
                        redraw_dock!(true);
                    }
                    _ => {}
                }
            }
            _ if b >= 0x20 => {
                let right_focused = hub()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .right_input_focused;
                if right_focused {
                    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                    let mut c = h.right_input_cursor;
                    let mut tmp = std::mem::take(&mut h.right_input_buf);
                    let changed = edit_text_buffer(&mut tmp, &mut c, b);
                    h.right_input_buf = tmp;
                    h.right_input_cursor = c;
                    if changed {
                        h.version += 1;
                    }
                    drop(h);
                    if changed {
                        redraw_dock!(false);
                    }
                    continue;
                }
                if let Some(ch) = decode_utf8_char(b, read_raw_byte) {
                    let prev_slash_count = matching_slash_commands(&buf).len();
                    let byte_idx = char_to_byte_idx(&buf, cursor);
                    buf.insert(byte_idx, ch);
                    cursor += 1;
                    suggest_idx = 0;
                    let next_slash_count = matching_slash_commands(&buf).len();
                    had_overlay = next_slash_count > 0;
                    redraw_dock!(next_slash_count < prev_slash_count);
                }
            }
            _ => {}
        }
    }
}

/// Interactive upward picker rendered inside the Stock: Terminos UI without dropping
/// out to a raw top-level line prompt. Supports ↑/↓ navigation, live text filtering
/// inside the composer bar, Enter to select, and Esc/Ctrl+C to cancel.
#[allow(clippy::too_many_arguments)]
pub fn pick_stock_overlay(
    p: &Palette,
    cfg: &Config,
    cwd: &Path,
    scrollback: &Scrollback,
    ctx: &StockDockContext<'_>,
    title: &str,
    items: &[(String, String)],
    initial_selected: usize,
) -> Option<usize> {
    if items.is_empty() || !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return None;
    }
    let _guard = enter_raw();
    let mut filter = String::new();
    let mut sel_idx = initial_selected.min(items.len().saturating_sub(1));

    let filtered_indices = |q: &str| -> Vec<usize> {
        let ql = q.trim().to_ascii_lowercase();
        if ql.is_empty() {
            return (0..items.len()).collect();
        }
        items
            .iter()
            .enumerate()
            .filter(|(_, (l, d))| {
                l.to_ascii_lowercase().contains(&ql) || d.to_ascii_lowercase().contains(&ql)
            })
            .map(|(i, _)| i)
            .collect()
    };

    loop {
        let matched = filtered_indices(&filter);
        if matched.is_empty() {
            sel_idx = 0;
        } else if sel_idx >= matched.len() {
            sel_idx = matched.len() - 1;
        }
        let overlay_pairs: Vec<(&str, &str)> = if matched.is_empty() {
            vec![("(no match)", "Backspace to clear filter or Esc to cancel")]
        } else {
            matched
                .iter()
                .map(|&i| (items[i].0.as_str(), items[i].1.as_str()))
                .collect()
        };
        let display_buf = if filter.is_empty() {
            format!("Filter {title}...")
        } else {
            filter.clone()
        };
        let cursor_pos = if filter.is_empty() {
            0
        } else {
            display_buf.chars().count()
        };
        redraw_stock_dock_screen_with_overlay(
            p,
            scrollback,
            &display_buf,
            cursor_pos,
            cwd,
            cfg,
            ctx,
            0,
            false,
            "",
            false,
            true,
            Some((title, &overlay_pairs, sel_idx)),
        );

        let b = match poll_raw_byte_timeout(120) {
            PollByte::Byte(byte) => byte,
            PollByte::Timeout => continue,
            PollByte::Eof => return None,
        };
        match b {
            0x03 => return None,
            0x08 | 0x7f => {
                filter.pop();
                sel_idx = 0;
            }
            b'\r' | b'\n' => {
                if let Some(&orig) = matched.get(sel_idx) {
                    return Some(orig);
                }
                return None;
            }
            0x1b => {
                let seq = read_escape_sequence(|| read_raw_byte_timeout(25))?;
                if seq.is_empty() {
                    return None;
                }
                if seq == b"[A" || seq == b"OA" {
                    if !matched.is_empty() {
                        sel_idx = if sel_idx == 0 {
                            matched.len() - 1
                        } else {
                            sel_idx - 1
                        };
                    }
                } else if (seq == b"[B" || seq == b"OB" || seq == b"[Z") && !matched.is_empty() {
                    sel_idx = (sel_idx + 1) % matched.len();
                } else if seq.starts_with(b"[<") {
                    let btn = seq[2..]
                        .split(|&c| c == b';')
                        .next()
                        .and_then(|s| std::str::from_utf8(s).ok())
                        .and_then(|s| s.parse::<u32>().ok());
                    match decode_wheel_direction(btn) {
                        Some(WheelDirection::Up) if !matched.is_empty() => {
                            sel_idx = if sel_idx == 0 {
                                matched.len() - 1
                            } else {
                                sel_idx - 1
                            };
                        }
                        Some(WheelDirection::Down) if !matched.is_empty() => {
                            sel_idx = (sel_idx + 1) % matched.len();
                        }
                        _ => {}
                    }
                }
            }
            _ if b >= 0x20 => {
                if let Some(ch) = decode_utf8_char(b, read_raw_byte) {
                    filter.push(ch);
                    sel_idx = 0;
                }
            }
            _ => {}
        }
    }
}

/// Prompt for a single-line or masked secret value inside the Stock: Terminos bottom
/// composer bar without dropping out of the UI.
pub fn prompt_stock_inline_input(
    p: &Palette,
    cfg: &Config,
    cwd: &Path,
    scrollback: &Scrollback,
    ctx: &StockDockContext<'_>,
    prompt_label: &str,
    masked: bool,
) -> Option<String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return None;
    }
    let _guard = enter_raw();
    let mut val = String::new();
    let mut cursor = 0usize;

    loop {
        let shown = if val.is_empty() {
            prompt_label.to_string()
        } else if masked {
            "•".repeat(val.chars().count())
        } else {
            val.clone()
        };
        let cpos = if val.is_empty() {
            0
        } else {
            shown.chars().count()
        };
        redraw_stock_dock_screen_with_overlay(
            p, scrollback, &shown, cpos, cwd, cfg, ctx, 0, false, "", false, true, None,
        );

        let b = match poll_raw_byte_timeout(120) {
            PollByte::Byte(byte) => byte,
            PollByte::Timeout => continue,
            PollByte::Eof => return None,
        };
        match b {
            0x03 => return None,
            0x08 | 0x7f => {
                if cursor > 0 {
                    cursor -= 1;
                    let idx = char_to_byte_idx(&val, cursor);
                    val.remove(idx);
                }
            }
            b'\r' | b'\n' => return Some(val.trim().to_string()),
            0x1b => {
                let seq = read_escape_sequence(|| read_raw_byte_timeout(25))?;
                if seq.is_empty() {
                    return None;
                }
            }
            _ if b >= 0x20 => {
                if let Some(ch) = decode_utf8_char(b, read_raw_byte) {
                    let idx = char_to_byte_idx(&val, cursor);
                    val.insert(idx, ch);
                    cursor += 1;
                }
            }
            _ => {}
        }
    }
}

/// Interactive low-RAM unified diff pager for `/diff` and `Ctrl+X d`.
pub fn run_diff_pager(p: &Palette, diff_text: &str) {
    let lines: Vec<String> = diff_text.lines().map(|l| l.to_string()).collect();
    if lines.is_empty() {
        println!("{}", p.slate("No diff to display."));
        return;
    }
    if !io::stdin().is_terminal() {
        for l in &lines {
            println!("{l}");
        }
        return;
    }
    let Some(_guard) = raw_console::enter_raw_mode(false) else {
        for l in lines.iter().take(120) {
            println!("{l}");
        }
        return;
    };

    let mut offset = 0usize;
    loop {
        let (rows, cols) = terminal_size();
        let body_h = rows.saturating_sub(2).max(4);
        let max_off = lines.len().saturating_sub(body_h);
        offset = offset.min(max_off);

        let mut out = String::with_capacity(4096);
        out.push_str("\x1b[H\x1b[J");
        let hdr = format!(
            "terminOS Diff Viewer  ({}-{}/{} lines)",
            offset + 1,
            (offset + body_h).min(lines.len()),
            lines.len()
        );
        out.push_str(&p.steel_bold(&hdr));
        out.push_str("\r\n");

        for line in lines.iter().skip(offset).take(body_h) {
            let clipped: String = line.chars().take(cols.saturating_sub(1)).collect();
            let styled = if clipped.starts_with('+') && !clipped.starts_with("+++") {
                p.emerald(&clipped)
            } else if clipped.starts_with('-') && !clipped.starts_with("---") {
                p.crimson(&clipped)
            } else if clipped.starts_with("@@") || clipped.starts_with("diff ") {
                p.cyan_cmd(&clipped)
            } else {
                p.silver(&clipped)
            };
            out.push_str(&styled);
            out.push_str("\r\n");
        }
        out.push_str(&p.slate("j/k scroll  ]/[ next/prev hunk  g/G top/bottom  q/Esc close"));
        let mut stdout = io::stdout().lock();
        let _ = stdout.write_all(out.as_bytes());
        let _ = stdout.flush();

        let Some(b) = read_raw_byte() else {
            break;
        };
        match b {
            b'q' | b'Q' | 0x03 => break,
            b'j' => offset = (offset + 1).min(max_off),
            b'k' => offset = offset.saturating_sub(1),
            b'g' => offset = 0,
            b'G' => offset = max_off,
            b']' => {
                if let Some(pos) = lines
                    .iter()
                    .enumerate()
                    .skip(offset + 1)
                    .find(|(_, l)| l.starts_with("@@") || l.starts_with("diff "))
                    .map(|(i, _)| i)
                {
                    offset = pos.min(max_off);
                }
            }
            b'[' => {
                if let Some(pos) = lines
                    .iter()
                    .enumerate()
                    .take(offset)
                    .rev()
                    .find(|(_, l)| l.starts_with("@@") || l.starts_with("diff "))
                    .map(|(i, _)| i)
                {
                    offset = pos;
                }
            }
            0x1b => {
                if let Some(seq) = read_escape_sequence(|| read_raw_byte_timeout(25)) {
                    match seq.as_slice() {
                        b"[B" => offset = (offset + 1).min(max_off),
                        b"[A" => offset = offset.saturating_sub(1),
                        b"[6~" => offset = (offset + body_h / 2).min(max_off),
                        b"[5~" => offset = offset.saturating_sub(body_h / 2),
                        _ => break,
                    }
                } else {
                    break;
                }
            }
            _ => {}
        }
    }
    println!();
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
        assert!(sb.scroll_up(6, 20));
        assert_eq!(sb.scroll_offset, 6);
        assert!(sb.scroll_up(100, 20));
        assert_eq!(sb.scroll_offset, 31);
        assert!(!sb.scroll_up(3, 20), "scrolling past top must be a no-op");
        assert!(sb.scroll_down(5));
        assert_eq!(sb.scroll_offset, 26);
        sb.push_line("new output");
        assert_eq!(sb.scroll_offset, 0);
        assert!(!sb.scroll_down(3), "scrolling past bottom must be a no-op");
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

        let clearm = matching_slash_commands("/clearm");
        assert_eq!(clearm.len(), 1);
        assert_eq!(clearm[0].0, "/clear-memory");

        let sysd = matching_slash_commands("/sysd");
        assert_eq!(sysd.len(), 1);
        assert_eq!(sysd[0].0, "/system-design");

        let clm = matching_slash_commands("/clm");
        assert_eq!(clm.len(), 1);
        assert_eq!(clm[0].0, "/clear-memory");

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

    #[test]
    fn stock_dock_upward_overlay_and_composer_layout_stay_bounded() {
        let comp = compute_composer_lines("line1\nline2 wraps cleanly", 6, 14);
        assert!(comp.lines.len() >= 2);
        assert_eq!(comp.cursor_row, 1);
        assert_eq!(comp.cursor_col, 0);

        let (pad_top, input_h, scroll_bottom, composer_top) = compute_dock_geometry(35, 2);
        assert_eq!(pad_top, 1);
        assert_eq!(input_h, 2);
        assert_eq!(scroll_bottom + 2, composer_top);
        assert_eq!(composer_top, 29);

        let (box_top, shown) = compute_upward_overlay_rows(composer_top, 12);
        assert!(box_top >= 1);
        assert_eq!(shown, 8);
        assert_eq!(box_top + shown + 2, composer_top);
    }

    #[test]
    fn leader_and_special_escape_decoders_handle_opencode_keybinds() {
        assert_eq!(decode_leader_key(b'm'), Some("/model"));
        assert_eq!(decode_leader_key(b'u'), Some("/undo"));
        assert_eq!(decode_leader_key(b'r'), Some("/redo"));
        assert_eq!(decode_leader_key(b'd'), Some("/diff"));
        assert_eq!(decode_leader_key(b's'), Some("/stats"));
        assert_eq!(decode_special_escape(b"[Z"), Some(EscapeAction::ShiftTab));
        assert_eq!(decode_special_escape(b"OQ"), Some(EscapeAction::F2));
        assert_eq!(decode_special_escape(b"[1;2Q"), Some(EscapeAction::ShiftF2));
        assert_eq!(
            decode_special_escape(b"[13;2u"),
            Some(EscapeAction::ShiftEnter)
        );
    }

    #[test]
    fn split_pane_renders_tabs_and_parses_mouse_drag() {
        assert_eq!(
            parse_sgr_mouse_fields(b"[<0;61;1M"),
            Some((0, 61, 1, false))
        );
        assert_eq!(
            parse_sgr_mouse_fields(b"[<32;48;5M"),
            Some((32, 48, 5, false))
        );
        assert_eq!(parse_sgr_mouse_fields(b"[<0;48;5m"), Some((0, 48, 5, true)));

        {
            let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
            h.spawn_tab(
                Some("deep-coder-0"),
                "deep-coder",
                "Gemini 3.5 Flash lite",
                None,
                10,
                "Analyze database",
            );
            h.spawn_tab(
                Some("explorer-1"),
                "explorer",
                "Gemini 3.5 Flash lite",
                Some("deep-coder-0"),
                10,
                "List tables",
            );
        }

        let layout = crate::subagent::current_split_layout(120).expect("split layout");
        let p = Palette { enabled: true };
        let mut out = String::new();
        let _ = render_right_subagent_pane(&p, &mut out, layout, 28);
        assert!(out.contains("deep-coder-0"));
        assert!(out.contains("explorer-1"));
        assert!(out.contains("Message "));
        assert!(out.contains("\x1b[48;5;232m"));

        let (hitboxes, right_rows) = {
            let h = hub().lock().unwrap_or_else(|e| e.into_inner());
            (h.tab_hitboxes.clone(), h.right_input_rows)
        };
        assert!(hitboxes.len() >= 2);
        // Padded right input box spans rows 24..=27 inside a 28-row split view
        assert_eq!(right_rows, Some((24, 27)));
    }
}
