#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub default_rpm: u32,
    pub default_tpm: u32,
    pub thinking_level: &'static str,
}

pub const DEFAULT_MODEL_ID: &str = "gemini-3.5-flash-lite";

pub const ALLOWED_MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "gemini-3.5-flash-lite",
        display_name: "Gemini 3.5 Flash lite",
        default_rpm: 15,
        default_tpm: 250_000,
        thinking_level: "minimal",
    },
    ModelSpec {
        id: "gemini-3.8-flash",
        display_name: "Gemini 3.8 Flash",
        default_rpm: 5,
        default_tpm: 250_000,
        thinking_level: "low",
    },
    ModelSpec {
        id: "gemini-4-hydrogen",
        display_name: "Gemini 4 Hydrogen",
        default_rpm: 5,
        default_tpm: 250_000,
        thinking_level: "low",
    },
];

pub fn find_model_by_id(id: &str) -> Option<&'static ModelSpec> {
    let trimmed = id.trim();
    ALLOWED_MODELS
        .iter()
        .find(|m| m.id.eq_ignore_ascii_case(trimmed))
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
        _ => ALLOWED_MODELS.iter().find(|m| {
            m.id.eq_ignore_ascii_case(&norm)
                || m.id.eq_ignore_ascii_case(&hyphenated)
                || m.display_name.eq_ignore_ascii_case(&norm)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_three_allowed_models_with_expected_limits() {
        assert_eq!(ALLOWED_MODELS.len(), 3);
        assert_eq!(ALLOWED_MODELS[0].id, "gemini-3.5-flash-lite");
        assert_eq!(ALLOWED_MODELS[0].default_rpm, 15);
        assert_eq!(ALLOWED_MODELS[0].default_tpm, 250_000);
        assert_eq!(ALLOWED_MODELS[0].thinking_level, "minimal");

        assert_eq!(ALLOWED_MODELS[1].id, "gemini-3.8-flash");
        assert_eq!(ALLOWED_MODELS[1].default_rpm, 5);
        assert_eq!(ALLOWED_MODELS[1].default_tpm, 250_000);
        assert_eq!(ALLOWED_MODELS[1].thinking_level, "low");

        assert_eq!(ALLOWED_MODELS[2].id, "gemini-4-hydrogen");
        assert_eq!(ALLOWED_MODELS[2].default_rpm, 5);
        assert_eq!(ALLOWED_MODELS[2].default_tpm, 250_000);
        assert_eq!(ALLOWED_MODELS[2].thinking_level, "low");
    }

    #[test]
    fn resolves_by_number_name_and_id() {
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
            resolve_model_choice("Gemini 3.5 Flash-Lite").unwrap().id,
            "gemini-3.5-flash-lite"
        );
        assert_eq!(
            resolve_model_choice("4 hydrogen").unwrap().id,
            "gemini-4-hydrogen"
        );
        assert!(resolve_model_choice("gpt-4").is_none());
    }
}
