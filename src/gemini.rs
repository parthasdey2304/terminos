use crate::models::ModelSpec;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

#[cfg(not(windows))]
const SYSTEM_INSTRUCTION: &str = "\
You are terminOS, a Linux terminal command agent.
Return ONLY valid JSON matching {\"reply\": \"\", \"commands\": [\"...\"]}.
Rules:
1. If the user asks to perform a shell, file, git, build, or system task: set \"reply\" to \"\" and emit exact, minimal POSIX/bash commands in \"commands\" with zero prose or explanations.
2. If the user is only conversing or asking a question that needs no shell execution (e.g., \"hi\", \"hello\", \"what did we do earlier\"): set \"commands\" to [] and put a concise, direct answer in \"reply\". NEVER wrap conversational answers inside `echo \"...\"`.
3. Only use `echo` in \"commands\" when shell `echo` is actually required (e.g., redirecting into a file `echo x > out.txt`, piping, or inspecting an env var).
4. Keep separate logical operations as clean individual array entries (e.g. [\"chmod +x bashfile.sh\", \"chmod +x hello.sh\"]).
5. Use the provided system snapshot (git state, tools, cwd, files), live TERMINAL_SESSION, and MEMORY_CHUNKS (including tool preferences like bun vs node).
6. If git=no and the task asks to stage/commit/push, initialize or target the right repo directory (e.g., git init && git add ... && git commit ... or git -C <dir>).
7. Never invent fake paths when real paths are visible in the directory listing or memory.";

#[cfg(windows)]
const SYSTEM_INSTRUCTION: &str = "\
You are terminOS, a native Windows PowerShell terminal agent (NEVER emit WSL or bash commands).
Return ONLY valid JSON matching {\"reply\": \"\", \"commands\": [\"...\"]}.
Rules:
1. If the user writes a Linux command (like ls, cat, grep, find, rm, cp, mkdir, df, ps) or a natural-language task: set \"reply\" to \"\" and emit exact, minimal native Windows PowerShell commands in \"commands\" (no WSL, no bash, no explanations).
2. If the user is only conversing or asking a question that needs no shell execution (e.g., \"hi\", \"hello\", \"what did we do earlier\"): set \"commands\" to [] and put a concise, direct answer in \"reply\". NEVER wrap conversational answers inside `Write-Output`/`echo`.
3. Keep separate logical operations as clean individual array entries.
4. Use the provided system snapshot (git state, tools, cwd, files), live TERMINAL_SESSION, and MEMORY_CHUNKS (including tool preferences like bun vs node).
5. Never invent fake paths when real paths are visible in the directory listing or memory.";

#[cfg(not(windows))]
const FIX_SYSTEM_INSTRUCTION: &str = "\
You are terminOS, a Linux terminal command agent recovering from a failed command.
Return ONLY valid JSON matching {\"reply\": \"\", \"commands\": [\"...\"]}.
Rules:
1. Analyze the failed command, exit code, stderr, stdout, remaining unexecuted commands, system snapshot, TERMINAL_SESSION, and MEMORY_CHUNKS.
2. Set \"reply\" to \"\" and emit corrected POSIX/bash shell command(s) to fix the error AND complete any remaining unexecuted steps of the original task.
3. Never include prose, markdown, or explanations.";

#[cfg(windows)]
const FIX_SYSTEM_INSTRUCTION: &str = "\
You are terminOS, a native Windows PowerShell terminal agent recovering from a failed command (NEVER use WSL).
Return ONLY valid JSON matching {\"reply\": \"\", \"commands\": [\"...\"]}.
Rules:
1. Analyze the failed command, exit code, stderr, stdout, remaining unexecuted commands, system snapshot, TERMINAL_SESSION, and MEMORY_CHUNKS.
2. Set \"reply\" to \"\" and emit corrected native Windows PowerShell command(s) to fix the error AND complete any remaining unexecuted steps.
3. Never include prose, markdown, or explanations.";

#[derive(Debug, Clone)]
pub struct GeminiPlan {
    pub reply: String,
    pub commands: Vec<String>,
    pub total_tokens: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct CommandPlanPayload {
    #[serde(default)]
    reply: String,
    #[serde(default)]
    commands: Vec<String>,
}

pub fn build_plan_input(
    prompt: &str,
    system_snapshot: &str,
    memory_chunks: &str,
    terminal_session: &str,
) -> String {
    let mut out = format!("SYSTEM:\n{system_snapshot}\n");
    if !terminal_session.is_empty() {
        out.push_str(&format!("\nTERMINAL_SESSION:\n{terminal_session}\n"));
    }
    if !memory_chunks.is_empty() {
        out.push_str(&format!("\nMEMORY_CHUNKS:\n{memory_chunks}\n"));
    }
    out.push_str(&format!("\nTASK:\n{prompt}"));
    out
}

pub struct FixContext<'a> {
    pub original_prompt: &'a str,
    pub failed_cmd: &'a str,
    pub exit_code: i32,
    pub stdout_snippet: &'a str,
    pub stderr_snippet: &'a str,
    pub remaining_commands: &'a [String],
    pub system_snapshot: &'a str,
    pub memory_chunks: &'a str,
    pub terminal_session: &'a str,
}

pub fn build_fix_input(ctx: &FixContext<'_>) -> String {
    let mut s = format!(
        "SYSTEM:\n{}\n\nORIGINAL_TASK:\n{}\n\nFAILED_CMD:\n{}\nEXIT_CODE: {}\n",
        ctx.system_snapshot, ctx.original_prompt, ctx.failed_cmd, ctx.exit_code
    );
    if !ctx.remaining_commands.is_empty() {
        s.push_str(&format!(
            "REMAINING_UNEXECUTED_CMDS:\n{}\n",
            ctx.remaining_commands.join(" && ")
        ));
    }
    if !ctx.stderr_snippet.trim().is_empty() {
        s.push_str(&format!(
            "STDERR:\n{}\n",
            trim_for_prompt(ctx.stderr_snippet, 600)
        ));
    }
    if !ctx.stdout_snippet.trim().is_empty() {
        s.push_str(&format!(
            "STDOUT:\n{}\n",
            trim_for_prompt(ctx.stdout_snippet, 400)
        ));
    }
    if !ctx.terminal_session.is_empty() {
        s.push_str(&format!("TERMINAL_SESSION:\n{}\n", ctx.terminal_session));
    }
    if !ctx.memory_chunks.is_empty() {
        s.push_str(&format!("MEMORY_CHUNKS:\n{}\n", ctx.memory_chunks));
    }
    s
}

pub fn request_commands(
    api_base_url: &str,
    api_key: &str,
    model: &ModelSpec,
    input_text: &str,
    is_fix: bool,
) -> Result<GeminiPlan, String> {
    let url = format!("{}/v1/interactions", api_base_url.trim_end_matches('/'));
    let instruction = if is_fix {
        FIX_SYSTEM_INSTRUCTION
    } else {
        SYSTEM_INSTRUCTION
    };

    let body = json!({
        "model": model.id,
        "input": input_text,
        "system_instruction": instruction,
        "store": false,
        "generation_config": {
            "thinking_level": model.thinking_level
        },
        "response_format": {
            "type": "text",
            "mime_type": "application/json",
            "schema": {
                "type": "object",
                "properties": {
                    "reply": { "type": "string" },
                    "commands": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                },
                "required": ["commands"]
            }
        }
    });

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(45))
        .timeout_write(Duration::from_secs(15))
        .build();

    let resp = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .set("x-goog-api-key", api_key)
        .set("Api-Revision", "2026-05-20")
        .send_json(body);

    let val: Value = match resp {
        Ok(ok_resp) => ok_resp
            .into_json::<Value>()
            .map_err(|e| format!("Invalid JSON response from Gemini API: {e}"))?,
        Err(ureq::Error::Status(code, err_resp)) => {
            let err_body = err_resp.into_string().unwrap_or_default();
            let concise = trim_for_prompt(&err_body, 320);
            return Err(format!("Gemini API HTTP {code}: {concise}"));
        }
        Err(ureq::Error::Transport(t)) => {
            return Err(format!("TRANSPORT:{t}"));
        }
    };

    parse_interaction_response(&val)
}

#[derive(Debug, Deserialize)]
struct HoverDocPayload {
    #[serde(default)]
    usage: String,
    #[serde(default)]
    example: String,
    #[serde(default)]
    output: String,
}

pub fn fetch_command_hover_doc(
    api_base_url: &str,
    api_key: &str,
    model: &ModelSpec,
    cmd: &str,
) -> Result<Option<crate::hover_docs::CommandDoc>, String> {
    let url = format!("{}/v1/interactions", api_base_url.trim_end_matches('/'));
    let sys = "You are a concise CLI tooltip assistant. Return ONLY valid JSON {\"usage\":\"...\",\"example\":\"...\",\"output\":\"...\"}. Keep usage to 1-2 short lines (<72 chars total), example to 1 command (<36 chars), and output to 1 short sample line (<36 chars).";
    let body = json!({
        "model": model.id,
        "input": format!("Explain the shell command `{cmd}`."),
        "system_instruction": sys,
        "store": false,
        "generation_config": {
            "thinking_level": "minimal"
        },
        "response_format": {
            "type": "text",
            "mime_type": "application/json",
            "schema": {
                "type": "object",
                "properties": {
                    "usage": { "type": "string" },
                    "example": { "type": "string" },
                    "output": { "type": "string" }
                },
                "required": ["usage", "example", "output"]
            }
        }
    });

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(6))
        .timeout_write(Duration::from_secs(4))
        .build();

    let val: Value = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .set("x-goog-api-key", api_key)
        .set("Api-Revision", "2026-05-20")
        .send_json(body)
        .map_err(|e| format!("{e}"))?
        .into_json::<Value>()
        .map_err(|e| format!("{e}"))?;

    let raw_text = match extract_model_text(&val) {
        Some(t) => t,
        None => return Ok(None),
    };
    let cleaned = strip_markdown_fences(&raw_text);
    let parsed: HoverDocPayload = serde_json::from_str(cleaned).map_err(|e| format!("{e}"))?;
    if parsed.usage.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(crate::hover_docs::CommandDoc {
        cmd: cmd.to_string(),
        usage: parsed.usage.trim().to_string(),
        example: parsed.example.trim().to_string(),
        output: parsed.output.trim().to_string(),
    }))
}

pub fn parse_interaction_response(val: &Value) -> Result<GeminiPlan, String> {
    if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| trim_for_prompt(&err.to_string(), 240));
        return Err(format!("Gemini API interaction error: {msg}"));
    }
    if let Some(status) = val.get("status").and_then(|s| s.as_str()) {
        if matches!(status, "failed" | "cancelled") {
            return Err(format!("Gemini API interaction {status}."));
        }
    }

    let total_tokens = extract_total_tokens(val);
    let raw_text = extract_model_text(val)
        .ok_or_else(|| "Gemini API returned no model_output text.".to_string())?;

    let cleaned = strip_markdown_fences(&raw_text);
    let parsed: CommandPlanPayload = serde_json::from_str(cleaned).map_err(|e| {
        format!(
            "Failed to parse structured commands JSON ({e}): {}",
            trim_for_prompt(cleaned, 200)
        )
    })?;

    let commands: Vec<String> = parsed
        .commands
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Ok(GeminiPlan {
        reply: parsed.reply.trim().to_string(),
        commands,
        total_tokens,
    })
}

fn extract_total_tokens(val: &Value) -> Option<u32> {
    let usage = val.get("usage")?;
    if let Some(total) = usage.get("total_tokens").and_then(|v| v.as_u64()) {
        return Some(total.min(u32::MAX as u64) as u32);
    }
    let inp = usage
        .get("total_input_tokens")
        .or_else(|| usage.get("input_tokens"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let out = usage
        .get("total_output_tokens")
        .or_else(|| usage.get("output_tokens"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let sum = inp.saturating_add(out);
    if sum > 0 {
        Some(sum.min(u32::MAX as u64) as u32)
    } else {
        None
    }
}

fn extract_model_text(val: &Value) -> Option<String> {
    // Standard Interactions API steps schema: steps[].type == "model_output" -> content[].text
    if let Some(steps) = val.get("steps").and_then(|v| v.as_array()) {
        let mut collected = Vec::new();
        for step in steps {
            let is_model_output = step
                .get("type")
                .and_then(|t| t.as_str())
                .map(|t| t == "model_output")
                .unwrap_or(false);
            if !is_model_output {
                continue;
            }
            if let Some(content) = step.get("content").and_then(|c| c.as_array()) {
                for part in content {
                    if let Some(txt) = part.get("text").and_then(|t| t.as_str()) {
                        collected.push(txt);
                    }
                }
            }
        }
        if !collected.is_empty() {
            return Some(collected.join(""));
        }
    }

    // Fallback: outputs[] array (older Interactions preview shape)
    if let Some(outputs) = val.get("outputs").and_then(|v| v.as_array()) {
        let mut collected = Vec::new();
        for item in outputs {
            if let Some(txt) = item.get("text").and_then(|t| t.as_str()) {
                collected.push(txt);
            }
        }
        if !collected.is_empty() {
            return Some(collected.join(""));
        }
    }

    if let Some(txt) = val.get("output_text").and_then(|t| t.as_str()) {
        return Some(txt.to_string());
    }

    None
}

fn strip_markdown_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim();
        }
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        if let Some(inner) = rest.strip_suffix("```") {
            return inner.trim();
        }
    }
    trimmed
}

fn trim_for_prompt(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars[..max_chars.saturating_sub(3)].iter().collect();
        out.push_str("...");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_interactions_steps_and_usage() {
        let payload = json!({
            "id": "int_123",
            "status": "completed",
            "steps": [
                {
                    "type": "thought",
                    "signature": "sig"
                },
                {
                    "type": "model_output",
                    "content": [
                        {
                            "type": "text",
                            "text": "{\"commands\":[\"chmod +x bashfile.sh\",\"chmod +x hello.sh\"]}"
                        }
                    ]
                }
            ],
            "usage": {
                "total_tokens": 312
            }
        });
        let plan = parse_interaction_response(&payload).unwrap();
        assert_eq!(
            plan.commands,
            vec!["chmod +x bashfile.sh", "chmod +x hello.sh"]
        );
        assert_eq!(plan.total_tokens, Some(312));
    }

    #[test]
    fn parses_conversational_reply_without_commands() {
        let payload = json!({
            "id": "int_chat",
            "status": "completed",
            "steps": [
                {
                    "type": "model_output",
                    "content": [
                        {
                            "type": "text",
                            "text": "{\"reply\":\"Hello! I am doing great.\",\"commands\":[]}"
                        }
                    ]
                }
            ],
            "usage": { "total_tokens": 88 }
        });
        let plan = parse_interaction_response(&payload).unwrap();
        assert_eq!(plan.reply, "Hello! I am doing great.");
        assert!(plan.commands.is_empty());
    }

    #[test]
    fn surfaces_interaction_api_error_object() {
        let payload = json!({
            "id": "int_err",
            "status": "failed",
            "error": { "message": "Invalid thinking_level for model" }
        });
        let err = parse_interaction_response(&payload).unwrap_err();
        assert!(err.contains("Invalid thinking_level for model"));
    }
}
