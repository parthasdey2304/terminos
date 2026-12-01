use std::env;

#[cfg(windows)]
pub fn enable_windows_vt() {
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> isize;
        fn GetConsoleMode(hConsoleHandle: isize, lpMode: *mut u32) -> i32;
        fn SetConsoleMode(hConsoleHandle: isize, dwMode: u32) -> i32;
    }
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if h != 0 && h != -1 {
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
    pub active_model: &'a str,
    pub access_mode: &'a str,
    pub rpm_used: u32,
    pub rpm_limit: u32,
    pub tpm_used: u32,
    pub tpm_limit: u32,
    pub chunk_count: usize,
}

pub fn logo_lines(p: &Palette, info: &LogoInfo<'_>) -> Vec<String> {
    let lines = [
        " ████████╗███████╗██████╗ ███╗   ███╗██╗███╗   ██╗ ██████╗ ███████╗",
        " ╚══██╔══╝██╔════╝██╔══██╗████╗ ████║██║████╗  ██║██╔═══██╗██╔════╝",
        "    ██║   █████╗  ██████╔╝██╔████╔██║██║██╔██╗ ██║██║   ██║███████╗",
        "    ██║   ██╔══╝  ██╔══██╗██║╚██╔╝██║██║██║╚██╗██║██║   ██║╚════██║",
        "    ██║   ███████╗██║  ██║██║ ╚═╝ ██║██║██║ ╚████║╚██████╔╝███████║",
        "    ╚═╝   ╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚═╝╚═╝  ╚═══╝ ╚═════╝ ╚══════╝",
    ];
    let codes = [
        "1;38;5;27",
        "1;38;5;33",
        "1;38;5;39",
        "1;38;5;45",
        "1;38;5;38",
        "1;38;5;32",
    ];
    let mut out = Vec::with_capacity(11);
    for (line, code) in lines.iter().zip(codes.iter()) {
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
        " {} model: {}  {}  access: {}  {}  limits: {}/{} RPM · {}/{} TPM  {}  chunks: {}",
        p.slate("▸"),
        p.emerald(info.active_model),
        p.slate("|"),
        p.amber(info.access_mode),
        p.slate("|"),
        info.rpm_used,
        info.rpm_limit,
        info.tpm_used,
        info.tpm_limit,
        p.slate("|"),
        p.cyan_cmd(&info.chunk_count.to_string())
    ));
    out.push(format!(
        " {} {}",
        p.slate("▸"),
        p.slate("Commands: /model  /access  /status  /memory  /history  /clear  /clear-memory  /help  /exit")
    ));
    out.push(String::new());
    out
}

pub fn print_command_line(p: &Palette, cmd: &str) {
    println!("{}", p.cyan_cmd(cmd));
}

pub fn format_reply_blue(p: &Palette, reply: &str) -> String {
    p.steel_bold(reply)
}

pub fn print_reply_blue(p: &Palette, reply: &str) {
    println!("{}", format_reply_blue(p, reply));
}
