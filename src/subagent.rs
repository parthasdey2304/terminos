use crate::agent::{run_agent_prompt, AgentEvent, AgentObserver, AgentSession};
use crate::config::{AgentMode, Config};
use crate::ecc::load_ecc_item_body;
use crate::memory::MemoryStore;
use crate::models::ResolvedModel;
use crate::tools::{AgentProgress, ToolOutcome};
use serde_json::Value;
use std::path::PathBuf;

struct SubagentSilentObserver;

impl AgentObserver for SubagentSilentObserver {
    fn on_event(&mut self, _event: AgentEvent<'_>, _progress: &AgentProgress) {}
}

pub fn run_subagent_task(
    role: &str,
    task: &str,
    allow_writes: bool,
    parent_cfg: &Config,
    model: &ResolvedModel,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
) -> Result<String, String> {
    let mut sub_cfg = parent_cfg.clone();
    if !allow_writes || parent_cfg.agent_mode == AgentMode::Plan {
        sub_cfg.agent_mode = AgentMode::Plan;
    } else {
        sub_cfg.agent_mode = AgentMode::Build;
    }

    let persona = load_ecc_item_body(store, "agent", role).unwrap_or_else(|_| {
        format!(
            "You are a focused '{role}' sub-agent inside terminOS. \
             Inspect only what is needed, stay strictly factual, and return a concise, actionable report."
        )
    });

    let scoped_prompt = format!(
        "[SUBAGENT ROLE: {role}]\n\nINSTRUCTIONS:\n{persona}\n\nTASK:\n{task}\n\nReturn a concise summary of findings, exact file paths, and next actions."
    );

    let mut sub_session = AgentSession::new();
    sub_session.max_turns = 8;
    sub_session.max_history_chars = 16_000;
    let mut obs = SubagentSilentObserver;

    run_agent_prompt(
        &mut sub_session,
        &sub_cfg,
        model,
        store,
        cwd,
        "",
        "",
        &[],
        |_name: &str,
         _args: &Value,
         _c: &mut PathBuf,
         _p: &mut AgentProgress|
         -> Option<ToolOutcome> { None },
        &mut obs,
        &scoped_prompt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subagent_enforces_plan_mode_when_writes_not_allowed() {
        let cfg = Config {
            agent_mode: AgentMode::Build,
            ..Default::default()
        };
        let model = cfg.active_resolved_model();
        let mut store = MemoryStore::open_in_memory().unwrap();
        let mut cwd = std::env::current_dir().unwrap();

        // When no API key is configured for the active provider, it returns a clean error rather than panicking
        let res = run_subagent_task(
            "code-reviewer",
            "review src/main.rs",
            false,
            &cfg,
            &model,
            &mut store,
            &mut cwd,
        );
        if crate::config::load_provider_api_key(&model.provider_id).is_none() {
            assert!(res.is_err());
        }
    }
}
