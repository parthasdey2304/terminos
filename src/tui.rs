use crate::ui::Palette;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_SCROLLBACK_LINES: usize = 1500;
pub static EXIT_ON_SIGINT: AtomicBool = AtomicBool::new(false);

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
        let avail_rows = rows.saturating_sub(1).max(1);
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
}

pub enum PromptOutcome {
    Line(String),
    Exit,
}

#[cfg(unix)]
pub fn read_prompt_tty(
    p: &Palette,
    scrollback: &mut Scrollback,
    history: &[String],
    prompt_prefix: &str,
) -> PromptOutcome {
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

    struct RawGuard {
        orig: TermiosRaw,
        active: bool,
    }
    impl Drop for RawGuard {
        fn drop(&mut self) {
            if self.active {
                unsafe {
                    tcsetattr(STDIN_FILENO, TCSANOW, &self.orig);
                }
            }
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?1006l\x1b[?1000l");
            let _ = out.flush();
        }
    }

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
    let raw_ok = unsafe { tcgetattr(STDIN_FILENO, &mut orig) } == 0;
    let _guard = if raw_ok {
        let mut raw = orig;
        unsafe { cfmakeraw(&mut raw) };
        raw.c_oflag = orig.c_oflag;
        let active = unsafe { tcsetattr(STDIN_FILENO, TCSANOW, &raw) } == 0;
        if active {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?1000h\x1b[?1006h");
            let _ = out.flush();
        }
        Some(RawGuard { orig, active })
    } else {
        None
    };

    let mut buf = String::new();
    let mut cursor = 0usize; // char index
    let mut hist_idx: Option<usize> = None;
    let mut saved_draft = String::new();

    redraw_prompt_line(prompt_prefix, &buf, cursor);

    let mut byte = [0u8; 1];
    loop {
        if EXIT_ON_SIGINT.load(Ordering::SeqCst) {
            return PromptOutcome::Exit;
        }
        let n = unsafe { read(STDIN_FILENO, byte.as_mut_ptr() as *mut c_void, 1) };
        if n <= 0 {
            return PromptOutcome::Exit;
        }
        let b = byte[0];
        match b {
            // Ctrl+C -> restore old terminal screen and exit cleanly
            0x03 => return PromptOutcome::Exit,
            // Ctrl+D on empty buffer -> exit cleanly
            0x04 if buf.is_empty() => return PromptOutcome::Exit,
            // Enter
            b'\r' | b'\n' => {
                if scrollback.is_scrolled() {
                    scrollback.scroll_offset = 0;
                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                }
                let mut out = io::stdout().lock();
                let _ = out.write_all(b"\r\n");
                let _ = out.flush();
                return PromptOutcome::Line(buf);
            }
            // Ctrl+L -> redraw viewport
            0x0c => {
                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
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
                    if scrollback.is_scrolled() {
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    } else {
                        redraw_prompt_line(prompt_prefix, &buf, cursor);
                    }
                }
            }
            // Ctrl+A / Home
            0x01 => {
                cursor = 0;
                redraw_prompt_line(prompt_prefix, &buf, cursor);
            }
            // Ctrl+E / End
            0x05 => {
                cursor = buf.chars().count();
                redraw_prompt_line(prompt_prefix, &buf, cursor);
            }
            // Ctrl+U -> clear line
            0x15 => {
                buf.clear();
                cursor = 0;
                redraw_prompt_line(prompt_prefix, &buf, cursor);
            }
            // Escape sequence (arrows, PgUp/PgDn, SGR mouse wheel)
            0x1b => {
                let mut seq = Vec::new();
                let mut sb = [0u8; 1];
                let sn = unsafe { read(STDIN_FILENO, sb.as_mut_ptr() as *mut c_void, 1) };
                if sn <= 0 {
                    continue;
                }
                seq.push(sb[0]);
                if sb[0] == b'[' || sb[0] == b'O' {
                    while seq.len() < 32 {
                        let sn2 = unsafe { read(STDIN_FILENO, sb.as_mut_ptr() as *mut c_void, 1) };
                        if sn2 <= 0 {
                            break;
                        }
                        seq.push(sb[0]);
                        if (0x40..=0x7e).contains(&sb[0]) {
                            break;
                        }
                    }
                }

                // SGR mouse events: \x1b[<64;x;yM (wheel up) or \x1b[<65;x;yM (wheel down)
                if seq.starts_with(b"[<") {
                    if let Ok(s) = std::str::from_utf8(&seq[2..]) {
                        let btn = s.split(';').next().and_then(|v| v.parse::<u32>().ok());
                        let (rows, _) = terminal_size();
                        match btn {
                            Some(64) => {
                                scrollback.scroll_up(3, rows.saturating_sub(1));
                                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            }
                            Some(65) => {
                                scrollback.scroll_down(3);
                                scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                            }
                            _ => {}
                        }
                    }
                    continue;
                }

                // X10 mouse fallback: \x1b[M <btn> <x> <y>
                if seq == b"[M" {
                    let mut m3 = [0u8; 3];
                    for item in &mut m3 {
                        let _ = unsafe { read(STDIN_FILENO, (item as *mut u8) as *mut c_void, 1) };
                    }
                    let btn = m3[0].saturating_sub(32);
                    let (rows, _) = terminal_size();
                    if btn == 64 {
                        scrollback.scroll_up(3, rows.saturating_sub(1));
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    } else if btn == 65 {
                        scrollback.scroll_down(3);
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    }
                    continue;
                }

                match seq.as_slice() {
                    b"[5~" => {
                        let (rows, _) = terminal_size();
                        scrollback.scroll_up(rows.saturating_sub(3).max(3), rows.saturating_sub(1));
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    }
                    b"[6~" => {
                        let (rows, _) = terminal_size();
                        scrollback.scroll_down(rows.saturating_sub(3).max(3));
                        scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                    }
                    b"[A" => {
                        // History up
                        if !history.is_empty() {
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
                            redraw_prompt_line(prompt_prefix, &buf, cursor);
                        }
                    }
                    b"[B" => {
                        // History down
                        if let Some(i) = hist_idx {
                            if i + 1 < history.len() {
                                let next = i + 1;
                                hist_idx = Some(next);
                                buf = history[next].clone();
                            } else {
                                hist_idx = None;
                                buf = saved_draft.clone();
                            }
                            cursor = buf.chars().count();
                            redraw_prompt_line(prompt_prefix, &buf, cursor);
                        }
                    }
                    b"[C" => {
                        if cursor < buf.chars().count() {
                            cursor += 1;
                            redraw_prompt_line(prompt_prefix, &buf, cursor);
                        }
                    }
                    b"[D" => {
                        if cursor > 0 {
                            cursor -= 1;
                            redraw_prompt_line(prompt_prefix, &buf, cursor);
                        }
                    }
                    b"[H" | b"OH" => {
                        cursor = 0;
                        redraw_prompt_line(prompt_prefix, &buf, cursor);
                    }
                    b"[F" | b"OF" => {
                        cursor = buf.chars().count();
                        redraw_prompt_line(prompt_prefix, &buf, cursor);
                    }
                    b"[3~" => {
                        let len = buf.chars().count();
                        if cursor < len {
                            let b0 = char_to_byte_idx(&buf, cursor);
                            let b1 = char_to_byte_idx(&buf, cursor + 1);
                            buf.replace_range(b0..b1, "");
                            redraw_prompt_line(prompt_prefix, &buf, cursor);
                        }
                    }
                    _ => {}
                }
            }
            // Printable ASCII or UTF-8
            _ if b >= 0x20 => {
                let ch = if b < 0x80 {
                    b as char
                } else {
                    let width = utf8_width(b);
                    let mut ubuf = vec![b];
                    for _ in 1..width {
                        let mut nb = [0u8; 1];
                        if unsafe { read(STDIN_FILENO, nb.as_mut_ptr() as *mut c_void, 1) } <= 0 {
                            break;
                        }
                        ubuf.push(nb[0]);
                    }
                    match std::str::from_utf8(&ubuf)
                        .ok()
                        .and_then(|s| s.chars().next())
                    {
                        Some(c) => c,
                        None => continue,
                    }
                };
                if scrollback.is_scrolled() {
                    scrollback.scroll_offset = 0;
                    let byte_idx = char_to_byte_idx(&buf, cursor);
                    buf.insert(byte_idx, ch);
                    cursor += 1;
                    scrollback.render_viewport(p, prompt_prefix, &buf, cursor);
                } else {
                    let byte_idx = char_to_byte_idx(&buf, cursor);
                    buf.insert(byte_idx, ch);
                    cursor += 1;
                    redraw_prompt_line(prompt_prefix, &buf, cursor);
                }
            }
            _ => {}
        }
    }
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

fn redraw_prompt_line(prompt_prefix: &str, input: &str, cursor_chars: usize) {
    let prefix_len = visible_char_len(prompt_prefix) + 1;
    let col = prefix_len + cursor_chars + 1;
    let mut out = io::stdout().lock();
    let _ = write!(out, "\r\x1b[2K{prompt_prefix} {input}\x1b[{col}G");
    let _ = out.flush();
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

#[cfg(not(unix))]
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
}
