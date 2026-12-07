use std::env;

#[cfg(windows)]
pub fn enable_windows_vt() {
    use std::os::raw::c_void;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> *mut c_void;
        fn GetConsoleMode(hConsoleHandle: *mut c_void, lpMode: *mut u32) -> i32;
        fn SetConsoleMode(hConsoleHandle: *mut c_void, dwMode: u32) -> i32;
    }
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if !h.is_null() && h as isize != -1 {
            let mut mode = 0u32;
            if GetConsoleMode(h, &mut mode) != 0 {
                let _ = SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn enable_windows_vt() {}

pub fn colors_enabled() -> bool {
    env::var_os("NO_COLOR").is_none()
}

pub struct Palette {
    pub enabled: bool,
}

impl Palette {
    pub fn new() -> Self {
        Self {
            enabled: colors_enabled(),
        }
    }

    pub fn wrap(&self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    // Masculine dark-steel / slate / gunmetal / emerald / amber palette
    pub fn steel_bold(&self, text: &str) -> String {
        self.wrap("1;38;5;33", text)
    }

    pub fn cyan_cmd(&self, text: &str) -> String {
        self.wrap("1;38;5;39", text)
    }

    pub fn slate(&self, text: &str) -> String {
        self.wrap("38;5;244", text)
    }

    pub fn silver(&self, text: &str) -> String {
        self.wrap("38;5;252", text)
    }

    pub fn emerald(&self, text: &str) -> String {
        self.wrap("1;38;5;42", text)
    }

    pub fn amber(&self, text: &str) -> String {
        self.wrap("1;38;5;214", text)
    }

    pub fn crimson(&self, text: &str) -> String {
        self.wrap("1;38;5;196", text)
    }
}

pub struct LogoInfo<'a> {
    pub active_provider: &'a str,
    pub active_model: &'a str,
    pub agent_mode: &'a str,
    pub ui_mode: &'a str,
    pub access_mode: &'a str,
    pub rpm_used: u32,
    pub rpm_limit: u32,
    pub tpm_used: u32,
    pub tpm_limit: u32,
    pub chunk_count: usize,
    pub ecc_skills: usize,
    pub mcp_count: usize,
}

const TERMINOS_ART: [&str; 6] = [
    " ████████╗███████╗██████╗ ███╗   ███╗██╗███╗   ██╗ ██████╗ ███████╗",
    " ╚══██╔══╝██╔════╝██╔══██╗████╗ ████║██║████╗  ██║██╔═══██╗██╔════╝",
    "    ██║   █████╗  ██████╔╝██╔████╔██║██║██╔██╗ ██║██║   ██║███████╗",
    "    ██║   ██╔══╝  ██╔══██╗██║╚██╔╝██║██║██║╚██╗██║██║   ██║╚════██║",
    "    ██║   ███████╗██║  ██║██║ ╚═╝ ██║██║██║ ╚████║╚██████╔╝███████║",
    "    ╚═╝   ╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚═╝╚═╝  ╚═══╝ ╚═════╝ ╚══════╝",
];

const TERMINOS_GRADIENT: [&str; 6] = [
    "1;38;5;27",
    "1;38;5;33",
    "1;38;5;39",
    "1;38;5;45",
    "1;38;5;38",
    "1;38;5;32",
];

pub fn logo_lines(p: &Palette, info: &LogoInfo<'_>) -> Vec<String> {
    let mut out = Vec::with_capacity(12);
    for (line, code) in TERMINOS_ART.iter().zip(TERMINOS_GRADIENT.iter()) {
        out.push(p.wrap(code, line));
    }
    let subtitle = if cfg!(windows) {
        "terminOS // Secure Low-RAM Windows Terminal Agent"
    } else {
        "terminOS // Secure Low-RAM Linux Terminal Agent"
    };
    out.push(format!(" {} {}", p.slate("▸"), p.silver(subtitle)));
    out.push(format!(
        " {} {} {}",
        p.slate("▸"),
        p.slate("Creator : parthasdey2304 |"),
        p.steel_bold("https://github.com/parthasdey2304")
    ));
    out.push(format!(
        " {} mode: {}  {}  ui: {}  {}  model: {}:{}  {}  access: {}  {}  {}/{} RPM · {}/{} TPM",
        p.slate("▸"),
        p.cyan_cmd(info.agent_mode),
        p.slate("|"),
        p.silver(info.ui_mode),
        p.slate("|"),
        p.emerald(info.active_provider),
        p.emerald(info.active_model),
        p.slate("|"),
        p.amber(info.access_mode),
        p.slate("|"),
        info.rpm_used,
        info.rpm_limit,
        info.tpm_used,
        info.tpm_limit,
    ));
    out.push(format!(
        " {} skills: {}  {}  mcps: {}  {}  memory-chunks: {}  {}  {}",
        p.slate("▸"),
        p.cyan_cmd(&info.ecc_skills.to_string()),
        p.slate("|"),
        p.cyan_cmd(&info.mcp_count.to_string()),
        p.slate("|"),
        p.cyan_cmd(&info.chunk_count.to_string()),
        p.slate("|"),
        p.slate("/settings /plan /build /system-design /ui /model /connect /mcp /security-scan")
    ));
    out.push(String::new());
    out
}

/// Renders the centered TERMINOS geometric hero landing banner for Stock: Terminos mode.
/// Preserves the terminal's native background (no black canvas fill) and adapts to small panes.
pub fn render_centered_hero(
    p: &Palette,
    viewport_rows: usize,
    cols: usize,
    info: &LogoInfo<'_>,
) -> Vec<String> {
    let wordmark: [(&str, &str); 4] = [
        (" ▀█▀ █▀▀ █▀█ █▀▄▀█ ", "█ █▄ █ █▀█ █▀▀"),
        ("  █  ██▄ █▀▄ █ ▀ █ ", "█ █ ▀█ █▄█ ▀▀█"),
        ("  ▀  ▀▀▀ ▀ ▀ ▀   ▀ ", "▀ ▀  ▀ ▀▀▀ ▀▀▀"),
        ("", ""),
    ];
    let mut hero_lines: Vec<String> = Vec::new();
    if cols >= 70 && viewport_rows >= 12 {
        for (line, code) in TERMINOS_ART.iter().zip(TERMINOS_GRADIENT.iter()) {
            let plain_len = line.chars().count();
            let pad = cols.saturating_sub(plain_len) / 2;
            hero_lines.push(format!("{}{}", " ".repeat(pad), p.wrap(code, line)));
        }
    } else if cols >= 36 && viewport_rows >= 10 {
        for (left, right) in wordmark.iter().take(3) {
            let plain_len = left.chars().count() + right.chars().count();
            let pad = cols.saturating_sub(plain_len) / 2;
            let styled = if p.enabled {
                format!(
                    "{}\x1b[1;38;5;44m{left}\x1b[1;38;5;255m{right}\x1b[0m",
                    " ".repeat(pad)
                )
            } else {
                format!("{}{left}{right}", " ".repeat(pad))
            };
            hero_lines.push(styled);
        }
    } else {
        let plain = "TERMINOS";
        let pad = cols.saturating_sub(plain.len()) / 2;
        let styled = if p.enabled {
            format!(
                "{}\x1b[1;38;5;44mTERM\x1b[1;38;5;255mINOS\x1b[0m",
                " ".repeat(pad)
            )
        } else {
            format!("{}{plain}", " ".repeat(pad))
        };
        hero_lines.push(styled);
    }

    let subtitle = format!(
        "terminOS v{} • Pure-Rust Low-RAM Harness • {}",
        env!("CARGO_PKG_VERSION"),
        info.ui_mode
    );
    let sub_clipped: String = subtitle.chars().take(cols.saturating_sub(2)).collect();
    let sub_pad = cols.saturating_sub(sub_clipped.chars().count()) / 2;
    hero_lines.push(format!("{}{}", " ".repeat(sub_pad), p.slate(&sub_clipped)));

    if cols >= 44 && viewport_rows >= 9 {
        let stats_plain = format!(
            "skills:{}  mcps:{}  memory:{}  access:{}",
            info.ecc_skills, info.mcp_count, info.chunk_count, info.access_mode
        );
        let st_clipped: String = stats_plain.chars().take(cols.saturating_sub(2)).collect();
        let st_pad = cols.saturating_sub(st_clipped.chars().count()) / 2;
        hero_lines.push(format!("{}{}", " ".repeat(st_pad), p.silver(&st_clipped)));
    }

    let top_pad = viewport_rows.saturating_sub(hero_lines.len()) / 2;
    let mut out = Vec::with_capacity(viewport_rows);
    for _ in 0..top_pad {
        out.push(String::new());
    }
    for line in hero_lines {
        if out.len() < viewport_rows {
            out.push(line);
        }
    }
    while out.len() < viewport_rows {
        out.push(String::new());
    }
    out
}

pub fn print_command_line(p: &Palette, cmd: &str) {
    println!("{}", p.cyan_cmd(cmd));
}

pub fn format_reply_blue(p: &Palette, reply: &str) -> String {
    let (_, cols) = crate::tui::terminal_size();
    crate::markdown::render_markdown(p, reply, cols)
}

pub const USER_BUBBLE_MARKER: &str = "\x1eTERMINOS_USER\x1e";

/// Format a user chat message as a right-aligned slate bubble flush against the right edge
/// of `cols` (Antigravity Desktop style), leaving AI replies and tool work on the left.
pub fn format_user_message_right(
    p: &Palette,
    msg: &str,
    cols: usize,
    accent_ansi: &str,
) -> Vec<String> {
    let trimmed = msg.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let width = cols.max(24);
    let max_bubble_content = (width * 72 / 100)
        .clamp(16, width.saturating_sub(6))
        .max(12);
    let mut wrapped: Vec<String> = Vec::new();
    for raw_line in trimmed.lines() {
        let segs = crate::markdown::wrap_ansi_line(raw_line.trim(), max_bubble_content);
        for s in segs {
            // Ensure hard cap so a single unbreakable token never skews right border alignment
            if s.chars().count() > max_bubble_content {
                let mut buf = String::new();
                for ch in s.chars() {
                    buf.push(ch);
                    if buf.chars().count() == max_bubble_content {
                        wrapped.push(std::mem::take(&mut buf));
                    }
                }
                if !buf.is_empty() {
                    wrapped.push(buf);
                }
            } else {
                wrapped.push(s);
            }
        }
    }
    if wrapped.is_empty() {
        wrapped.push(String::new());
    }
    let inner_w = wrapped
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .max(1);
    let bubble_total_w = inner_w + 3; // " " + text + " " + "┃"
    let right_margin = if width >= 36 { 1 } else { 0 };
    let left_pad = width.saturating_sub(bubble_total_w + right_margin);

    let mut out = Vec::with_capacity(wrapped.len());
    for line in wrapped {
        let len = line.chars().count();
        let right_pad = inner_w.saturating_sub(len);
        if p.enabled {
            out.push(format!(
                "{}\x1b[48;5;236;38;5;255m {}{} \x1b[{accent_ansi}m┃\x1b[0m",
                " ".repeat(left_pad),
                line,
                " ".repeat(right_pad),
            ));
        } else {
            out.push(format!(
                "{} {}{} │",
                " ".repeat(left_pad),
                line,
                " ".repeat(right_pad),
            ));
        }
    }
    out
}

pub fn expand_scrollback_line(
    p: &Palette,
    line: &str,
    cols: usize,
    accent_ansi: &str,
) -> Vec<String> {
    if let Some(raw_user) = line.strip_prefix(USER_BUBBLE_MARKER) {
        let mut rendered = format_user_message_right(p, raw_user, cols, accent_ansi);
        if rendered.is_empty() {
            rendered.push(String::new());
        }
        rendered
    } else {
        crate::markdown::wrap_ansi_line(line, cols.max(1))
    }
}

pub fn print_reply_blue(p: &Palette, reply: &str) {
    println!("{}", format_reply_blue(p, reply));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_hero_centers_terminos_without_black_background() {
        let p = Palette { enabled: true };
        let info = LogoInfo {
            active_provider: "gemini",
            active_model: "gemini-3.5-flash-lite",
            agent_mode: "BUILD",
            ui_mode: "Stock: Terminos",
            access_mode: "Ask (Y/N)",
            rpm_used: 0,
            rpm_limit: 15,
            tpm_used: 0,
            tpm_limit: 250000,
            chunk_count: 3,
            ecc_skills: 3,
            mcp_count: 0,
        };
        let rows = render_centered_hero(&p, 20, 100, &info);
        assert_eq!(rows.len(), 20);
        let joined = rows.join("\n");
        assert!(joined.contains("████████╗"));
        assert!(joined.contains("Stock: Terminos"));
        assert!(!joined.contains("\x1b[40m"));
        assert!(!joined.contains("\x1b[48;2;0;0;0m"));

        let compact = render_centered_hero(&p, 12, 42, &info).join("\n");
        assert!(compact.contains("▀█▀"));
    }

    #[test]
    fn user_message_right_aligns_bubble_inside_terminal_width() {
        let p = Palette { enabled: true };
        let lines = format_user_message_right(&p, "hello terminOS", 100, "1;38;5;44");
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("                    "));
        assert!(lines[0].contains("hello terminOS"));
        assert!(lines[0].contains("┃"));

        // Multi-line bubble inside a 64-col split left pane stays right-aligned and flush-edged
        let long_msg = "pop a subagent so that I can see the screen at the bottom and tell the model to show /usr right now";
        let split_lines = expand_scrollback_line(
            &p,
            &format!("{USER_BUBBLE_MARKER}{long_msg}"),
            64,
            "1;38;5;44",
        );
        assert!(split_lines.len() >= 2);
        let widths: Vec<usize> = split_lines
            .iter()
            .map(|l| crate::tui::visible_char_len(l))
            .collect();
        assert!(widths.iter().all(|&w| w == widths[0] && w <= 64));
    }
}
