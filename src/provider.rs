use crate::models::{ProviderKind, ResolvedModel};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
    pub thought_signature: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub tool_call_id: Option<String>,
    pub tool_name: Option<String>,
}

impl ChatMessage {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: ChatRole::User,
            text: text.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        }
    }

    pub fn assistant(text: impl Into<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: ChatRole::Assistant,
            text: text.into(),
            tool_calls,
            tool_call_id: None,
            tool_name: None,
        }
    }

    pub fn tool_result(
        call_id: impl Into<String>,
        tool_name: impl Into<String>,
        output: impl Into<String>,
    ) -> Self {
        Self {
            role: ChatRole::Tool,
            text: output.into(),
            tool_calls: Vec::new(),
            tool_call_id: Some(call_id.into()),
            tool_name: Some(tool_name.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProviderTurnResult {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    pub total_tokens: Option<u32>,
    #[allow(dead_code)]
    pub stop_reason: String,
}

pub fn request_agent_turn(
    model: &ResolvedModel,
    base_url: &str,
    api_key: Option<&str>,
    system_prompt: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
) -> Result<ProviderTurnResult, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout_read(Duration::from_secs(90))
        .timeout_write(Duration::from_secs(20))
        .build();

    match model.provider {
        ProviderKind::Gemini => {
            let key = api_key.ok_or_else(|| {
                format!(
                    "API key not set for provider '{}'. Run /connect {}",
                    model.provider_id, model.provider_id
                )
            })?;
            let url = format!(
                "{}/v1beta/models/{}:generateContent",
                base_url.trim_end_matches('/'),
                model.id
            );
            let body = build_gemini_body(model, system_prompt, messages, tools);
            let resp = agent
                .post(&url)
                .set("Content-Type", "application/json")
                .set("x-goog-api-key", key)
                .send_json(body);
            let val = read_json_response(resp, "Gemini")?;
            parse_gemini_response(&val)
        }
        ProviderKind::Anthropic => {
            let key = api_key.ok_or_else(|| {
                format!(
                    "API key not set for provider '{}'. Run /connect {}",
                    model.provider_id, model.provider_id
                )
            })?;
            let base = base_url.trim_end_matches('/');
            let url = if base.ends_with("/v1") {
                format!("{base}/messages")
            } else {
                format!("{base}/v1/messages")
            };
            let body = build_anthropic_body(model, system_prompt, messages, tools);
            let resp = agent
                .post(&url)
                .set("Content-Type", "application/json")
                .set("x-api-key", key)
                .set("anthropic-version", "2023-06-01")
                .send_json(body);
            let val = read_json_response(resp, "Anthropic")?;
            parse_anthropic_response(&val)
        }
        ProviderKind::OpenAi | ProviderKind::OpenAiCompatible => {
            let base = base_url.trim_end_matches('/');
            let url = if base.ends_with("/chat/completions") {
                base.to_string()
            } else {
                format!("{base}/chat/completions")
            };
            let body = build_openai_body(model, system_prompt, messages, tools);
            let mut req = agent.post(&url).set("Content-Type", "application/json");
            if let Some(key) = api_key.filter(|k| !k.trim().is_empty()) {
                req = req.set("Authorization", &format!("Bearer {key}"));
            } else if model.provider == ProviderKind::OpenAi {
                return Err(format!(
                    "API key not set for provider '{}'. Run /connect {}",
                    model.provider_id, model.provider_id
                ));
            }
            let resp = req.send_json(body);
            let val = read_json_response(resp, model.provider.display_name())?;
            parse_openai_response(&val)
        }
    }
}

fn read_json_response(
    resp: Result<ureq::Response, ureq::Error>,
    provider_label: &str,
) -> Result<Value, String> {
    match resp {
        Ok(ok) => ok
            .into_json::<Value>()
            .map_err(|e| format!("Invalid JSON response from {provider_label}: {e}")),
        Err(ureq::Error::Status(code, err_resp)) => {
            let err_body = err_resp.into_string().unwrap_or_default();
            let concise: String = err_body.chars().take(360).collect();
            Err(format!("{provider_label} API HTTP {code}: {concise}"))
        }
        Err(ureq::Error::Transport(t)) => Err(format!("TRANSPORT:{t}")),
    }
}

pub fn build_gemini_body(
    model: &ResolvedModel,
    system_prompt: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
) -> Value {
    let mut contents = Vec::new();
    for msg in messages {
        match msg.role {
            ChatRole::User => {
                contents.push(json!({
                    "role": "user",
                    "parts": [{ "text": msg.text }]
                }));
            }
            ChatRole::Assistant => {
                let mut parts = Vec::new();
                if !msg.text.trim().is_empty() {
                    parts.push(json!({ "text": msg.text }));
                }
                for tc in &msg.tool_calls {
                    let mut part = json!({
                        "functionCall": {
                            "name": tc.name,
                            "args": tc.arguments
                        }
                    });
                    if let Some(ref sig) = tc.thought_signature {
                        part["thoughtSignature"] = json!(sig);
                    }
                    parts.push(part);
                }
                if !parts.is_empty() {
                    contents.push(json!({ "role": "model", "parts": parts }));
                }
            }
            ChatRole::Tool => {
                let name = msg.tool_name.as_deref().unwrap_or("tool");
                contents.push(json!({
                    "role": "user",
                    "parts": [{
                        "functionResponse": {
                            "name": name,
                            "response": { "output": msg.text }
                        }
                    }]
                }));
            }
        }
    }

    let mut body = json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": contents,
        "generationConfig": {
            "temperature": 0.2
        }
    });

    if !model.thinking_level.is_empty() && model.id.starts_with("gemini-3") {
        body["generationConfig"]["thinkingConfig"] = json!({
            "thinkingLevel": model.thinking_level
        });
    }

    if !tools.is_empty() {
        let decls: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters
                })
            })
            .collect();
        body["tools"] = json!([{ "functionDeclarations": decls }]);
    }
    body
}

pub fn parse_gemini_response(val: &Value) -> Result<ProviderTurnResult, String> {
    if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Gemini API error");
        return Err(format!("Gemini error: {msg}"));
    }

    let total_tokens = val
        .get("usageMetadata")
        .and_then(|u| u.get("totalTokenCount"))
        .and_then(|t| t.as_u64())
        .map(|t| t.min(u32::MAX as u64) as u32);

    let candidate = val
        .get("candidates")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .ok_or_else(|| "Gemini response missing candidates".to_string())?;

    let stop_reason = candidate
        .get("finishReason")
        .and_then(|r| r.as_str())
        .unwrap_or("STOP")
        .to_string();

    let mut text_parts = Vec::new();
    let mut tool_calls = Vec::new();
    if let Some(parts) = candidate
        .get("content")
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
    {
        for (idx, part) in parts.iter().enumerate() {
            if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
                text_parts.push(t);
            }
            if let Some(fc) = part.get("functionCall") {
                if let Some(name) = fc.get("name").and_then(|n| n.as_str()) {
                    let args = fc.get("args").cloned().unwrap_or_else(|| json!({}));
                    let thought_signature = part
                        .get("thoughtSignature")
                        .or_else(|| part.get("thought_signature"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    tool_calls.push(ToolCall {
                        id: format!("gem_call_{idx}"),
                        name: name.to_string(),
                        arguments: args,
                        thought_signature,
                    });
                }
            }
        }
    }

    Ok(ProviderTurnResult {
        text: text_parts.join(""),
        tool_calls,
        total_tokens,
        stop_reason,
    })
}

pub fn build_anthropic_body(
    model: &ResolvedModel,
    system_prompt: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
) -> Value {
    let mut msgs = Vec::new();
    for msg in messages {
        match msg.role {
            ChatRole::User => {
                msgs.push(json!({
                    "role": "user",
                    "content": [{ "type": "text", "text": msg.text }]
                }));
            }
            ChatRole::Assistant => {
                let mut blocks = Vec::new();
                if !msg.text.trim().is_empty() {
                    blocks.push(json!({ "type": "text", "text": msg.text }));
                }
                for tc in &msg.tool_calls {
                    blocks.push(json!({
                        "type": "tool_use",
                        "id": tc.id,
                        "name": tc.name,
                        "input": tc.arguments
                    }));
                }
                if !blocks.is_empty() {
                    msgs.push(json!({ "role": "assistant", "content": blocks }));
                }
            }
            ChatRole::Tool => {
                let cid = msg.tool_call_id.as_deref().unwrap_or("tool_call");
                msgs.push(json!({
                    "role": "user",
                    "content": [{
                        "type": "tool_result",
                        "tool_use_id": cid,
                        "content": msg.text
                    }]
                }));
            }
        }
    }

    let mut body = json!({
        "model": model.id,
        "max_tokens": 4096,
        "system": system_prompt,
        "messages": msgs
    });

    if !tools.is_empty() {
        let mapped: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.parameters
                })
            })
            .collect();
        body["tools"] = json!(mapped);
    }
    body
}

pub fn parse_anthropic_response(val: &Value) -> Result<ProviderTurnResult, String> {
    if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Anthropic API error");
        return Err(format!("Anthropic error: {msg}"));
    }

    let total_tokens = val.get("usage").and_then(|u| {
        let inp = u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let out = u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let sum = inp.saturating_add(out);
        if sum > 0 {
            Some(sum.min(u32::MAX as u64) as u32)
        } else {
            None
        }
    });

    let stop_reason = val
        .get("stop_reason")
        .and_then(|r| r.as_str())
        .unwrap_or("end_turn")
        .to_string();

    let mut text_parts = Vec::new();
    let mut tool_calls = Vec::new();
    if let Some(blocks) = val.get("content").and_then(|c| c.as_array()) {
        for block in blocks {
            match block.get("type").and_then(|t| t.as_str()) {
                Some("text") => {
                    if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                        text_parts.push(t);
                    }
                }
                Some("tool_use") => {
                    if let Some(name) = block.get("name").and_then(|n| n.as_str()) {
                        let id = block
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("toolu")
                            .to_string();
                        let input = block.get("input").cloned().unwrap_or_else(|| json!({}));
                        tool_calls.push(ToolCall {
                            id,
                            name: name.to_string(),
                            arguments: input,
                            thought_signature: None,
                        });
                    }
                }
                _ => {}
            }
        }
    }

    Ok(ProviderTurnResult {
        text: text_parts.join(""),
        tool_calls,
        total_tokens,
        stop_reason,
    })
}

pub fn build_openai_body(
    model: &ResolvedModel,
    system_prompt: &str,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
) -> Value {
    let mut msgs = vec![json!({
        "role": "system",
        "content": system_prompt
    })];

    for msg in messages {
        match msg.role {
            ChatRole::User => {
                msgs.push(json!({
                    "role": "user",
                    "content": msg.text
                }));
            }
            ChatRole::Assistant => {
                let mut m = json!({
                    "role": "assistant",
                    "content": if msg.text.is_empty() { Value::Null } else { json!(msg.text) }
                });
                if !msg.tool_calls.is_empty() {
                    let tcs: Vec<Value> = msg
                        .tool_calls
                        .iter()
                        .map(|tc| {
                            json!({
                                "id": tc.id,
                                "type": "function",
                                "function": {
                                    "name": tc.name,
                                    "arguments": tc.arguments.to_string()
                                }
                            })
                        })
                        .collect();
                    m["tool_calls"] = json!(tcs);
                }
                msgs.push(m);
            }
            ChatRole::Tool => {
                let cid = msg.tool_call_id.as_deref().unwrap_or("call_0");
                msgs.push(json!({
                    "role": "tool",
                    "tool_call_id": cid,
                    "content": msg.text
                }));
            }
        }
    }

    let mut body = json!({
        "model": model.id,
        "messages": msgs
    });

    if !tools.is_empty() {
        let mapped: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters
                    }
                })
            })
            .collect();
        body["tools"] = json!(mapped);
    }
    body
}

pub fn parse_openai_response(val: &Value) -> Result<ProviderTurnResult, String> {
    if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("OpenAI API error");
        return Err(format!("OpenAI error: {msg}"));
    }

    let total_tokens = val
        .get("usage")
        .and_then(|u| u.get("total_tokens"))
        .and_then(|t| t.as_u64())
        .map(|t| t.min(u32::MAX as u64) as u32);

    let choice = val
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .ok_or_else(|| "OpenAI response missing choices".to_string())?;

    let stop_reason = choice
        .get("finish_reason")
        .and_then(|r| r.as_str())
        .unwrap_or("stop")
        .to_string();

    let message = choice
        .get("message")
        .ok_or_else(|| "OpenAI response missing message".to_string())?;

    let text = message
        .get("content")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();

    let mut tool_calls = Vec::new();
    if let Some(tcs) = message.get("tool_calls").and_then(|t| t.as_array()) {
        for (idx, tc) in tcs.iter().enumerate() {
            let id = tc
                .get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("oai_call_{idx}"));
            if let Some(func) = tc.get("function") {
                if let Some(name) = func.get("name").and_then(|n| n.as_str()) {
                    let args = match func.get("arguments") {
                        Some(Value::String(s)) => {
                            serde_json::from_str::<Value>(s).unwrap_or_else(|_| json!({ "raw": s }))
                        }
                        Some(other) => other.clone(),
                        None => json!({}),
                    };
                    tool_calls.push(ToolCall {
                        id,
                        name: name.to_string(),
                        arguments: args,
                        thought_signature: None,
                    });
                }
            }
        }
    }

    Ok(ProviderTurnResult {
        text,
        tool_calls,
        total_tokens,
        stop_reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gemini_tool_call_and_usage() {
        let raw = json!({
            "candidates": [{
                "finishReason": "STOP",
                "content": {
                    "parts": [
                        { "text": "Inspecting file..." },
                        {
                            "functionCall": { "name": "read_file", "args": { "path": "Cargo.toml" } },
                            "thoughtSignature": "sig_abc_123"
                        }
                    ]
                }
            }],
            "usageMetadata": { "totalTokenCount": 420 }
        });
        let res = parse_gemini_response(&raw).unwrap();
        assert_eq!(res.text, "Inspecting file...");
        assert_eq!(res.tool_calls.len(), 1);
        assert_eq!(res.tool_calls[0].name, "read_file");
        assert_eq!(res.tool_calls[0].arguments["path"], "Cargo.toml");
        assert_eq!(
            res.tool_calls[0].thought_signature.as_deref(),
            Some("sig_abc_123")
        );
        assert_eq!(res.total_tokens, Some(420));

        // Verify thoughtSignature is preserved when sending assistant turn back to Gemini
        let model = crate::models::ResolvedModel::from(&crate::models::ALLOWED_MODELS[0]);
        let msgs = vec![
            ChatMessage::user("check Cargo.toml"),
            ChatMessage::assistant("", res.tool_calls.clone()),
        ];
        let body = build_gemini_body(&model, "sys", &msgs, &[]);
        assert_eq!(
            body["contents"][1]["parts"][0]["thoughtSignature"],
            "sig_abc_123"
        );
    }

    #[test]
    fn parses_anthropic_tool_use_and_usage() {
        let raw = json!({
            "stop_reason": "tool_use",
            "content": [
                { "type": "text", "text": "Checking Cargo.toml" },
                {
                    "type": "tool_use",
                    "id": "toolu_01",
                    "name": "glob",
                    "input": { "pattern": "src/*.rs" }
                }
            ],
            "usage": { "input_tokens": 120, "output_tokens": 35 }
        });
        let res = parse_anthropic_response(&raw).unwrap();
        assert_eq!(res.text, "Checking Cargo.toml");
        assert_eq!(res.tool_calls.len(), 1);
        assert_eq!(res.tool_calls[0].id, "toolu_01");
        assert_eq!(res.tool_calls[0].name, "glob");
        assert_eq!(res.total_tokens, Some(155));
    }

    #[test]
    fn parses_openai_tool_calls_with_string_arguments() {
        let raw = json!({
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "content": null,
                    "tool_calls": [{
                        "id": "call_abc",
                        "type": "function",
                        "function": {
                            "name": "grep",
                            "arguments": "{\"pattern\":\"fn main\"}"
                        }
                    }]
                }
            }],
            "usage": { "total_tokens": 210 }
        });
        let res = parse_openai_response(&raw).unwrap();
        assert!(res.text.is_empty());
        assert_eq!(res.tool_calls.len(), 1);
        assert_eq!(res.tool_calls[0].id, "call_abc");
        assert_eq!(res.tool_calls[0].arguments["pattern"], "fn main");
        assert_eq!(res.total_tokens, Some(210));
    }
}
