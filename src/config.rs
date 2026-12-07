use crate::models::{
    find_resolved_model, CustomModelEntry, ProviderKind, ResolvedModel, ALLOWED_MODELS,
    DEFAULT_MODEL_ID,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_API_BASE_URL: &str = "https://generativelanguage.googleapis.com";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessMode {
    #[default]
    Ask,
    AutoPilot,
}

impl AccessMode {
    pub fn display_name(self) -> &'static str {
        match self {
            AccessMode::Ask => "Ask (Y/N)",
            AccessMode::AutoPilot => "Auto Pilot",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiMode {
    #[default]
    #[serde(alias = "stock")]
    Terminos,
    OpenCode,
    Minimal,
    Split,
    Custom,
}

impl UiMode {
    pub fn id(self) -> &'static str {
        match self {
            UiMode::Terminos => "terminos",
            UiMode::OpenCode => "opencode",
            UiMode::Minimal => "minimal",
            UiMode::Split => "split",
            UiMode::Custom => "custom",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            UiMode::Terminos => "Stock: Terminos",
            UiMode::OpenCode => "OpenCode",
            UiMode::Minimal => "Minimal",
            UiMode::Split => "Split Pane",
            UiMode::Custom => "Custom JSON",
        }
    }

    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "1" | "terminos" | "stock" | "stock-terminos" | "default" => Some(UiMode::Terminos),
            "2" | "opencode" | "open-code" => Some(UiMode::OpenCode),
            "3" | "minimal" | "plain" | "classic" => Some(UiMode::Minimal),
            "4" | "split" | "split-pane" | "sidebar" => Some(UiMode::Split),
            "5" | "custom" | "theme" => Some(UiMode::Custom),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeSurface {
    #[default]
    SlatePill,
    TransparentBorderless,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    Plan,
    #[default]
    Build,
    SystemDesign,
}

impl AgentMode {
    pub fn display_name(self) -> &'static str {
        match self {
            AgentMode::Plan => "PLAN",
            AgentMode::Build => "BUILD",
            AgentMode::SystemDesign => "SYSTEM DESIGN",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            AgentMode::Plan => "Plan",
            AgentMode::Build => "Build",
            AgentMode::SystemDesign => "System Design",
        }
    }

    pub fn accent_ansi(self) -> &'static str {
        match self {
            AgentMode::Plan => "1;38;5;135",
            AgentMode::Build => "1;38;5;44",
            AgentMode::SystemDesign => "1;38;5;214",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            AgentMode::Plan => AgentMode::Build,
            AgentMode::Build => AgentMode::SystemDesign,
            AgentMode::SystemDesign => AgentMode::Plan,
        }
    }
}

pub fn resolve_access_choice(input: &str) -> Option<AccessMode> {
    let norm = input.trim().to_ascii_lowercase();
    let compact = norm.split_whitespace().collect::<Vec<_>>().join("-");
    match compact.as_str() {
        "1" | "ask" | "y/n" | "yn" | "ask-y/n" | "ask-(y/n)" | "prompt" => Some(AccessMode::Ask),
        "2" | "auto" | "autopilot" | "auto-pilot" | "pilot" => Some(AccessMode::AutoPilot),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RateLimitConfig {
    pub rpm: u32,
    pub tpm: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_provider_id")]
    pub active_provider: String,
    pub active_model: String,
    pub model_limits: BTreeMap<String, RateLimitConfig>,
    #[serde(default)]
    pub api_base_url: Option<String>,
    #[serde(default)]
    pub provider_base_urls: BTreeMap<String, String>,
    #[serde(default)]
    pub custom_models: Vec<CustomModelEntry>,
    #[serde(default)]
    pub access_mode: AccessMode,
    #[serde(default)]
    pub ui_mode: UiMode,
    #[serde(default)]
    pub custom_ui_theme: Option<String>,
    #[serde(default)]
    pub agent_mode: AgentMode,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub external_hooks_enabled: bool,
    #[serde(default = "default_theme_preset")]
    pub theme_preset: String,
    #[serde(default)]
    pub theme_surface: ThemeSurface,
    #[serde(default)]
    pub recent_models: Vec<String>,
    #[serde(default = "default_leader_timeout_ms")]
    pub leader_timeout_ms: u64,
    #[serde(default = "default_subagent_rpm_cap")]
    pub subagent_rpm_cap: u32,
}

fn default_theme_preset() -> String {
    "stock".to_string()
}

fn default_leader_timeout_ms() -> u64 {
    1500
}

fn default_subagent_rpm_cap() -> u32 {
    10
}

fn default_provider_id() -> String {
    "gemini".to_string()
}

impl Default for Config {
    fn default() -> Self {
        let mut model_limits = BTreeMap::new();
        for m in ALLOWED_MODELS {
            model_limits.insert(
                m.id.to_string(),
                RateLimitConfig {
                    rpm: m.default_rpm,
                    tpm: m.default_tpm,
                },
            );
        }
        Self {
            active_provider: default_provider_id(),
            active_model: DEFAULT_MODEL_ID.to_string(),
            model_limits,
            api_base_url: None,
            provider_base_urls: BTreeMap::new(),
            custom_models: Vec::new(),
            access_mode: AccessMode::Ask,
            ui_mode: UiMode::Terminos,
            custom_ui_theme: None,
            agent_mode: AgentMode::Build,
            high_contrast: false,
            external_hooks_enabled: false,
            theme_preset: default_theme_preset(),
            theme_surface: ThemeSurface::SlatePill,
            recent_models: vec![format!("{}:{}", default_provider_id(), DEFAULT_MODEL_ID)],
            leader_timeout_ms: default_leader_timeout_ms(),
            subagent_rpm_cap: default_subagent_rpm_cap(),
        }
    }
}

impl Config {
    pub fn normalize(&mut self) {
        if let Some(resolved) = find_resolved_model(&self.active_model, &self.custom_models) {
            self.active_model = resolved.id;
            self.active_provider = resolved.provider_id;
        } else {
            self.active_model = DEFAULT_MODEL_ID.to_string();
            self.active_provider = default_provider_id();
        }
        for m in ALLOWED_MODELS {
            self.model_limits
                .entry(m.id.to_string())
                .or_insert(RateLimitConfig {
                    rpm: m.default_rpm,
                    tpm: m.default_tpm,
                });
        }
        for cm in &self.custom_models {
            self.model_limits
                .entry(cm.id.clone())
                .or_insert(RateLimitConfig {
                    rpm: cm.rpm.max(1),
                    tpm: cm.tpm.max(1_000),
                });
        }
        if self.theme_preset.trim().is_empty() {
            self.theme_preset = default_theme_preset();
        }
        if self.leader_timeout_ms == 0 {
            self.leader_timeout_ms = default_leader_timeout_ms();
        }
    }

    pub fn record_recent_model(&mut self, provider: &str, model: &str) {
        let key = format!("{provider}:{model}");
        self.recent_models.retain(|item| item != &key);
        self.recent_models.insert(0, key);
        self.recent_models.truncate(8);
    }

    pub fn active_resolved_model(&self) -> ResolvedModel {
        find_resolved_model(&self.active_model, &self.custom_models)
            .unwrap_or_else(|| ResolvedModel::from(&ALLOWED_MODELS[0]))
    }

    pub fn limits_for(&self, model_id: &str) -> RateLimitConfig {
        if let Some(cfg) = self.model_limits.get(model_id) {
            return cfg.clone();
        }
        if let Some(spec) = find_resolved_model(model_id, &self.custom_models) {
            return RateLimitConfig {
                rpm: spec.default_rpm,
                tpm: spec.default_tpm,
            };
        }
        RateLimitConfig {
            rpm: 15,
            tpm: 250_000,
        }
    }

    /// Effective rate limit for subagents: honors `subagent_rpm_cap` (default 10 RPM)
    /// while never exceeding the underlying model's configured RPM limit.
    pub fn effective_subagent_limits(&self, model_id: &str) -> RateLimitConfig {
        let base = self.limits_for(model_id);
        let cap = if self.subagent_rpm_cap == 0 {
            base.rpm
        } else {
            base.rpm.min(self.subagent_rpm_cap)
        };
        RateLimitConfig {
            rpm: cap.max(1),
            tpm: base.tpm,
        }
    }

    pub fn effective_api_base_url(&self) -> String {
        if let Ok(v) = env::var("TERMINOS_API_BASE_URL") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return trimmed.trim_end_matches('/').to_string();
            }
        }
        if let Some(ref url) = self.api_base_url {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                return trimmed.trim_end_matches('/').to_string();
            }
        }
        DEFAULT_API_BASE_URL.to_string()
    }

    pub fn effective_provider_base_url(&self, model: &ResolvedModel) -> String {
        if let Ok(v) = env::var("TERMINOS_API_BASE_URL") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return trimmed.trim_end_matches('/').to_string();
            }
        }
        if let Some(url) = self.provider_base_urls.get(&model.provider_id) {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                return trimmed.trim_end_matches('/').to_string();
            }
        }
        if model.provider == ProviderKind::Gemini {
            if let Some(ref url) = self.api_base_url {
                let trimmed = url.trim();
                if !trimmed.is_empty() {
                    return trimmed.trim_end_matches('/').to_string();
                }
            }
        }
        model.base_url.trim_end_matches('/').to_string()
    }
}

pub fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(up) = env::var_os("USERPROFILE") {
            if !up.is_empty() {
                return PathBuf::from(up);
            }
        }
    }
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_dir() -> PathBuf {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("terminos");
        }
    }
    #[cfg(windows)]
    if let Some(appdata) = env::var_os("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("terminos");
        }
    }
    home_dir().join(".config").join("terminos")
}

pub fn data_dir() -> PathBuf {
    if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("terminos");
        }
    }
    #[cfg(windows)]
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local).join("terminos");
        }
    }
    home_dir().join(".local").join("share").join("terminos")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn credentials_path() -> PathBuf {
    config_dir().join("credentials")
}

pub fn memory_db_path() -> PathBuf {
    data_dir().join("memory.db")
}

pub fn ensure_private_dir(path: &Path) -> io::Result<()> {
    if path.exists() {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "refusing symlinked terminOS config directory",
            ));
        }
    }
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn ensure_not_symlink(path: &Path) -> io::Result<()> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("refusing symlinked path {}", path.display()),
            ));
        }
    }
    Ok(())
}

pub fn load_config() -> Config {
    let path = config_path();
    if ensure_not_symlink(&path).is_err() {
        return Config::default();
    }
    let mut cfg = match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str::<Config>(&raw).unwrap_or_default(),
        Err(_) => Config::default(),
    };
    cfg.normalize();
    cfg
}

pub fn save_config(cfg: &Config) -> io::Result<()> {
    let dir = config_dir();
    ensure_private_dir(&dir)?;
    let path = config_path();
    ensure_not_symlink(&path)?;
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&path, format!("{json}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn provider_env_vars(provider_id: &str) -> Vec<String> {
    let norm = provider_id
        .trim()
        .to_ascii_uppercase()
        .replace(['-', '.'], "_");
    let mut vars = vec![format!("TERMINOS_{norm}_API_KEY")];
    match norm.as_str() {
        "GEMINI" => vars.push("GEMINI_API_KEY".to_string()),
        "ANTHROPIC" => vars.push("ANTHROPIC_API_KEY".to_string()),
        "OPENAI" => vars.push("OPENAI_API_KEY".to_string()),
        "OPENROUTER" => vars.push("OPENROUTER_API_KEY".to_string()),
        _ => vars.push(format!("{norm}_API_KEY")),
    }
    vars
}

fn canonical_cred_key(provider_id: &str) -> String {
    let norm = provider_id
        .trim()
        .to_ascii_uppercase()
        .replace(['-', '.'], "_");
    format!("TERMINOS_{norm}_API_KEY")
}

fn parse_credentials_map(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cleaned = line.strip_prefix("export ").unwrap_or(line).trim();
        if let Some((k, v)) = cleaned.split_once('=') {
            let key_name = k.trim().to_ascii_uppercase();
            let val = v.trim().trim_matches('"').trim_matches('\'').trim();
            if !val.is_empty() {
                map.insert(key_name, val.to_string());
            }
        } else {
            let val = cleaned.trim_matches('"').trim_matches('\'').trim();
            if !val.is_empty() {
                map.entry("TERMINOS_GEMINI_API_KEY".to_string())
                    .or_insert_with(|| val.to_string());
            }
        }
    }
    map
}

pub fn load_provider_api_key(provider_id: &str) -> Option<String> {
    let vars = provider_env_vars(provider_id);
    for var in &vars {
        if let Ok(val) = env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    let cred_path = credentials_path();
    if ensure_not_symlink(&cred_path).is_err() {
        return None;
    }
    if let Ok(raw) = fs::read_to_string(cred_path) {
        let map = parse_credentials_map(&raw);
        for var in &vars {
            if let Some(v) = map.get(var) {
                return Some(v.clone());
            }
        }
    }
    None
}

pub fn save_provider_api_key(provider_id: &str, key: &str) -> io::Result<()> {
    let dir = config_dir();
    ensure_private_dir(&dir)?;
    let path = credentials_path();
    ensure_not_symlink(&path)?;
    let mut map = if let Ok(raw) = fs::read_to_string(&path) {
        parse_credentials_map(&raw)
    } else {
        BTreeMap::new()
    };
    let clean = key.trim();
    let var_name = canonical_cred_key(provider_id);
    if clean.is_empty() {
        map.remove(&var_name);
    } else {
        map.insert(var_name, clean.to_string());
    }
    let mut out = String::new();
    for (k, v) in &map {
        out.push_str(&format!("{k}={v}\n"));
    }
    fs::write(&path, out)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn configured_provider_keys() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for provider in ["gemini", "anthropic", "openai", "openrouter", "ollama"] {
        if let Some(k) = load_provider_api_key(provider) {
            out.insert(provider.to_string(), mask_api_key(&k));
        }
    }
    if let Ok(raw) = fs::read_to_string(credentials_path()) {
        for (k, v) in parse_credentials_map(&raw) {
            let pid = k
                .strip_prefix("TERMINOS_")
                .unwrap_or(&k)
                .strip_suffix("_API_KEY")
                .unwrap_or(&k)
                .to_ascii_lowercase();
            out.entry(pid).or_insert_with(|| mask_api_key(&v));
        }
    }
    out
}

pub fn load_api_key() -> Option<String> {
    load_provider_api_key("gemini")
}

#[allow(dead_code)]
pub fn save_api_key(key: &str) -> io::Result<()> {
    save_provider_api_key("gemini", key)
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return "(not set)".to_string();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}...{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_api_keys_safely() {
        assert_eq!(mask_api_key(""), "(not set)");
        assert_eq!(mask_api_key("short"), "****");
        assert_eq!(mask_api_key("AIzaSyAbCdEfGhIj1234"), "AIza...1234");
    }

    #[test]
    fn default_config_includes_all_curated_models_and_stock_terminos_ui() {
        let cfg = Config::default();
        assert_eq!(cfg.active_provider, "gemini");
        assert_eq!(cfg.active_model, "gemini-3.5-flash-lite");
        assert_eq!(cfg.access_mode, AccessMode::Ask);
        assert_eq!(cfg.ui_mode, UiMode::Terminos);
        assert_eq!(cfg.agent_mode, AgentMode::Build);
        assert_eq!(cfg.theme_preset, "stock");
        assert_eq!(cfg.theme_surface, ThemeSurface::SlatePill);
        assert_eq!(cfg.model_limits.len(), ALLOWED_MODELS.len());
        assert_eq!(cfg.limits_for("gemini-3.5-flash-lite").rpm, 15);
        assert_eq!(cfg.limits_for("gemini-3.8-flash").rpm, 5);
        assert_eq!(cfg.limits_for("gemini-4-hydrogen").rpm, 5);
    }

    #[test]
    fn parses_multi_provider_credentials_and_preserves_legacy() {
        let raw = "GEMINI_API_KEY=AIzaGemini123456\nexport TERMINOS_ANTHROPIC_API_KEY=\"sk-ant-abc123\"\nTERMINOS_OPENAI_API_KEY='sk-openai-xyz'\n";
        let map = parse_credentials_map(raw);
        assert_eq!(map.get("GEMINI_API_KEY").unwrap(), "AIzaGemini123456");
        assert_eq!(
            map.get("TERMINOS_ANTHROPIC_API_KEY").unwrap(),
            "sk-ant-abc123"
        );
        assert_eq!(map.get("TERMINOS_OPENAI_API_KEY").unwrap(), "sk-openai-xyz");
    }

    #[test]
    fn access_and_ui_mode_resolution_and_backward_compat() {
        assert_eq!(resolve_access_choice("1"), Some(AccessMode::Ask));
        assert_eq!(resolve_access_choice("ask"), Some(AccessMode::Ask));
        assert_eq!(resolve_access_choice("2"), Some(AccessMode::AutoPilot));
        assert_eq!(
            resolve_access_choice("Auto Pilot"),
            Some(AccessMode::AutoPilot)
        );
        assert_eq!(resolve_access_choice("invalid"), None);

        assert_eq!(UiMode::from_str_loose("stock"), Some(UiMode::Terminos));
        assert_eq!(UiMode::from_str_loose("terminos"), Some(UiMode::Terminos));
        assert_eq!(UiMode::from_str_loose("opencode"), Some(UiMode::OpenCode));
        assert_eq!(UiMode::from_str_loose("minimal"), Some(UiMode::Minimal));
        assert_eq!(UiMode::from_str_loose("split"), Some(UiMode::Split));
        assert_eq!(UiMode::from_str_loose("custom"), Some(UiMode::Custom));

        assert_eq!(AgentMode::Plan.toggle(), AgentMode::Build);
        assert_eq!(AgentMode::Build.toggle(), AgentMode::SystemDesign);
        assert_eq!(AgentMode::SystemDesign.toggle(), AgentMode::Plan);
        assert_eq!(AgentMode::SystemDesign.display_name(), "SYSTEM DESIGN");

        let legacy = r#"{"active_model":"gemini-3.8-flash","model_limits":{}}"#;
        let mut parsed: Config = serde_json::from_str(legacy).unwrap();
        parsed.normalize();
        assert_eq!(parsed.access_mode, AccessMode::Ask);
        assert_eq!(parsed.ui_mode, UiMode::Terminos);
        assert_eq!(parsed.active_provider, "gemini");
    }
}
