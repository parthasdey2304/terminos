use crate::models::{find_model_by_id, ALLOWED_MODELS, DEFAULT_MODEL_ID};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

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
    pub active_model: String,
    pub model_limits: BTreeMap<String, RateLimitConfig>,
    #[serde(default)]
    pub api_base_url: Option<String>,
    #[serde(default)]
    pub access_mode: AccessMode,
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
            active_model: DEFAULT_MODEL_ID.to_string(),
            model_limits,
            api_base_url: None,
            access_mode: AccessMode::Ask,
        }
    }
}

impl Config {
    pub fn normalize(&mut self) {
        if find_model_by_id(&self.active_model).is_none() {
            self.active_model = DEFAULT_MODEL_ID.to_string();
        }
        for m in ALLOWED_MODELS {
            self.model_limits
                .entry(m.id.to_string())
                .or_insert(RateLimitConfig {
                    rpm: m.default_rpm,
                    tpm: m.default_tpm,
                });
        }
    }

    pub fn limits_for(&self, model_id: &str) -> RateLimitConfig {
        if let Some(cfg) = self.model_limits.get(model_id) {
            return cfg.clone();
        }
        if let Some(spec) = find_model_by_id(model_id) {
            return RateLimitConfig {
                rpm: spec.default_rpm,
                tpm: spec.default_tpm,
            };
        }
        RateLimitConfig {
            rpm: 5,
            tpm: 250_000,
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

pub fn ensure_private_dir(path: &PathBuf) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub fn load_config() -> Config {
    let path = config_path();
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

pub fn load_api_key() -> Option<String> {
    for var in ["TERMINOS_GEMINI_API_KEY", "GEMINI_API_KEY"] {
        if let Ok(val) = env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    let cred_path = credentials_path();
    if let Ok(raw) = fs::read_to_string(cred_path) {
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line
                .strip_prefix("TERMINOS_GEMINI_API_KEY=")
                .or_else(|| line.strip_prefix("GEMINI_API_KEY="))
                .or_else(|| line.strip_prefix("export TERMINOS_GEMINI_API_KEY="))
                .or_else(|| line.strip_prefix("export GEMINI_API_KEY="))
            {
                let key = rest.trim().trim_matches('"').trim_matches('\'').trim();
                if !key.is_empty() {
                    return Some(key.to_string());
                }
            } else if !line.contains('=') {
                let key = line.trim_matches('"').trim_matches('\'').trim();
                if !key.is_empty() {
                    return Some(key.to_string());
                }
            }
        }
    }
    None
}

#[allow(dead_code)]
pub fn save_api_key(key: &str) -> io::Result<()> {
    let dir = config_dir();
    ensure_private_dir(&dir)?;
    let path = credentials_path();
    let clean = key.trim();
    fs::write(&path, format!("TERMINOS_GEMINI_API_KEY={clean}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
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
    fn default_config_has_only_three_models() {
        let cfg = Config::default();
        assert_eq!(cfg.active_model, "gemini-3.5-flash-lite");
        assert_eq!(cfg.access_mode, AccessMode::Ask);
        assert_eq!(cfg.model_limits.len(), 3);
        assert_eq!(cfg.limits_for("gemini-3.5-flash-lite").rpm, 15);
        assert_eq!(cfg.limits_for("gemini-3.8-flash").rpm, 5);
        assert_eq!(cfg.limits_for("gemini-4-hydrogen").rpm, 5);
    }

    #[test]
    fn access_mode_resolution_and_backward_compat() {
        assert_eq!(resolve_access_choice("1"), Some(AccessMode::Ask));
        assert_eq!(resolve_access_choice("ask"), Some(AccessMode::Ask));
        assert_eq!(resolve_access_choice("2"), Some(AccessMode::AutoPilot));
        assert_eq!(
            resolve_access_choice("Auto Pilot"),
            Some(AccessMode::AutoPilot)
        );
        assert_eq!(resolve_access_choice("invalid"), None);

        let legacy = r#"{"active_model":"gemini-3.8-flash","model_limits":{}}"#;
        let parsed: Config = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.access_mode, AccessMode::Ask);
    }
}
