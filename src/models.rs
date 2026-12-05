use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    #[default]
    Gemini,
    Anthropic,
    OpenAi,
    OpenAiCompatible,
}

impl ProviderKind {
    pub fn display_name(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "Google Gemini",
            ProviderKind::Anthropic => "Anthropic Claude",
            ProviderKind::OpenAi => "OpenAI",
            ProviderKind::OpenAiCompatible => "OpenAI-Compatible",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "https://generativelanguage.googleapis.com",
            ProviderKind::Anthropic => "https://api.anthropic.com",
            ProviderKind::OpenAi => "https://api.openai.com/v1",
            ProviderKind::OpenAiCompatible => "https://openrouter.ai/api/v1",
        }
    }

    pub fn from_str_loose(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "gemini" | "google" | "google-gemini" => Some(ProviderKind::Gemini),
            "anthropic" | "claude" => Some(ProviderKind::Anthropic),
            "openai" | "gpt" => Some(ProviderKind::OpenAi),
            "openai_compatible" | "openai-compatible" | "openrouter" | "ollama" | "custom"
            | "groq" | "vllm" => Some(ProviderKind::OpenAiCompatible),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelSpec {
    pub provider: ProviderKind,
    pub provider_id: &'static str,
    pub id: &'static str,
    pub display_name: &'static str,
    pub default_rpm: u32,
    pub default_tpm: u32,
    pub thinking_level: &'static str,
    pub default_base_url: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomModelEntry {
    pub provider: ProviderKind,
    pub provider_id: String,
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default = "default_custom_rpm")]
    pub rpm: u32,
    #[serde(default = "default_custom_tpm")]
    pub tpm: u32,
    #[serde(default = "default_thinking_level")]
    pub thinking_level: String,
}

fn default_custom_rpm() -> u32 {
    30
}

fn default_custom_tpm() -> u32 {
    300_000
}

fn default_thinking_level() -> String {
    "low".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedModel {
    pub provider: ProviderKind,
    pub provider_id: String,
    pub id: String,
    pub display_name: String,
    pub base_url: String,
    pub default_rpm: u32,
    pub default_tpm: u32,
    pub thinking_level: String,
    pub is_custom: bool,
}

impl From<&ModelSpec> for ResolvedModel {
    fn from(spec: &ModelSpec) -> Self {
        Self {
            provider: spec.provider,
            provider_id: spec.provider_id.to_string(),
            id: spec.id.to_string(),
            display_name: spec.display_name.to_string(),
            base_url: spec
                .default_base_url
                .unwrap_or_else(|| spec.provider.default_base_url())
                .to_string(),
            default_rpm: spec.default_rpm,
            default_tpm: spec.default_tpm,
            thinking_level: spec.thinking_level.to_string(),
            is_custom: false,
        }
    }
}

impl From<&CustomModelEntry> for ResolvedModel {
    fn from(entry: &CustomModelEntry) -> Self {
        Self {
            provider: entry.provider,
            provider_id: entry.provider_id.clone(),
            id: entry.id.clone(),
            display_name: entry.display_name.clone(),
            base_url: entry
                .base_url
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| entry.provider.default_base_url())
                .trim_end_matches('/')
                .to_string(),
            default_rpm: entry.rpm.max(1),
            default_tpm: entry.tpm.max(1_000),
            thinking_level: entry.thinking_level.clone(),
            is_custom: true,
        }
    }
}

pub const DEFAULT_MODEL_ID: &str = "gemini-3.5-flash-lite";

pub const ALLOWED_MODELS: &[ModelSpec] = &[
    ModelSpec {
        provider: ProviderKind::Gemini,
        provider_id: "gemini",
        id: "gemini-3.5-flash-lite",
        display_name: "Gemini 3.5 Flash lite",
        default_rpm: 15,
        default_tpm: 250_000,
        thinking_level: "minimal",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Gemini,
        provider_id: "gemini",
        id: "gemini-3.8-flash",
        display_name: "Gemini 3.8 Flash",
        default_rpm: 5,
        default_tpm: 250_000,
        thinking_level: "low",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Gemini,
        provider_id: "gemini",
        id: "gemini-4-hydrogen",
        display_name: "Gemini 4 Hydrogen",
        default_rpm: 5,
        default_tpm: 250_000,
        thinking_level: "low",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Gemini,
        provider_id: "gemini",
        id: "gemini-2.5-flash",
        display_name: "Gemini 2.5 Flash",
        default_rpm: 10,
        default_tpm: 250_000,
        thinking_level: "low",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Gemini,
        provider_id: "gemini",
        id: "gemini-2.5-pro",
        display_name: "Gemini 2.5 Pro",
        default_rpm: 5,
        default_tpm: 250_000,
        thinking_level: "medium",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Anthropic,
        provider_id: "anthropic",
        id: "claude-sonnet-4-20250514",
        display_name: "Claude Sonnet 4",
        default_rpm: 50,
        default_tpm: 400_000,
        thinking_level: "medium",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Anthropic,
        provider_id: "anthropic",
        id: "claude-opus-4-20250514",
        display_name: "Claude Opus 4",
        default_rpm: 20,
        default_tpm: 400_000,
        thinking_level: "high",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::Anthropic,
        provider_id: "anthropic",
        id: "claude-3-5-haiku-20241022",
        display_name: "Claude 3.5 Haiku",
        default_rpm: 60,
        default_tpm: 400_000,
        thinking_level: "minimal",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::OpenAi,
        provider_id: "openai",
        id: "gpt-4o",
        display_name: "GPT-4o",
        default_rpm: 60,
        default_tpm: 500_000,
        thinking_level: "medium",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::OpenAi,
        provider_id: "openai",
        id: "gpt-4.1",
        display_name: "GPT-4.1",
        default_rpm: 60,
        default_tpm: 500_000,
        thinking_level: "medium",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::OpenAi,
        provider_id: "openai",
        id: "o3-mini",
        display_name: "OpenAI o3-mini",
        default_rpm: 30,
        default_tpm: 300_000,
        thinking_level: "medium",
        default_base_url: None,
    },
    ModelSpec {
        provider: ProviderKind::OpenAiCompatible,
        provider_id: "openrouter",
        id: "anthropic/claude-sonnet-4",
        display_name: "OpenRouter Claude Sonnet 4",
        default_rpm: 40,
        default_tpm: 400_000,
        thinking_level: "medium",
        default_base_url: Some("https://openrouter.ai/api/v1"),
    },
    ModelSpec {
        provider: ProviderKind::OpenAiCompatible,
        provider_id: "ollama",
        id: "qwen2.5-coder:14b",
        display_name: "Ollama Qwen 2.5 Coder 14B",
        default_rpm: 120,
        default_tpm: 1_000_000,
        thinking_level: "low",
        default_base_url: Some("http://localhost:11434/v1"),
    },
];

pub fn find_model_by_id(id: &str) -> Option<&'static ModelSpec> {
    let trimmed = id.trim();
    ALLOWED_MODELS
        .iter()
        .find(|m| m.id.eq_ignore_ascii_case(trimmed))
}

pub fn list_all_models(custom: &[CustomModelEntry]) -> Vec<ResolvedModel> {
    let mut out: Vec<ResolvedModel> = ALLOWED_MODELS.iter().map(ResolvedModel::from).collect();
    for entry in custom {
        if !out
            .iter()
            .any(|m| m.id.eq_ignore_ascii_case(&entry.id) && m.provider_id == entry.provider_id)
        {
            out.push(ResolvedModel::from(entry));
        }
    }
    out
}

pub fn find_resolved_model(id: &str, custom: &[CustomModelEntry]) -> Option<ResolvedModel> {
    let trimmed = id.trim();
    if let Some(entry) = custom.iter().find(|m| {
        m.id.eq_ignore_ascii_case(trimmed) || m.display_name.eq_ignore_ascii_case(trimmed)
    }) {
        return Some(ResolvedModel::from(entry));
    }
    find_model_by_id(trimmed).map(ResolvedModel::from)
}

pub fn resolve_model_choice(input: &str) -> Option<&'static ModelSpec> {
    let norm = input.trim().to_ascii_lowercase();
    if norm.is_empty() {
        return None;
    }
    let hyphenated = norm.split_whitespace().collect::<Vec<_>>().join("-");
    match hyphenated.as_str() {
        "1" | "3.5" | "3.5-flash-lite" | "lite" | "flash-lite" | "gemini-3.5-flash-lite" => {
            Some(&ALLOWED_MODELS[0])
        }
        "2" | "3.8" | "3.8-flash" | "flash" | "gemini-3.8-flash" => Some(&ALLOWED_MODELS[1]),
        "3" | "4" | "4-hydrogen" | "hydrogen" | "gemini-4-hydrogen" => Some(&ALLOWED_MODELS[2]),
        "sonnet" | "claude-sonnet" => find_model_by_id("claude-sonnet-4-20250514"),
        "opus" | "claude-opus" => find_model_by_id("claude-opus-4-20250514"),
        "haiku" | "claude-haiku" => find_model_by_id("claude-3-5-haiku-20241022"),
        _ => ALLOWED_MODELS.iter().find(|m| {
            m.id.eq_ignore_ascii_case(&norm)
                || m.id.eq_ignore_ascii_case(&hyphenated)
                || m.display_name.eq_ignore_ascii_case(&norm)
        }),
    }
}

pub fn resolve_model_choice_with_custom(
    input: &str,
    custom: &[CustomModelEntry],
) -> Option<ResolvedModel> {
    let norm = input.trim();
    if norm.is_empty() {
        return None;
    }
    let all = list_all_models(custom);
    if let Ok(idx) = norm.parse::<usize>() {
        if idx >= 1 && idx <= all.len() {
            return Some(all[idx - 1].clone());
        }
    }
    if let Some(spec) = resolve_model_choice(norm) {
        return Some(ResolvedModel::from(spec));
    }
    all.into_iter().find(|m| {
        m.id.eq_ignore_ascii_case(norm)
            || m.display_name.eq_ignore_ascii_case(norm)
            || format!("{}:{}", m.provider_id, m.id).eq_ignore_ascii_case(norm)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_models_include_gemini_anthropic_openai_and_compat() {
        assert!(ALLOWED_MODELS.len() >= 10);
        assert_eq!(ALLOWED_MODELS[0].id, "gemini-3.5-flash-lite");
        assert_eq!(ALLOWED_MODELS[0].default_rpm, 15);
        assert_eq!(ALLOWED_MODELS[0].default_tpm, 250_000);
        assert_eq!(ALLOWED_MODELS[0].thinking_level, "minimal");

        assert!(ALLOWED_MODELS
            .iter()
            .any(|m| m.provider == ProviderKind::Anthropic));
        assert!(ALLOWED_MODELS
            .iter()
            .any(|m| m.provider == ProviderKind::OpenAi));
        assert!(ALLOWED_MODELS
            .iter()
            .any(|m| m.provider == ProviderKind::OpenAiCompatible));
    }

    #[test]
    fn resolves_by_number_name_alias_and_custom() {
        assert_eq!(
            resolve_model_choice("1").unwrap().id,
            "gemini-3.5-flash-lite"
        );
        assert_eq!(
            resolve_model_choice("Gemini 3.8 Flash").unwrap().id,
            "gemini-3.8-flash"
        );
        assert_eq!(
            resolve_model_choice("hydrogen").unwrap().id,
            "gemini-4-hydrogen"
        );
        assert_eq!(
            resolve_model_choice("sonnet").unwrap().provider,
            ProviderKind::Anthropic
        );
        assert_eq!(resolve_model_choice("gpt-4o").unwrap().id, "gpt-4o");

        let custom = vec![CustomModelEntry {
            provider: ProviderKind::OpenAiCompatible,
            provider_id: "deepseek".to_string(),
            id: "deepseek-reasoner".to_string(),
            display_name: "DeepSeek Reasoner".to_string(),
            base_url: Some("https://api.deepseek.com/v1".to_string()),
            rpm: 30,
            tpm: 200_000,
            thinking_level: "high".to_string(),
        }];
        let resolved = resolve_model_choice_with_custom("deepseek-reasoner", &custom).unwrap();
        assert_eq!(resolved.provider_id, "deepseek");
        assert_eq!(resolved.base_url, "https://api.deepseek.com/v1");
    }
}
