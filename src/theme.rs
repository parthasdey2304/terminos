use crate::config::{config_dir, ensure_private_dir, AgentMode, Config, ThemeSurface, UiMode};
use crate::tools::{AgentProgress, TodoItem, TodoStatus};
use crate::ui::Palette;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeColors {
    #[serde(default = "def_accent")]
    pub accent_ansi: String,
    #[serde(default = "def_assistant")]
    pub assistant_ansi: String,
    #[serde(default = "def_tool")]
    pub tool_ansi: String,
    #[serde(default = "def_diff_add")]
    pub diff_add_ansi: String,
    #[serde(default = "def_diff_del")]
    pub diff_del_ansi: String,
    #[serde(default = "def_muted")]
    pub muted_ansi: String,
    #[serde(default = "def_warn")]
    pub warn_ansi: String,
    #[serde(default = "def_err")]
    pub error_ansi: String,
    #[serde(default = "def_ok")]
    pub success_ansi: String,
}

fn def_accent() -> String {
    "1;38;5;39".to_string()
}
fn def_assistant() -> String {
    "38;5;252".to_string()
}
fn def_tool() -> String {
    "38;5;75".to_string()
}
fn def_diff_add() -> String {
    "38;5;42".to_string()
}
fn def_diff_del() -> String {
    "38;5;203".to_string()
}
fn def_muted() -> String {
    "38;5;244".to_string()
}
fn def_warn() -> String {
    "1;38;5;214".to_string()
}
fn def_err() -> String {
    "1;38;5;196".to_string()
}
fn def_ok() -> String {
    "1;38;5;42".to_string()
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            accent_ansi: def_accent(),
            assistant_ansi: def_assistant(),
            tool_ansi: def_tool(),
            diff_add_ansi: def_diff_add(),
            diff_del_ansi: def_diff_del(),
            muted_ansi: def_muted(),
            warn_ansi: def_warn(),
            error_ansi: def_err(),
            success_ansi: def_ok(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UiThemeSpec {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Base layout: "opencode" | "minimal" | "split"
    #[serde(default = "def_layout")]
    pub layout: String,
    /// Border glyphs: "rounded" | "square" | "ascii" | "none"
    #[serde(default = "def_borders")]
    pub borders: String,
    #[serde(default = "def_true")]
    pub show_header_bar: bool,
    #[serde(default = "def_true")]
    pub show_footer_bar: bool,
    #[serde(default = "def_true")]
    pub show_todo_widget: bool,
    #[serde(default = "def_true")]
    pub show_working_indicator: bool,
    #[serde(default = "def_sidebar_pct")]
    pub sidebar_width_pct: u16,
    #[serde(default = "def_sidebar_sections")]
    pub sidebar_sections: Vec<String>,
    #[serde(default = "def_prompt_symbol")]
    pub prompt_symbol: String,
    #[serde(default)]
    pub colors: ThemeColors,
}

fn def_layout() -> String {
    "opencode".to_string()
}
fn def_borders() -> String {
    "rounded".to_string()
}
fn def_true() -> bool {
    true
}
fn def_sidebar_pct() -> u16 {
    28
}
fn def_sidebar_sections() -> Vec<String> {
    vec![
        "todos".to_string(),
        "ecc".to_string(),
        "mcps".to_string(),
        "files".to_string(),
    ]
}
fn def_prompt_symbol() -> String {
    "terminos❯".to_string()
}

impl Default for UiThemeSpec {
    fn default() -> Self {
        Self::preset(UiMode::Terminos)
    }
}

impl UiThemeSpec {
    pub fn preset(mode: UiMode) -> Self {
        match mode {
            UiMode::Terminos => Self {
                name: "terminos".to_string(),
                description: "Stock: Terminos — centered TERMINOS hero, transparent canvas, bottom-docked OpenCode composer bar & footer".to_string(),
                layout: "terminos".to_string(),
                borders: "bar".to_string(),
                show_header_bar: true,
                show_footer_bar: true,
                show_todo_widget: true,
                show_working_indicator: true,
                sidebar_width_pct: 28,
                sidebar_sections: def_sidebar_sections(),
                prompt_symbol: "┃".to_string(),
                colors: ThemeColors {
                    accent_ansi: "1;38;5;44".to_string(),
                    assistant_ansi: "38;5;255".to_string(),
                    tool_ansi: "38;5;81".to_string(),
                    muted_ansi: "38;5;244".to_string(),
                    ..ThemeColors::default()
                },
            },
            UiMode::OpenCode => Self {
                name: "opencode".to_string(),
                description: "OpenCode-style bordered cards, bottom composer & status footer (keeps top logo & normal stream)".to_string(),
                layout: "opencode".to_string(),
                borders: "rounded".to_string(),
                show_header_bar: true,
                show_footer_bar: true,
                show_todo_widget: true,
                show_working_indicator: true,
                sidebar_width_pct: 28,
                sidebar_sections: def_sidebar_sections(),
                prompt_symbol: "terminos❯".to_string(),
                colors: ThemeColors::default(),
            },
            UiMode::Minimal => Self {
                name: "minimal".to_string(),
                description: "Classic terminOS plain line stream + compact status bar and input box".to_string(),
                layout: "minimal".to_string(),
                borders: "ascii".to_string(),
                show_header_bar: false,
                show_footer_bar: true,
                show_todo_widget: true,
                show_working_indicator: true,
                sidebar_width_pct: 24,
                sidebar_sections: vec!["todos".to_string()],
                prompt_symbol: "terminos❯".to_string(),
                colors: ThemeColors::default(),
            },
            UiMode::Split => Self {
                name: "split".to_string(),
                description: "Full split-pane TUI with live sidebar (Todos, ECC, MCPs, Modified Files) + main stream".to_string(),
                layout: "split".to_string(),
                borders: "square".to_string(),
                show_header_bar: true,
                show_footer_bar: true,
                show_todo_widget: true,
                show_working_indicator: true,
                sidebar_width_pct: 30,
                sidebar_sections: def_sidebar_sections(),
                prompt_symbol: "terminos❯".to_string(),
                colors: ThemeColors::default(),
            },
            UiMode::Custom => Self::preset(UiMode::Terminos),
        }
    }
}

pub const BUILTIN_THEME_PRESETS: &[(&str, &str)] = &[
    (
        "stock",
        "Native transparent canvas + subtle composer slate pill & cyan/violet accent bar",
    ),
    (
        "stock-transparent",
        "100% transparent background everywhere (hairline divider + left accent bar only)",
    ),
    (
        "opencode-slate",
        "Deep charcoal composer surface with violet/cyan accents (zero pitch-black fill)",
    ),
    ("nord", "Cool arctic cyan & frost slate foreground palette"),
    (
        "emerald-steel",
        "Terminal green/emerald accents with gunmetal muted labels",
    ),
];

pub fn apply_theme_preset(theme: &mut UiThemeSpec, preset_name: &str) {
    match preset_name.trim().to_ascii_lowercase().as_str() {
        "stock-transparent" | "transparent" => {
            theme.colors.accent_ansi = "1;38;5;44".to_string();
            theme.colors.tool_ansi = "38;5;81".to_string();
            theme.colors.muted_ansi = "38;5;244".to_string();
        }
        "opencode-slate" | "slate" => {
            theme.colors.accent_ansi = "1;38;5;135".to_string();
            theme.colors.tool_ansi = "38;5;81".to_string();
            theme.colors.muted_ansi = "38;5;245".to_string();
        }
        "nord" => {
            theme.colors.accent_ansi = "1;38;5;110".to_string();
            theme.colors.tool_ansi = "38;5;109".to_string();
            theme.colors.success_ansi = "1;38;5;108".to_string();
            theme.colors.muted_ansi = "38;5;243".to_string();
        }
        "emerald-steel" | "emerald" => {
            theme.colors.accent_ansi = "1;38;5;42".to_string();
            theme.colors.tool_ansi = "38;5;48".to_string();
            theme.colors.muted_ansi = "38;5;242".to_string();
        }
        _ => {}
    }
}

pub fn themes_dir() -> PathBuf {
    config_dir().join("ui-themes")
}

pub fn resolve_active_theme(cfg: &Config) -> UiThemeSpec {
    let mut theme = match cfg.ui_mode {
        UiMode::Custom => {
            if let Some(ref name) = cfg.custom_ui_theme {
                load_custom_theme(name).unwrap_or_else(|| UiThemeSpec::preset(UiMode::Terminos))
            } else {
                UiThemeSpec::preset(UiMode::Terminos)
            }
        }
        other => UiThemeSpec::preset(other),
    };
    apply_theme_preset(&mut theme, &cfg.theme_preset);
    if cfg.high_contrast {
        theme.colors.muted_ansi = "38;5;250".to_string();
        theme.colors.accent_ansi = "1;97".to_string();
        theme.colors.assistant_ansi = "97".to_string();
    }
    theme
}

pub fn load_custom_theme(name: &str) -> Option<UiThemeSpec> {
    let clean = sanitize_theme_name(name);
    if clean.is_empty() {
        return None;
    }
    let path = themes_dir().join(format!("{clean}.json"));
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<UiThemeSpec>(&raw).ok()
}

pub fn list_custom_themes() -> Vec<String> {
    let Ok(entries) = fs::read_dir(themes_dir()) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    names
}

pub fn scaffold_custom_theme(name: &str) -> io::Result<PathBuf> {
    let clean = sanitize_theme_name(name);
    let safe_name = if clean.is_empty() {
        "my-custom".to_string()
    } else {
        clean
    };
    let dir = themes_dir();
    ensure_private_dir(&dir)?;
    let path = dir.join(format!("{safe_name}.json"));
    let mut spec = UiThemeSpec::preset(UiMode::Terminos);
    spec.name = safe_name;
    spec.description = "Custom terminOS UI theme — edit layout, borders, panels, sidebar_sections, and ANSI colors".to_string();
    let json = serde_json::to_string_pretty(&spec)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&path, format!("{json}\n"))?;
    Ok(path)
}

fn sanitize_theme_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

pub fn custom_ui_builder_guide() -> &'static str {
    "Custom UI Builder Options (~/.config/terminos/ui-themes/<name>.json):\n\
     - layout           : \"opencode\" | \"minimal\" | \"split\"\n\
     - borders          : \"rounded\" | \"square\" | \"ascii\" | \"none\"\n\
     - show_header_bar  : true | false (top session/model/mode bar)\n\
     - show_footer_bar  : true | false (bottom shortcuts & usage bar)\n\
     - show_todo_widget : true | false (live AI todo checklist)\n\
     - show_working_indicator : true | false (Antigravity-style live phase banner)\n\
     - sidebar_width_pct: 15..40 (used when layout=\"split\")\n\
     - sidebar_sections : [\"todos\", \"ecc\", \"mcps\", \"files\"]\n\
     - prompt_symbol    : e.g. \"terminos❯\" or \"λ\"\n\
     - colors           : ANSI codes for accent_ansi, assistant_ansi, tool_ansi, diff_add_ansi, diff_del_ansi, muted_ansi, warn_ansi, error_ansi, success_ansi"
}

#[derive(Debug, Clone, Copy)]
pub struct BoxGlyphs {
    pub tl: char,
    #[allow(dead_code)]
    pub tr: char,
    pub bl: char,
    #[allow(dead_code)]
    pub br: char,
    pub h: char,
    pub v: char,
}

impl BoxGlyphs {
    pub fn from_style(style: &str) -> Self {
        match style.to_ascii_lowercase().as_str() {
            "square" => Self {
                tl: '┌',
                tr: '┐',
                bl: '└',
                br: '┘',
                h: '─',
                v: '│',
            },
            "ascii" => Self {
                tl: '+',
                tr: '+',
                bl: '+',
                br: '+',
                h: '-',
                v: '|',
            },
            "none" => Self {
                tl: ' ',
                tr: ' ',
                bl: ' ',
                br: ' ',
                h: ' ',
                v: ' ',
            },
            _ => Self {
                tl: '╭',
                tr: '╮',
                bl: '╰',
                br: '╯',
                h: '─',
                v: '│',
            },
        }
    }
}

pub fn render_working_banner(p: &Palette, theme: &UiThemeSpec, progress: &AgentProgress) -> String {
    if !theme.show_working_indicator || progress.working_phase.is_empty() {
        return String::new();
    }
    let badge = format!("[{}]", progress.working_phase);
    let styled_badge = match progress.working_phase.to_ascii_lowercase().as_str() {
        "security check" => p.amber(&badge),
        "done" => p.emerald(&badge),
        "failed" => p.crimson(&badge),
        _ => p.wrap(&theme.colors.accent_ansi, &badge),
    };
    if progress.working_detail.is_empty() {
        format!("  {} {}", p.slate("◆"), styled_badge)
    } else {
        format!(
            "  {} {} {}",
            p.slate("◆"),
            styled_badge,
            p.wrap(&theme.colors.muted_ansi, &progress.working_detail)
        )
    }
}

pub fn render_todo_lines(p: &Palette, theme: &UiThemeSpec, todos: &[TodoItem]) -> Vec<String> {
    if !theme.show_todo_widget || todos.is_empty() {
        return Vec::new();
    }
    let g = BoxGlyphs::from_style(&theme.borders);
    let mut lines = Vec::with_capacity(todos.len() + 2);
    lines.push(format!(
        "{}{} {} {}",
        p.wrap(&theme.colors.muted_ansi, &format!("{}{}", g.tl, g.h)),
        p.wrap(&theme.colors.accent_ansi, " AI Todo Checklist "),
        p.wrap(
            &theme.colors.muted_ansi,
            &format!("({} items)", todos.len())
        ),
        ""
    ));
    for item in todos {
        let badge = item.status.badge();
        let styled_badge = match item.status {
            TodoStatus::Done => p.emerald(badge),
            TodoStatus::Working | TodoStatus::GettingInfo => {
                p.wrap(&theme.colors.accent_ansi, badge)
            }
            TodoStatus::SecurityCheck | TodoStatus::CommitToGithub => p.amber(badge),
            TodoStatus::Failed => p.crimson(badge),
            TodoStatus::Listed | TodoStatus::Skipped => p.wrap(&theme.colors.muted_ansi, badge),
        };
        lines.push(format!(
            "{} {} {}",
            p.wrap(&theme.colors.muted_ansi, &g.v.to_string()),
            styled_badge,
            p.silver(&item.title)
        ));
    }
    lines.push(p.wrap(
        &theme.colors.muted_ansi,
        &format!("{}{}", g.bl, g.h.to_string().repeat(36)),
    ));
    lines
}

pub fn render_tool_card(
    p: &Palette,
    theme: &UiThemeSpec,
    tool_name: &str,
    summary: &str,
    diff_lines: &[String],
    is_error: bool,
    output_preview: Option<&str>,
) -> Vec<String> {
    let g = BoxGlyphs::from_style(&theme.borders);
    let status_tag = if is_error {
        p.crimson("[ERR]")
    } else {
        p.emerald("[OK]")
    };
    let title = if summary.is_empty() {
        tool_name.to_string()
    } else {
        format!("{tool_name}: {summary}")
    };

    if theme.layout == "minimal" {
        let mut out = vec![format!(
            "  {} {}",
            status_tag,
            p.wrap(&theme.colors.tool_ansi, &title)
        )];
        for d in diff_lines.iter().take(6) {
            out.push(format!("    {}", style_diff_line(p, theme, d)));
        }
        return out;
    }

    let mut lines = Vec::new();
    lines.push(format!(
        "{}{} {} {}",
        p.wrap(&theme.colors.muted_ansi, &format!("{}{}", g.tl, g.h)),
        status_tag,
        p.wrap(&theme.colors.tool_ansi, &title),
        ""
    ));
    for d in diff_lines.iter().take(10) {
        lines.push(format!(
            "{} {}",
            p.wrap(&theme.colors.muted_ansi, &g.v.to_string()),
            style_diff_line(p, theme, d)
        ));
    }
    if let Some(preview) = output_preview {
        for l in preview.lines().take(3) {
            if !l.trim().is_empty() {
                let clipped: String = l.chars().take(90).collect();
                lines.push(format!(
                    "{} {}",
                    p.wrap(&theme.colors.muted_ansi, &g.v.to_string()),
                    p.wrap(&theme.colors.muted_ansi, &clipped)
                ));
            }
        }
    }
    lines.push(p.wrap(
        &theme.colors.muted_ansi,
        &format!("{}{}", g.bl, g.h.to_string().repeat(28)),
    ));
    lines
}

fn style_diff_line(p: &Palette, theme: &UiThemeSpec, line: &str) -> String {
    if line.starts_with('+') {
        p.wrap(&theme.colors.diff_add_ansi, line)
    } else if line.starts_with('-') {
        p.wrap(&theme.colors.diff_del_ansi, line)
    } else {
        p.wrap(&theme.colors.muted_ansi, line)
    }
}

pub struct StatusBarContext<'a> {
    pub provider_id: &'a str,
    pub model_name: &'a str,
    pub agent_mode: AgentMode,
    pub access_mode: &'a str,
    pub ui_mode: UiMode,
    pub ecc_skills: usize,
    pub mcp_count: usize,
    pub rpm_used: u32,
    pub rpm_limit: u32,
}

pub fn render_footer_bar(p: &Palette, theme: &UiThemeSpec, ctx: &StatusBarContext<'_>) -> String {
    if !theme.show_footer_bar {
        return String::new();
    }
    if theme.layout == "terminos" {
        return format!(
            "{} | {}:{} | {} | rpm:{}/{} | {} | shift+tab modes  ctrl+p commands  ctrl+x leader  /model switch",
            ctx.agent_mode.short_badge(),
            ctx.provider_id,
            ctx.model_name,
            ctx.ui_mode.display_name(),
            ctx.rpm_used,
            ctx.rpm_limit,
            format_rss_badge(),
        );
    }
    if p.enabled && theme.layout == "opencode" {
        let mode_pill = match ctx.agent_mode {
            AgentMode::Plan => "\x1b[1;30;43m PLAN \x1b[0;48;5;235m",
            AgentMode::Build => "\x1b[1;30;42m BUILD \x1b[0;48;5;235m",
            AgentMode::SystemDesign => "\x1b[1;30;46m SYSTEM DESIGN \x1b[0;48;5;235m",
        };
        return format!(
            "\x1b[48;5;235m{mode_pill} \x1b[38;5;39m{}\x1b[38;5;244m/\x1b[38;5;252m{}  \x1b[38;5;240m│\x1b[38;5;214m {}  \x1b[38;5;240m│\x1b[38;5;250m skills:{} mcp:{} rpm:{}/{}  \x1b[38;5;240m│\x1b[38;5;245m /settings  Ctrl+P mode  /help\x1b[0m",
            ctx.provider_id,
            ctx.model_name,
            ctx.access_mode,
            ctx.ecc_skills,
            ctx.mcp_count,
            ctx.rpm_used,
            ctx.rpm_limit,
        );
    }
    let mode_badge = match ctx.agent_mode {
        AgentMode::Plan => p.amber("[PLAN]"),
        AgentMode::Build => p.emerald("[BUILD]"),
        AgentMode::SystemDesign => p.steel_bold("[SYSTEM DESIGN]"),
    };
    format!(
        "{}  {} {}:{}  {}  ui:{}  {}  skills:{}  mcp:{}  rpm:{}/{}  {}",
        mode_badge,
        p.slate("|"),
        p.cyan_cmd(ctx.provider_id),
        p.silver(ctx.model_name),
        p.slate("|"),
        p.slate(ctx.ui_mode.id()),
        p.amber(ctx.access_mode),
        ctx.ecc_skills,
        ctx.mcp_count,
        ctx.rpm_used,
        ctx.rpm_limit,
        p.slate("[/settings /plan /build /system-design /ui /model /connect /mcp]")
    )
}

#[cfg(target_os = "linux")]
pub fn current_rss_kb() -> Option<u64> {
    let raw = fs::read_to_string("/proc/self/status").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;
            return Some(kb);
        }
    }
    None
}

#[cfg(windows)]
pub fn current_rss_kb() -> Option<u64> {
    use std::os::raw::c_void;
    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }
    let mut pmc = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) };
    if ok != 0 {
        Some((pmc.working_set_size / 1024) as u64)
    } else {
        None
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn current_rss_kb() -> Option<u64> {
    None
}

pub fn format_rss_badge() -> String {
    match current_rss_kb() {
        Some(kb) => format!("{:.1} MB RAM", kb as f64 / 1024.0),
        None => "low RAM".to_string(),
    }
}

pub fn git_branch_short(cwd: &Path) -> Option<String> {
    let mut cur = Some(cwd);
    while let Some(dir) = cur {
        let head = dir.join(".git").join("HEAD");
        if let Ok(raw) = fs::read_to_string(&head) {
            let trimmed = raw.trim();
            if let Some(ref_path) = trimmed.strip_prefix("ref: ") {
                let branch = ref_path
                    .strip_prefix("refs/heads/")
                    .unwrap_or(ref_path)
                    .to_string();
                if !branch.is_empty() {
                    return Some(branch);
                }
            } else if trimmed.len() >= 7 {
                return Some(trimmed[..7].to_string());
            }
        }
        cur = dir.parent();
    }
    None
}

pub fn stock_composer_bg_seq(surface: ThemeSurface, preset: &str) -> &'static str {
    if matches!(surface, ThemeSurface::TransparentBorderless)
        || preset.eq_ignore_ascii_case("stock-transparent")
        || preset.eq_ignore_ascii_case("transparent")
    {
        ""
    } else {
        // Soft slate composer tint ONLY inside the bottom composer box (never pitch black #000000).
        "\x1b[48;5;235m"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StockBoxGeometry {
    pub box_w: usize,
    pub left_col: usize, // 1-based column
}

pub fn compute_stock_box_geometry(cols: usize) -> StockBoxGeometry {
    let box_w = if cols >= 120 {
        (cols * 54 / 100).clamp(68, 94)
    } else if cols >= 84 {
        (cols * 72 / 100).clamp(62, cols.saturating_sub(8))
    } else if cols >= 58 {
        cols.saturating_sub(4)
    } else {
        cols.max(20)
    };
    let left_col = cols.saturating_sub(box_w) / 2 + 1;
    StockBoxGeometry { box_w, left_col }
}

pub fn render_stock_mode_bar_plain(
    cfg: &Config,
    rpm_used: u32,
    rpm_limit: u32,
) -> (String, String) {
    let resolved = cfg.active_resolved_model();
    let mode_group = match cfg.agent_mode {
        AgentMode::Plan => "[*Plan | Build | System Design]",
        AgentMode::Build => "[Plan | *Build | System Design]",
        AgentMode::SystemDesign => "[Plan | Build | *System Design]",
    };
    let left = format!(
        "{mode_group} · {} : {}",
        resolved.provider_id, resolved.display_name
    );
    let right = format!("{rpm_used}/{rpm_limit} RPM · {}", format_rss_badge());
    (left, right)
}

pub fn render_stock_composer_meta_row(
    p: &Palette,
    cfg: &Config,
    box_w: usize,
    rpm_used: u32,
    rpm_limit: u32,
    leader_pending: bool,
) -> String {
    let resolved = cfg.active_resolved_model();
    let bg = if p.enabled {
        stock_composer_bg_seq(cfg.theme_surface, &cfg.theme_preset)
    } else {
        ""
    };
    let rst = if p.enabled { "\x1b[0m" } else { "" };
    let bar_ansi = cfg.agent_mode.accent_ansi();
    let (plain_left, plain_right) = render_stock_mode_bar_plain(cfg, rpm_used, rpm_limit);
    let short_right = match current_rss_kb() {
        Some(kb) => format!("{:.1} MB", kb as f64 / 1024.0),
        None => format!("{rpm_used}/{rpm_limit} RPM"),
    };
    let compact_left = format!(
        "[{}] · {}:{}",
        cfg.agent_mode.short_badge(),
        resolved.provider_id,
        resolved.display_name
    );
    let usable_w = box_w.max(20);

    if !p.enabled {
        let mut line = format!("┃ {plain_left}");
        if line.chars().count() + plain_right.chars().count() + 3 <= usable_w {
            let pad =
                usable_w.saturating_sub(line.chars().count() + plain_right.chars().count() + 1);
            line.push_str(&" ".repeat(pad));
            line.push_str(&plain_right);
        } else {
            line = format!("┃ {compact_left}");
        }
        if leader_pending {
            line.push_str(" [^X]");
        }
        return line.chars().take(usable_w).collect();
    }

    let chip = |active: bool, label: &str, active_color: &str| -> String {
        if active {
            format!("\x1b[{active_color}m{label}\x1b[0m{bg}")
        } else {
            format!("\x1b[38;5;245m{label}\x1b[0m{bg}")
        }
    };
    let chips = format!(
        "\x1b[38;5;242m[\x1b[0m{bg}{} \x1b[38;5;240m|\x1b[0m{bg} {} \x1b[38;5;240m|\x1b[0m{bg} {}\x1b[38;5;242m]\x1b[0m{bg}",
        chip(cfg.agent_mode == AgentMode::Plan, "Plan", "1;38;5;135"),
        chip(cfg.agent_mode == AgentMode::Build, "Build", "1;38;5;44"),
        chip(
            cfg.agent_mode == AgentMode::SystemDesign,
            "System Design",
            "1;38;5;214"
        ),
    );
    let model_part = format!(
        "\x1b[38;5;244m · \x1b[38;5;39m{}\x1b[38;5;244m : \x1b[38;5;254m{}\x1b[0m{bg}",
        resolved.provider_id, resolved.display_name
    );
    let leader_tag = if leader_pending {
        format!(" \x1b[1;38;5;214m[^X]\x1b[0m{bg}")
    } else {
        String::new()
    };
    let ltag_len = if leader_pending { 5 } else { 0 };
    let full_left_vis = 2 + plain_left.chars().count() + ltag_len;
    let right_full_vis = plain_right.chars().count();
    let right_short_vis = short_right.chars().count();

    if full_left_vis + right_full_vis + 2 <= usable_w {
        let pad = usable_w.saturating_sub(full_left_vis + right_full_vis + 1);
        let right_styled = format!("\x1b[38;5;244m{plain_right}\x1b[0m{bg}");
        format!(
            "{bg}\x1b[{bar_ansi}m┃\x1b[0m{bg} {chips}{model_part}{leader_tag}{}{right_styled} {rst}",
            " ".repeat(pad)
        )
    } else if full_left_vis + right_short_vis + 2 <= usable_w {
        let pad = usable_w.saturating_sub(full_left_vis + right_short_vis + 1);
        let right_styled = format!("\x1b[38;5;244m{short_right}\x1b[0m{bg}");
        format!(
            "{bg}\x1b[{bar_ansi}m┃\x1b[0m{bg} {chips}{model_part}{leader_tag}{}{right_styled} {rst}",
            " ".repeat(pad)
        )
    } else if full_left_vis < usable_w {
        let pad = usable_w.saturating_sub(full_left_vis);
        format!(
            "{bg}\x1b[{bar_ansi}m┃\x1b[0m{bg} {chips}{model_part}{leader_tag}{}{rst}",
            " ".repeat(pad)
        )
    } else {
        let p_lbl = if cfg.agent_mode == AgentMode::Plan {
            "Plan"
        } else {
            "P"
        };
        let b_lbl = if cfg.agent_mode == AgentMode::Build {
            "Build"
        } else {
            "B"
        };
        let s_lbl = if cfg.agent_mode == AgentMode::SystemDesign {
            "Sys"
        } else {
            "S"
        };
        let mini_plain = format!(
            "[{p_lbl}|{b_lbl}|{s_lbl}] · {}:{}{}",
            resolved.provider_id,
            resolved.display_name,
            if leader_pending { " [^X]" } else { "" }
        );
        if 2 + mini_plain.chars().count() < usable_w {
            let mini_chips = format!(
                "\x1b[38;5;242m[\x1b[0m{bg}{}\x1b[38;5;240m|\x1b[0m{bg}{}\x1b[38;5;240m|\x1b[0m{bg}{}\x1b[38;5;242m]\x1b[0m{bg}",
                chip(cfg.agent_mode == AgentMode::Plan, p_lbl, "1;38;5;135"),
                chip(cfg.agent_mode == AgentMode::Build, b_lbl, "1;38;5;44"),
                chip(cfg.agent_mode == AgentMode::SystemDesign, s_lbl, "1;38;5;214"),
            );
            let mini_model = format!(
                "\x1b[38;5;244m · \x1b[38;5;39m{}\x1b[38;5;244m:\x1b[38;5;254m{}\x1b[0m{bg}",
                resolved.provider_id, resolved.display_name
            );
            let pad = usable_w.saturating_sub(2 + mini_plain.chars().count());
            format!(
                "{bg}\x1b[{bar_ansi}m┃\x1b[0m{bg} {mini_chips}{mini_model}{leader_tag}{}{rst}",
                " ".repeat(pad)
            )
        } else {
            let compact_full = format!(
                "┃ {compact_left}{}",
                if leader_pending { " [^X]" } else { "" }
            );
            let clipped: String = compact_full
                .chars()
                .take(usable_w.saturating_sub(1))
                .collect();
            let pad = usable_w.saturating_sub(clipped.chars().count());
            format!(
                "{bg}\x1b[{bar_ansi}m┃\x1b[0m{bg}\x1b[38;5;252m{}{}{rst}",
                clipped.chars().skip(1).collect::<String>(),
                " ".repeat(pad)
            )
        }
    }
}

pub fn render_stock_footer_line(p: &Palette, cwd: &Path, cfg: &Config, box_w: usize) -> String {
    let branch = git_branch_short(cwd).map(|b| {
        if b.chars().count() > 16 {
            let head: String = b.chars().take(14).collect();
            format!("{head}..")
        } else {
            b
        }
    });
    let cwd_str = if box_w < 86 {
        cwd.file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| cwd.display().to_string())
    } else {
        cwd.display().to_string()
    };
    let max_cwd = (box_w / 4).clamp(10, 24);
    let short_cwd = if cwd_str.chars().count() > max_cwd {
        let tail: String = cwd_str
            .chars()
            .rev()
            .take(max_cwd.saturating_sub(3))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("...{tail}")
    } else {
        cwd_str
    };
    let loc_plain = match branch {
        Some(ref b) => format!("{short_cwd}:{b}"),
        None => short_cwd.clone(),
    };
    let hints_wide = format!(
        "shift+tab modes  ctrl+p cmds  ctrl+x leader  /model  {}",
        env!("CARGO_PKG_VERSION")
    );
    let hints_mid = format!("shift+tab  ctrl+p  /model  {}", env!("CARGO_PKG_VERSION"));
    let hints_tight = format!("ctrl+p · /model · {}", env!("CARGO_PKG_VERSION"));

    if !p.enabled {
        if loc_plain.chars().count() + hints_wide.chars().count() + 2 <= box_w {
            let pad = box_w.saturating_sub(loc_plain.chars().count() + hints_wide.chars().count());
            return format!("{loc_plain}{}{hints_wide}", " ".repeat(pad));
        }
        if loc_plain.chars().count() + hints_mid.chars().count() + 2 <= box_w {
            let pad = box_w.saturating_sub(loc_plain.chars().count() + hints_mid.chars().count());
            return format!("{loc_plain}{}{hints_mid}", " ".repeat(pad));
        }
        return format!("{loc_plain}  {hints_tight}")
            .chars()
            .take(box_w)
            .collect();
    }

    let loc_styled = match branch {
        Some(ref b) => format!("\x1b[38;5;245m{short_cwd}\x1b[38;5;240m:\x1b[38;5;44m{b}\x1b[0m"),
        None => format!("\x1b[38;5;245m{short_cwd}\x1b[0m"),
    };
    let ver = env!("CARGO_PKG_VERSION");
    if loc_plain.chars().count() + hints_wide.chars().count() + 2 <= box_w {
        let pad = box_w.saturating_sub(loc_plain.chars().count() + hints_wide.chars().count());
        let h = format!(
            "\x1b[38;5;252mshift+tab\x1b[38;5;244m modes  \x1b[38;5;252mctrl+p\x1b[38;5;244m cmds  \x1b[38;5;252mctrl+x\x1b[38;5;244m leader  \x1b[38;5;44m/model\x1b[38;5;244m  \x1b[38;5;246m{ver}\x1b[0m"
        );
        format!("{loc_styled}{}{h}", " ".repeat(pad))
    } else if loc_plain.chars().count() + hints_mid.chars().count() + 2 <= box_w {
        let pad = box_w.saturating_sub(loc_plain.chars().count() + hints_mid.chars().count());
        let h = format!(
            "\x1b[38;5;252mshift+tab\x1b[38;5;244m  \x1b[38;5;252mctrl+p\x1b[38;5;244m  \x1b[38;5;44m/model\x1b[38;5;244m  \x1b[38;5;246m{ver}\x1b[0m"
        );
        format!("{loc_styled}{}{h}", " ".repeat(pad))
    } else {
        let clipped: String = format!("{loc_plain} · {} · {ver}", cfg.ui_mode.id())
            .chars()
            .take(box_w)
            .collect();
        p.slate(&clipped)
    }
}

pub fn render_split_sidebar_lines(
    p: &Palette,
    theme: &UiThemeSpec,
    progress: &AgentProgress,
    ecc_summary: &str,
    mcp_summary: &str,
    width: usize,
) -> Vec<String> {
    let mut lines = Vec::new();
    let w = width.max(18);
    let g = BoxGlyphs::from_style(&theme.borders);
    lines.push(p.wrap(
        &theme.colors.accent_ansi,
        &format!("{} Workspace Panel", g.tl),
    ));

    for section in &theme.sidebar_sections {
        match section.as_str() {
            "todos" => {
                lines.push(p.steel_bold("Todos:"));
                if progress.todos.is_empty() {
                    lines.push(p.slate("  (none yet)"));
                } else {
                    for t in progress.todos.iter().take(6) {
                        let txt: String = format!("{} {}", t.status.badge(), t.title)
                            .chars()
                            .take(w.saturating_sub(2))
                            .collect();
                        lines.push(format!("  {txt}"));
                    }
                }
            }
            "ecc" => {
                lines.push(p.steel_bold("ECC Harness:"));
                lines.push(p.slate(&format!("  {ecc_summary}")));
            }
            "mcps" => {
                lines.push(p.steel_bold("MCP Servers:"));
                lines.push(p.slate(&format!("  {mcp_summary}")));
            }
            "files" => {
                lines.push(p.steel_bold("Modified Files:"));
                if progress.modified_files.is_empty() {
                    lines.push(p.slate("  (clean)"));
                } else {
                    for f in progress.modified_files.iter().take(5) {
                        let clipped: String = f.chars().take(w.saturating_sub(4)).collect();
                        lines.push(p.emerald(&format!("  * {clipped}")));
                    }
                }
            }
            _ => {}
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_four_ui_presets_and_high_contrast() {
        let mut cfg = Config::default();
        for mode in [
            UiMode::Terminos,
            UiMode::OpenCode,
            UiMode::Minimal,
            UiMode::Split,
        ] {
            cfg.ui_mode = mode;
            let theme = resolve_active_theme(&cfg);
            assert_eq!(theme.layout, mode.id());
        }
        cfg.high_contrast = true;
        let hc = resolve_active_theme(&cfg);
        assert_eq!(hc.colors.assistant_ansi, "97");
    }

    #[test]
    fn renders_todo_badges_and_working_banner_without_panics() {
        let p = Palette { enabled: false };
        let theme = UiThemeSpec::preset(UiMode::OpenCode);
        let mut progress = AgentProgress::default();
        progress.set_phase("Security check", "Running zero-skip audit");
        progress.todos = vec![
            TodoItem {
                title: "Read Cargo.toml".to_string(),
                status: TodoStatus::Done,
            },
            TodoItem {
                title: "Audit credentials".to_string(),
                status: TodoStatus::SecurityCheck,
            },
            TodoItem {
                title: "Push PR".to_string(),
                status: TodoStatus::CommitToGithub,
            },
        ];

        let banner = render_working_banner(&p, &theme, &progress);
        assert!(banner.contains("[Security check]"));
        let todo_lines = render_todo_lines(&p, &theme, &progress.todos);
        let joined = todo_lines.join("\n");
        assert!(joined.contains("{done}"));
        assert!(joined.contains("{security check}"));
        assert!(joined.contains("{commit to GitHub}"));
    }

    #[test]
    fn stock_composer_and_footer_avoid_black_canvas_fill() {
        let p = Palette { enabled: true };
        let mut cfg = Config::default();

        // Responsive centered geometry checks across wide desktop, laptop, split, and tiny panes
        let wide = compute_stock_box_geometry(180);
        assert!(wide.box_w <= 94 && wide.box_w >= 68);
        assert!(wide.left_col > 30);

        let mid = compute_stock_box_geometry(100);
        assert!(mid.box_w < 100 && mid.left_col > 10);

        let tiny = compute_stock_box_geometry(48);
        assert_eq!(tiny.box_w, 48);
        assert_eq!(tiny.left_col, 1);

        let meta = render_stock_composer_meta_row(&p, &cfg, wide.box_w, 1, 15, false);
        assert!(meta.contains("Plan"));
        assert!(meta.contains("Build"));
        assert!(meta.contains("System Design"));
        assert!(!meta.contains("\x1b[40m"));
        assert!(!meta.contains("\x1b[48;2;0;0;0m"));

        cfg.theme_surface = ThemeSurface::TransparentBorderless;
        let transparent_meta = render_stock_composer_meta_row(&p, &cfg, wide.box_w, 1, 15, true);
        assert!(!transparent_meta.contains("\x1b[48;5;235m"));
        assert!(transparent_meta.contains("[^X]"));

        let footer = render_stock_footer_line(&p, Path::new("."), &cfg, wide.box_w);
        assert!(footer.contains("shift+tab"));
        assert!(footer.contains("ctrl+p"));
        assert!(footer.contains("/model"));
        assert!(!footer.contains("\x1b[40m"));
    }
}
