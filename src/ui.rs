use std::env;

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

pub fn print_logo(
    p: &Palette,
    active_model: &str,
    rpm_used: u32,
    rpm_limit: u32,
    tpm_used: u32,
    tpm_limit: u32,
    chunk_count: usize,
) {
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
    println!();
    for (line, code) in lines.iter().zip(codes.iter()) {
        println!("{}", p.wrap(code, line));
    }
    println!(
        " {} {}",
        p.slate("▸"),
        p.silver("TERMINOS // Secure Low-RAM Linux Terminal Agent")
    );
    println!(
        " {} model: {}  {}  limits: {}/{} RPM · {}/{} TPM  {}  chunks: {}",
        p.slate("▸"),
        p.emerald(active_model),
        p.slate("|"),
        rpm_used,
        rpm_limit,
        tpm_used,
        tpm_limit,
        p.slate("|"),
        p.cyan_cmd(&chunk_count.to_string())
    );
    println!(
        " {} {}",
        p.slate("▸"),
        p.slate("Commands: /model  /status  /memory  /clear  /help  /exit")
    );
    println!();
}

pub fn print_command_line(p: &Palette, cmd: &str) {
    println!("{}", p.cyan_cmd(cmd));
}
