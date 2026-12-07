use crate::config::{load_provider_api_key, AgentMode, Config, RateLimitConfig};
use crate::context::{build_system_snapshot, redact_secrets};
use crate::memory::MemoryStore;
use crate::models::{ProviderKind, ResolvedModel};
use crate::provider::{request_agent_turn, ChatMessage, ChatRole, ToolSpec};
use crate::rate_limit::{
    estimate_tokens, finalize_tokens, reserve_slot_with_observer, rollback_reservation,
    RateSlotStatus,
};
use crate::tools::{
    builtin_tool_specs, execute_builtin_tool, AgentProgress, TodoItem, ToolOutcome,
};
use serde_json::Value;
use std::path::PathBuf;

const DEFAULT_MAX_TURNS: usize = 24;
const DEFAULT_MAX_HISTORY_CHARS: usize = 28_000;

#[derive(Debug, Clone)]
pub enum AgentEvent<'a> {
    Phase {
        #[allow(dead_code)]
        phase: &'a str,
        #[allow(dead_code)]
        detail: &'a str,
    },
    Todos(&'a [TodoItem]),
    ToolStart {
        name: &'a str,
        summary: &'a str,
    },
    ToolEnd {
        name: &'a str,
        outcome: &'a ToolOutcome,
    },
    AssistantReply {
        text: &'a str,
    },
    Warning {
        text: &'a str,
    },
    RateLimitWait {
        rpm_used: u32,
        rpm_limit: u32,
        wait_secs: u64,
    },
    RateLimitCleared {
        rpm_used: u32,
        rpm_limit: u32,
    },
}

pub trait AgentObserver {
    fn on_event(&mut self, event: AgentEvent<'_>, progress: &AgentProgress);
    fn take_followups(&mut self) -> Vec<String> {
        Vec::new()
    }
}

pub struct AgentSession {
    pub id: String,
    pub messages: Vec<ChatMessage>,
    pub progress: AgentProgress,
    pub max_turns: usize,
    pub max_history_chars: usize,
}

impl Default for AgentSession {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentSession {
    pub fn new() -> Self {
        Self {
            id: crate::session::new_session_id(),
            messages: Vec::new(),
            progress: AgentProgress::default(),
            max_turns: DEFAULT_MAX_TURNS,
            max_history_chars: DEFAULT_MAX_HISTORY_CHARS,
        }
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.id = crate::session::new_session_id();
        self.messages.clear();
        self.progress = AgentProgress::default();
    }

    pub fn compact_if_needed(&mut self) -> bool {
        let total_chars: usize = self.messages.iter().map(|m| m.text.len()).sum();
        if total_chars <= self.max_history_chars || self.messages.len() <= 6 {
            return false;
        }
        let keep_tail = 6usize.min(self.messages.len());
        let split_at = self.messages.len().saturating_sub(keep_tail);
        let mut summary = String::from("Compacted earlier conversation summary:\n");
        for m in &self.messages[..split_at] {
            if matches!(m.role, ChatRole::User | ChatRole::Assistant) && !m.text.trim().is_empty() {
                let role_lbl = match m.role {
                    ChatRole::User => "User",
                    ChatRole::Assistant => "Assistant",
                    _ => "Note",
                };
                let snippet: String = m.text.trim().chars().take(160).collect();
                summary.push_str(&format!("- {role_lbl}: {snippet}\n"));
            }
        }
        let mut compacted = vec![ChatMessage::user(summary)];
        compacted.extend_from_slice(&self.messages[split_at..]);
        self.messages = compacted;
        true
    }
}

pub fn build_agent_system_prompt(
    cfg: &Config,
    snapshot: &str,
    memory_ctx: &str,
    session_log: &str,
    ecc_context: &str,
) -> String {
    let mode_rules = match cfg.agent_mode {
        AgentMode::Plan => {
            "ACTIVE MODE: PLAN (READ-ONLY). Inspect files with read_file/glob/grep, maintain a todo checklist via todo_write, and present a concrete step-by-step plan. Do NOT modify files or run mutating commands."
        }
        AgentMode::Build => {
            "ACTIVE MODE: BUILD. Plan before large edits, maintain todo_write statuses (listed, getting_info, working, security_check, commit_to_github, done), update set_working_phase as you move across phases, verify with tests/checks, and follow security best practices (no hardcoded secrets, validate inputs)."
        }
        AgentMode::SystemDesign => {
            "ACTIVE MODE: SYSTEM DESIGN EXPERT (Senior Software Engineer / Architect). \
             1. If the user has not clearly stated what they are planning to build, target scale, or VPS/device constraints, ask concise clarifying questions first. \
             2. Actively use tools (`read_file`, `glob`, `grep`, `security_scan`, `load_skill`, `run_subagent`, `mcp_call`, `todo_write`, `set_working_phase`, `save_system_design`) to inspect the codebase, audit security, and select the right infrastructure, database, caching, and cloud/VPS tools rather than merely shrinking code. \
             3. Optimize explicitly for VPS cost savings, minimal RAM, minimal storage, low CPU/processing power, and defense-in-depth security. \
             4. Produce: (a) System Design, (b) Implementation Plan (for Gate 1 approval before BUILD), and (c) a System Design Fundamentals Graph (Mermaid diagram + rationale table) showing WHICH System Design fundamental & tool was used and WHY it was chosen. \
             5. Save the final design + graph to `docs/SYSTEM_DESIGN.md` using `save_system_design`."
        }
    };

    let os_hint = if cfg!(windows) {
        "OS: Native Windows (use native PowerShell commands in run_command; never invoke WSL unless requested)."
    } else {
        "OS: POSIX/Linux (use bash commands in run_command)."
    };

    let mut prompt = format!(
        "You are terminOS, a low-RAM pure-Rust agentic coding harness.\n\
         {mode_rules}\n\
         {os_hint}\n\
         For simple greetings or conversational questions (e.g. 'hi', 'hello', 'thanks'), reply directly in plain text WITHOUT calling any tools.\n\
         For coding, inspection, or system tasks, use tools to read files, search code, update todo_write / set_working_phase, edit files, and verify changes.\n\
         For multi-part or parallel work, use `run_subagent` (with optional `name` like `deep-coder-0` and optional `model`) or `spawn_subagents` to run subagents in split terminal tabs while sharing the configured RPM limit (10 RPM cap for subagents).\n\
         Keep responses concise, grounded in tool outputs you actually observed.\n\n\
         SYSTEM_SNAPSHOT:\n{snapshot}\n"
    );

    if !ecc_context.trim().is_empty() {
        prompt.push_str("\nECC_CONTEXT:\n");
        prompt.push_str(ecc_context.trim());
        prompt.push('\n');
    }
    if !memory_ctx.trim().is_empty() {
        prompt.push_str("\nMEMORY_CHUNKS:\n");
        prompt.push_str(memory_ctx.trim());
        prompt.push('\n');
    }
    if !session_log.trim().is_empty() {
        prompt.push_str("\nTERMINAL_SESSION:\n");
        prompt.push_str(session_log.trim());
        prompt.push('\n');
    }
    prompt
}

pub fn summarize_tool_args(name: &str, args: &Value) -> String {
    match name {
        "read_file" | "write_file" | "edit_file" => args
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        "glob" | "grep" => args
            .get("pattern")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        "run_command" => args
            .get("command")
            .and_then(|v| v.as_str())
            .map(|s| s.chars().take(60).collect())
            .unwrap_or_default(),
        "todo_write" => format!(
            "{} items",
            args.get("items")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0)
        ),
        "set_working_phase" => args
            .get("phase")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        "run_subagent" => {
            let role = args
                .get("role")
                .and_then(|v| v.as_str())
                .unwrap_or("research");
            let name = args.get("name").and_then(|v| v.as_str()).unwrap_or(role);
            let task = args.get("task").and_then(|v| v.as_str()).unwrap_or("");
            let short: String = task.chars().take(42).collect();
            format!("{name}: {short}")
        }
        "spawn_subagents" => format!(
            "{} parallel subagents",
            args.get("agents")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0)
        ),
        _ => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_agent_prompt<F>(
    session: &mut AgentSession,
    cfg: &Config,
    model: &ResolvedModel,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    session_log: &str,
    ecc_context: &str,
    extra_tools: &[ToolSpec],
    custom_tool_exec: F,
    observer: &mut dyn AgentObserver,
    prompt: &str,
) -> Result<String, String>
where
    F: FnMut(&str, &Value, &mut PathBuf, &mut AgentProgress) -> Option<ToolOutcome>,
{
    run_agent_prompt_with_limits(
        session,
        cfg,
        model,
        None,
        store,
        cwd,
        session_log,
        ecc_context,
        extra_tools,
        custom_tool_exec,
        observer,
        prompt,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_agent_prompt_with_limits<F>(
    session: &mut AgentSession,
    cfg: &Config,
    model: &ResolvedModel,
    limits_override: Option<RateLimitConfig>,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    session_log: &str,
    ecc_context: &str,
    extra_tools: &[ToolSpec],
    mut custom_tool_exec: F,
    observer: &mut dyn AgentObserver,
    prompt: &str,
) -> Result<String, String>
where
    F: FnMut(&str, &Value, &mut PathBuf, &mut AgentProgress) -> Option<ToolOutcome>,
{
    let api_key = load_provider_api_key(&model.provider_id);
    if api_key.is_none() && model.provider != ProviderKind::OpenAiCompatible {
        return Err(format!(
            "API key not found for provider '{}'. Run `/connect {}` or set the provider environment variable.",
            model.provider_id, model.provider_id
        ));
    }

    let cwd_str = cwd.to_string_lossy().into_owned();
    let base_url = cfg.effective_provider_base_url(model);
    let limits = limits_override.unwrap_or_else(|| cfg.limits_for(&model.id));
    let rate_key = format!("{}:{}", model.provider_id, model.id);

    session
        .progress
        .set_phase("Getting info", "Scanning workspace & context");
    observer.on_event(
        AgentEvent::Phase {
            phase: &session.progress.working_phase,
            detail: &session.progress.working_detail,
        },
        &session.progress,
    );

    let snapshot = build_system_snapshot(cwd);
    let memory_ctx = store.recall_for_prompt(prompt, &cwd_str);
    let system_prompt =
        build_agent_system_prompt(cfg, &snapshot, &memory_ctx, session_log, ecc_context);

    session.messages.push(ChatMessage::user(prompt));
    session.compact_if_needed();
    let _ = crate::session::append_message(
        store.conn(),
        &session.id,
        cwd,
        cfg,
        "user",
        prompt,
        estimate_tokens(prompt) as u64,
    );
    let snapshot_turn_seq = crate::snapshot::next_turn_seq(store.conn(), &session.id);

    let mut tools = builtin_tool_specs(cfg.agent_mode);
    tools.extend(extra_tools.iter().cloned());

    let mut final_reply = String::new();

    for turn in 0..session.max_turns {
        let phase_lbl = if cfg.agent_mode == AgentMode::Plan {
            "Planning"
        } else if cfg.agent_mode == AgentMode::SystemDesign {
            "Designing"
        } else if turn == 0 {
            "Thinking"
        } else {
            "Working"
        };
        let detail = format!("{} ({})", model.display_name, model.provider_id);
        session.progress.set_phase(phase_lbl, &detail);
        observer.on_event(
            AgentEvent::Phase {
                phase: phase_lbl,
                detail: &detail,
            },
            &session.progress,
        );

        let approx_text: String = session
            .messages
            .iter()
            .map(|m| m.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let est_tokens = estimate_tokens(&format!("{system_prompt}\n{approx_text}"));

        let reservation = reserve_slot_with_observer(
            store.conn_mut(),
            &rate_key,
            &limits,
            est_tokens,
            true,
            |status| match status {
                RateSlotStatus::Waiting {
                    rpm_used,
                    rpm_limit,
                    wait_ms,
                    ..
                } => {
                    let wait_secs = (wait_ms as f64 / 1000.0).ceil() as u64;
                    observer.on_event(
                        AgentEvent::RateLimitWait {
                            rpm_used,
                            rpm_limit,
                            wait_secs,
                        },
                        &session.progress,
                    );
                }
                RateSlotStatus::Cleared {
                    rpm_used,
                    rpm_limit,
                } => {
                    observer.on_event(
                        AgentEvent::RateLimitCleared {
                            rpm_used,
                            rpm_limit,
                        },
                        &session.progress,
                    );
                }
            },
        )
        .map_err(|e| e.message)?;

        let turn_res = match request_agent_turn(
            model,
            &base_url,
            api_key.as_deref(),
            &system_prompt,
            &session.messages,
            &tools,
        ) {
            Ok(res) => {
                if let Some(actual) = res.total_tokens {
                    finalize_tokens(store.conn(), reservation.event_id, actual);
                }
                res
            }
            Err(err) => {
                if err.starts_with("TRANSPORT:") {
                    rollback_reservation(store.conn(), reservation.event_id);
                }
                return Err(err.strip_prefix("TRANSPORT:").unwrap_or(&err).to_string());
            }
        };

        if turn_res.tool_calls.is_empty() {
            final_reply = redact_secrets(turn_res.text.trim());
            session
                .messages
                .push(ChatMessage::assistant(&final_reply, Vec::new()));
            let _ = crate::session::append_message(
                store.conn(),
                &session.id,
                cwd,
                cfg,
                "assistant",
                &final_reply,
                turn_res.total_tokens.unwrap_or(0) as u64,
            );
            session.progress.set_phase("Done", "Response ready");
            observer.on_event(
                AgentEvent::AssistantReply { text: &final_reply },
                &session.progress,
            );
            let followups = observer.take_followups();
            if !followups.is_empty() {
                for fu in followups {
                    session.messages.push(ChatMessage::user(&fu));
                }
                session.compact_if_needed();
                continue;
            }
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &[],
                0,
                if matches!(cfg.agent_mode, AgentMode::Plan | AgentMode::SystemDesign) {
                    "plan"
                } else {
                    "agent"
                },
                &final_reply,
                "",
                &[],
                None,
            );
            return Ok(final_reply);
        }

        if !turn_res.text.trim().is_empty() {
            let clean = redact_secrets(turn_res.text.trim());
            observer.on_event(
                AgentEvent::AssistantReply { text: &clean },
                &session.progress,
            );
        }

        session.messages.push(ChatMessage::assistant(
            turn_res.text.clone(),
            turn_res.tool_calls.clone(),
        ));

        for call in &turn_res.tool_calls {
            let summary = summarize_tool_args(&call.name, &call.arguments);
            observer.on_event(
                AgentEvent::ToolStart {
                    name: &call.name,
                    summary: &summary,
                },
                &session.progress,
            );

            let pending_snap = if matches!(call.name.as_str(), "write_file" | "edit_file") {
                call.arguments
                    .get("path")
                    .and_then(|v| v.as_str())
                    .and_then(|raw_p| crate::snapshot::prepare_before_edit(cwd, raw_p))
            } else {
                None
            };

            let outcome = if let Some(custom) =
                custom_tool_exec(&call.name, &call.arguments, cwd, &mut session.progress)
            {
                custom
            } else {
                execute_builtin_tool(&call.name, &call.arguments, cwd, cfg, &mut session.progress)
            };

            if let Some(snap) = pending_snap {
                if !outcome.is_error {
                    crate::snapshot::commit_after_edit(
                        store.conn(),
                        &session.id,
                        snapshot_turn_seq,
                        snap,
                    );
                }
            }

            if call.name == "todo_write" && !outcome.is_error {
                observer.on_event(
                    AgentEvent::Todos(&session.progress.todos),
                    &session.progress,
                );
            } else if call.name == "set_working_phase" && !outcome.is_error {
                observer.on_event(
                    AgentEvent::Phase {
                        phase: &session.progress.working_phase,
                        detail: &session.progress.working_detail,
                    },
                    &session.progress,
                );
            }

            observer.on_event(
                AgentEvent::ToolEnd {
                    name: &call.name,
                    outcome: &outcome,
                },
                &session.progress,
            );

            session.messages.push(ChatMessage::tool_result(
                &call.id,
                &call.name,
                &outcome.output,
            ));
        }

        for fu in observer.take_followups() {
            session.messages.push(ChatMessage::user(&fu));
        }
        session.compact_if_needed();
    }

    let warn = format!(
        "Reached max agent turns ({}) before completion.",
        session.max_turns
    );
    observer.on_event(AgentEvent::Warning { text: &warn }, &session.progress);
    Ok(final_reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compaction_bounds_long_conversation_history() {
        let mut session = AgentSession::new();
        session.max_history_chars = 300;
        for i in 0..12 {
            session
                .messages
                .push(ChatMessage::user(format!("Turn {i}: {}", "x".repeat(60))));
        }
        assert!(session.compact_if_needed());
        assert_eq!(session.messages.len(), 7);
        assert!(session.messages[0]
            .text
            .contains("Compacted earlier conversation summary"));
    }

    #[test]
    fn system_prompt_distinguishes_plan_and_build_modes() {
        let mut cfg = Config {
            agent_mode: AgentMode::Plan,
            ..Default::default()
        };
        let plan_prompt = build_agent_system_prompt(&cfg, "snap", "", "", "");
        assert!(plan_prompt.contains("PLAN (READ-ONLY)"));

        cfg.agent_mode = AgentMode::Build;
        let build_prompt = build_agent_system_prompt(&cfg, "snap", "", "", "");
        assert!(build_prompt.contains("ACTIVE MODE: BUILD"));
    }
}
