use crate::agent::{run_agent_prompt, AgentEvent, AgentObserver, AgentSession};
use crate::config::{
    config_path, configured_provider_keys, credentials_path, load_provider_api_key, mask_api_key,
    save_config, save_provider_api_key, AgentMode, Config, ThemeSurface, UiMode,
};
use crate::ecc::{
    add_custom_item, add_plugin_from_source, build_progressive_ecc_context, load_ecc_item_body,
    sync_ecc_index,
};
use crate::evals::{load_eval_suite, run_eval_suite, scaffold_eval_suite};
use crate::executor;
use crate::hooks::{
    describe_hooks, run_post_tool_hooks, run_pre_tool_hooks, run_stop_hooks, HookDecision,
};
use crate::mcp::{
    add_mcp_server, call_mcp_tool, list_mcp_tools, load_all_mcp_servers, remove_mcp_server,
    toggle_mcp_server, DiscoveredMcpServer,
};
use crate::memory::MemoryStore;
use crate::models::{
    list_all_models, resolve_model_choice_with_custom, CustomModelEntry, ProviderKind,
};
use crate::provider::{ChatMessage, ChatRole, ToolSpec};
use crate::rate_limit::current_usage;
use crate::security_audit::{run_accessibility_audit, run_zero_skip_security_scan};
use crate::session;
use crate::snapshot;
use crate::subagent::{
    continue_subagent_tab, format_batch_reports, hub, parse_subagent_batch, parse_subagent_req,
    run_subagent_task_nested, spawn_subagents_parallel, SubagentRequest, SubagentStatus,
};
use crate::theme::{
    custom_ui_builder_guide, format_rss_badge, list_custom_themes, render_footer_bar,
    render_split_sidebar_lines, render_todo_lines, render_tool_card, render_working_banner,
    resolve_active_theme, scaffold_custom_theme, StatusBarContext, UiThemeSpec,
    BUILTIN_THEME_PRESETS,
};
use crate::tools::{execute_builtin_tool, AgentProgress, ToolOutcome};
use crate::tui;
use crate::ui::Palette;
use serde_json::{json, Value};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct TuiAgentObserver<'a> {
    pub palette: &'a Palette,
    pub theme: &'a UiThemeSpec,
    pub cfg: &'a Config,
    pub cwd: &'a Path,
    pub live_left: Arc<Mutex<Vec<String>>>,
    pub captured_lines: Vec<String>,
}

impl<'a> TuiAgentObserver<'a> {
    pub fn new_with_seed(
        palette: &'a Palette,
        theme: &'a UiThemeSpec,
        cfg: &'a Config,
        cwd: &'a Path,
        seed_lines: Vec<String>,
    ) -> Self {
        Self {
            palette,
            theme,
            cfg,
            cwd,
            live_left: Arc::new(Mutex::new(seed_lines)),
            captured_lines: Vec::new(),
        }
    }

    fn emit(&mut self, line: String) {
        self.captured_lines.push(line.clone());
        let cols = tui::terminal_size().1;
        let split_live = io::stdout().is_terminal()
            && self.cfg.ui_mode == UiMode::Terminos
            && crate::subagent::is_split_open(cols);
        let snapshot = {
            let mut guard = self.live_left.lock().unwrap_or_else(|e| e.into_inner());
            guard.push(line.clone());
            if split_live {
                Some(guard.clone())
            } else {
                None
            }
        };
        if let Some(lines) = snapshot {
            let draft = hub()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .left_draft_carry
                .clone();
            let dcur = draft.chars().count();
            tui::render_live_split_frame_with_draft(
                self.palette,
                &lines,
                0,
                &draft,
                dcur,
                self.cfg,
                self.cwd,
            );
        } else {
            println!("{line}");
        }
    }
}

impl<'a> AgentObserver for TuiAgentObserver<'a> {
    fn on_event(&mut self, event: AgentEvent<'_>, progress: &AgentProgress) {
        match event {
            AgentEvent::Phase { .. } => {
                let banner = render_working_banner(self.palette, self.theme, progress);
                if !banner.is_empty() {
                    self.emit(banner);
                }
            }
            AgentEvent::Todos(items) => {
                for l in render_todo_lines(self.palette, self.theme, items) {
                    self.emit(l);
                }
            }
            AgentEvent::ToolStart { name, summary } => {
                if !summary.is_empty() {
                    let line = self
                        .palette
                        .slate(&format!("  ⋯ running {name} ({summary})..."));
                    self.emit(line);
                }
            }
            AgentEvent::ToolEnd { name, outcome } => {
                let preview = if outcome.is_error || outcome.diff_lines.is_empty() {
                    Some(outcome.output.as_str())
                } else {
                    None
                };
                for l in render_tool_card(
                    self.palette,
                    self.theme,
                    name,
                    outcome.touched_file.as_deref().unwrap_or(""),
                    &outcome.diff_lines,
                    outcome.is_error,
                    preview,
                ) {
                    self.emit(l);
                }
            }
            AgentEvent::AssistantReply { text } => {
                if !text.trim().is_empty() {
                    let cols = tui::terminal_size().1;
                    let wrap_w = crate::subagent::current_split_layout(cols)
                        .map(|l| l.left_cols)
                        .unwrap_or(cols);
                    for line in crate::markdown::render_markdown_lines(self.palette, text, wrap_w) {
                        self.emit(line);
                    }
                }
            }
            AgentEvent::Warning { text } => {
                self.emit(self.palette.amber(text));
            }
            AgentEvent::RateLimitWait {
                rpm_used,
                rpm_limit,
                wait_secs,
            } => {
                self.emit(self.palette.amber(&format!(
                    "◆ [Waiting for limits] {rpm_used}/{rpm_limit} RPM — continuing in {wait_secs}s..."
                )));
            }
            AgentEvent::RateLimitCleared {
                rpm_used,
                rpm_limit,
            } => {
                self.emit(self.palette.emerald(&format!(
                    "✓ Rate limit cleared ({rpm_used}/{rpm_limit} RPM) — continuing..."
                )));
            }
        }
    }
}

pub fn build_footer_status(cfg: &Config, store: &MemoryStore, cwd: &Path) -> String {
    let theme = resolve_active_theme(cfg);
    let model = cfg.active_resolved_model();
    let lim = cfg.limits_for(&model.id);
    let rate_key = format!("{}:{}", model.provider_id, model.id);
    let (rpm_used, _) = current_usage(store.conn(), &rate_key);
    let counts = store.ecc_counts();
    let mcps = load_all_mcp_servers(cwd)
        .into_iter()
        .filter(|m| !m.config.disabled)
        .count();

    render_footer_bar(
        &Palette::new(),
        &theme,
        &StatusBarContext {
            provider_id: &model.provider_id,
            model_name: &model.display_name,
            agent_mode: cfg.agent_mode,
            access_mode: cfg.access_mode.display_name(),
            ui_mode: cfg.ui_mode,
            ecc_skills: counts.skills,
            mcp_count: mcps,
            rpm_used,
            rpm_limit: lim.rpm,
        },
    )
}

pub fn run_harness_agent(
    p: &Palette,
    cfg: &mut Config,
    store: &mut MemoryStore,
    session: &mut AgentSession,
    cwd: &mut PathBuf,
    session_log: &str,
    prompt: &str,
) -> Vec<String> {
    let theme = resolve_active_theme(cfg);
    let model = cfg.active_resolved_model();
    let ecc_ctx = build_progressive_ecc_context(store, prompt);

    let mcp_servers = load_all_mcp_servers(cwd);
    let mut extra_tools = vec![
        ToolSpec {
            name: "load_skill".to_string(),
            description: "Load the full markdown instructions of an ECC skill, rule, agent, or workflow by name.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "description": "skill | rule | agent | workflow" },
                    "name": { "type": "string" }
                },
                "required": ["name"]
            }),
        },
        ToolSpec {
            name: "run_subagent".to_string(),
            description: "Fire a named isolated subagent (e.g. 'deep-coder-0', 'planner', 'research', 'code-reviewer') in its own split terminal tab while sharing the 10 RPM cap. Subagents can recursively fire child subagents.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Optional handle like deep-coder-0" },
                    "role": { "type": "string" },
                    "task": { "type": "string" },
                    "model": { "type": "string", "description": "Optional model id or alias" },
                    "allow_writes": { "type": "boolean" }
                },
                "required": ["role", "task"]
            }),
        },
        ToolSpec {
            name: "spawn_subagents".to_string(),
            description: "Fire multiple subagents in parallel split terminal tabs with live tab switching and 10 RPM limit sharing.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "agents": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string" },
                                "role": { "type": "string" },
                                "task": { "type": "string" },
                                "model": { "type": "string" },
                                "allow_writes": { "type": "boolean" }
                            },
                            "required": ["role", "task"]
                        }
                    }
                },
                "required": ["agents"]
            }),
        },
        ToolSpec {
            name: "mcp_call".to_string(),
            description: "Invoke a tool on a configured MCP server (or list tools when tool='tools/list').".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "server": { "type": "string" },
                    "tool": { "type": "string" },
                    "arguments": { "type": "object" }
                },
                "required": ["server", "tool"]
            }),
        },
    ];

    // Advertise active MCP server names cleanly without spawning child processes upfront
    if !mcp_servers.is_empty() {
        let names: Vec<String> = mcp_servers
            .iter()
            .filter(|m| !m.config.disabled)
            .map(|m| m.name.clone())
            .collect();
        if !names.is_empty() {
            if let Some(mcp_spec) = extra_tools.iter_mut().find(|t| t.name == "mcp_call") {
                mcp_spec.description = format!(
                    "Invoke a tool on an active MCP server [{}]. Pass tool='tools/list' to discover its tools lazily.",
                    names.join(", ")
                );
            }
        }
    }

    let cfg_snapshot = cfg.clone();
    let cwd_snapshot = cwd.clone();
    let seed = if io::stdout().is_terminal()
        && cfg_snapshot.ui_mode == UiMode::Terminos
        && !prompt.trim().is_empty()
    {
        vec![
            format!("{}{}", crate::ui::USER_BUBBLE_MARKER, prompt.trim()),
            String::new(),
        ]
    } else {
        Vec::new()
    };
    let mut observer =
        TuiAgentObserver::new_with_seed(p, &theme, &cfg_snapshot, &cwd_snapshot, seed);
    let live_left = Arc::clone(&observer.live_left);
    let db_path = crate::config::memory_db_path();
    let res = run_agent_prompt(
        session,
        &cfg_snapshot,
        &model,
        store,
        cwd,
        session_log,
        &ecc_ctx,
        &extra_tools,
        |name: &str, args: &Value, cur_cwd: &mut PathBuf, progress: &mut AgentProgress| {
            // 1. PreToolUse lifecycle hooks
            if let HookDecision::Deny(reason) =
                run_pre_tool_hooks(&cfg_snapshot, name, args, cur_cwd)
            {
                return Some(ToolOutcome::err(reason));
            }

            let mut outcome = match name {
                "load_skill" => {
                    let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("skill");
                    let item_name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    match MemoryStore::open_at(&db_path) {
                        Ok(ro_store) => match load_ecc_item_body(&ro_store, kind, item_name)
                            .or_else(|_| load_ecc_item_body(&ro_store, "workflow", item_name))
                            .or_else(|_| load_ecc_item_body(&ro_store, "rule", item_name))
                            .or_else(|_| load_ecc_item_body(&ro_store, "agent", item_name))
                        {
                            Ok(body) => ToolOutcome::ok(body),
                            Err(e) => ToolOutcome::err(e),
                        },
                        Err(e) => ToolOutcome::err(format!("Failed opening ECC index: {e}")),
                    }
                }
                "run_subagent" => {
                    let req = parse_subagent_req(args);
                    let cols = tui::terminal_size().1;
                    let use_live_monitor = io::stdout().is_terminal()
                        && cfg_snapshot.ui_mode == UiMode::Terminos
                        && cols >= 68;
                    if use_live_monitor {
                        let done = AtomicBool::new(false);
                        let mut sub_cwd = cur_cwd.clone();
                        std::thread::scope(|scope| {
                            let worker = scope.spawn(|| {
                                let res = match MemoryStore::open_at(&db_path) {
                                    Ok(mut sub_store) => run_subagent_task_nested(
                                        &req,
                                        &cfg_snapshot,
                                        &model,
                                        &mut sub_store,
                                        &mut sub_cwd,
                                        None,
                                        0,
                                    ),
                                    Err(e) => Err(format!("Failed opening subagent store: {e}")),
                                };
                                done.store(true, Ordering::Release);
                                res
                            });
                            tui::monitor_live_split_until(
                                p,
                                &live_left,
                                &cfg_snapshot,
                                cur_cwd,
                                &done,
                            );
                            match worker.join() {
                                Ok(Ok(summary)) => ToolOutcome::ok(summary),
                                Ok(Err(e)) => ToolOutcome::err(e),
                                Err(_) => ToolOutcome::err("Subagent worker panicked".to_string()),
                            }
                        })
                    } else {
                        match MemoryStore::open_at(&db_path) {
                            Ok(mut sub_store) => match run_subagent_task_nested(
                                &req,
                                &cfg_snapshot,
                                &model,
                                &mut sub_store,
                                cur_cwd,
                                None,
                                0,
                            ) {
                                Ok(summary) => ToolOutcome::ok(summary),
                                Err(e) => ToolOutcome::err(e),
                            },
                            Err(e) => {
                                ToolOutcome::err(format!("Failed opening subagent store: {e}"))
                            }
                        }
                    }
                }
                "spawn_subagents" => {
                    let reqs = parse_subagent_batch(args);
                    if reqs.is_empty() {
                        ToolOutcome::err("agents array cannot be empty.".to_string())
                    } else {
                        let cols = tui::terminal_size().1;
                        let use_live_monitor = io::stdout().is_terminal()
                            && cfg_snapshot.ui_mode == UiMode::Terminos
                            && cols >= 68;
                        if use_live_monitor {
                            let done = AtomicBool::new(false);
                            std::thread::scope(|scope| {
                                let worker = scope.spawn(|| {
                                    let reps = spawn_subagents_parallel(
                                        &reqs,
                                        &cfg_snapshot,
                                        &model,
                                        cur_cwd,
                                        None,
                                        0,
                                    );
                                    done.store(true, Ordering::Release);
                                    reps
                                });
                                tui::monitor_live_split_until(
                                    p,
                                    &live_left,
                                    &cfg_snapshot,
                                    cur_cwd,
                                    &done,
                                );
                                match worker.join() {
                                    Ok(reps) => ToolOutcome::ok(format_batch_reports(&reps)),
                                    Err(_) => {
                                        ToolOutcome::err("Parallel subagents panicked".to_string())
                                    }
                                }
                            })
                        } else {
                            let reps = spawn_subagents_parallel(
                                &reqs,
                                &cfg_snapshot,
                                &model,
                                cur_cwd,
                                None,
                                0,
                            );
                            ToolOutcome::ok(format_batch_reports(&reps))
                        }
                    }
                }
                "mcp_call" => exec_mcp_tool(args, &mcp_servers),
                _ => execute_builtin_tool(name, args, cur_cwd, &cfg_snapshot, progress),
            };

            // 2. PostToolUse lifecycle hooks
            if let Some(note) =
                run_post_tool_hooks(&cfg_snapshot, name, args, outcome.is_error, cur_cwd)
            {
                outcome.output.push_str(&format!("\n[hook] {note}"));
            }

            Some(outcome)
        },
        &mut observer,
        prompt,
    );

    let mut captured = std::mem::take(&mut observer.captured_lines);

    if let Some(stop_note) = run_stop_hooks(&cfg_snapshot, cwd) {
        let line = p.slate(&format!("[stop-hook] {stop_note}"));
        println!("{line}");
        captured.push(line);
    }

    if let Err(e) = res {
        let msg = p.crimson(&format!("[terminos] {e}"));
        eprintln!("{msg}");
        captured.push(msg);
    }

    // Gate 1: In PLAN or SYSTEM DESIGN mode, ask user whether to switch to BUILD and execute
    if matches!(cfg.agent_mode, AgentMode::Plan | AgentMode::SystemDesign)
        && io::stdin().is_terminal()
    {
        let from_lbl = cfg.agent_mode.display_name();
        eprint!(
            "{}",
            p.amber(&format!(
                "[GATE 1] Switch from {from_lbl} to BUILD mode and execute this plan? [y/N]: "
            ))
        );
        let _ = io::stderr().flush();
        if let Ok(ans) = crate::tui::read_line_tty() {
            let norm = ans.trim().to_ascii_lowercase();
            if norm == "y" || norm == "yes" {
                cfg.agent_mode = AgentMode::Build;
                let _ = save_config(cfg);
                let ok_msg = p.emerald("✓ Switched to BUILD mode. Executing approved plan...");
                println!("{ok_msg}");
                captured.push(ok_msg);
                let exec_lines = run_harness_agent(
                    p,
                    cfg,
                    store,
                    session,
                    cwd,
                    session_log,
                    "The plan is approved. Execute it step-by-step now, updating todo_write and verifying changes.",
                );
                captured.extend(exec_lines);
            }
        }
    }

    if cfg.ui_mode == UiMode::Split {
        let ecc_counts = store.ecc_counts();
        let ecc_sum = format!(
            "{}s / {}r / {}a",
            ecc_counts.skills, ecc_counts.rules, ecc_counts.agents
        );
        let mcp_sum = format!(
            "{} active",
            mcp_servers.iter().filter(|m| !m.config.disabled).count()
        );
        let side = render_split_sidebar_lines(p, &theme, &session.progress, &ecc_sum, &mcp_sum, 36);
        for l in side {
            println!("{l}");
            captured.push(l);
        }
    }

    captured
}

fn exec_mcp_tool(args: &Value, servers: &[DiscoveredMcpServer]) -> ToolOutcome {
    let Some(server_name) = args.get("server").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing 'server' argument for mcp_call");
    };
    let Some(tool_name) = args.get("tool").and_then(|v| v.as_str()) else {
        return ToolOutcome::err("Missing 'tool' argument for mcp_call");
    };
    let Some(server) = servers
        .iter()
        .find(|s| s.name.eq_ignore_ascii_case(server_name.trim()))
    else {
        return ToolOutcome::err(format!("MCP server '{server_name}' not found."));
    };

    if tool_name == "tools/list" {
        return match list_mcp_tools(&server.config) {
            Ok(list) => {
                let formatted: Vec<String> = list
                    .into_iter()
                    .map(|t| format!("- {}: {}", t.name, t.description))
                    .collect();
                if formatted.is_empty() {
                    ToolOutcome::ok("(server reported 0 tools)")
                } else {
                    ToolOutcome::ok(formatted.join("\n"))
                }
            }
            Err(e) => ToolOutcome::err(e),
        };
    }

    let tool_args = args.get("arguments").cloned().unwrap_or_else(|| json!({}));
    match call_mcp_tool(&server.config, tool_name, &tool_args) {
        Ok(out) => ToolOutcome::ok(out),
        Err(e) => ToolOutcome::err(e),
    }
}

pub fn handle_ui_cmd(p: &Palette, cfg: &mut Config, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = arg.trim();
    if trimmed.is_empty() {
        out.push(p.steel_bold("terminOS UI Modes & Themes:"));
        for (i, mode) in [
            UiMode::Terminos,
            UiMode::OpenCode,
            UiMode::Minimal,
            UiMode::Split,
            UiMode::Custom,
        ]
        .iter()
        .enumerate()
        {
            let active = if cfg.ui_mode == *mode {
                p.emerald("* active")
            } else {
                p.slate(" ")
            };
            out.push(format!(
                "  {} {}) {} ({})",
                active,
                i + 1,
                p.cyan_cmd(mode.display_name()),
                mode.id()
            ));
        }
        let customs = list_custom_themes();
        if !customs.is_empty() {
            out.push(p.slate(&format!("  Custom JSON themes: {}", customs.join(", "))));
        }
        out.push(
            p.slate("  Usage: /ui <terminos|stock|opencode|minimal|split|custom <name>|template <name>|contrast>"),
        );
        out.push(p.slate(custom_ui_builder_guide()));
        for l in &out {
            println!("{l}");
        }
        if io::stdin().is_terminal() {
            eprint!("{}", p.silver("Select UI [1-5] (Enter to keep current): "));
            let _ = io::stderr().flush();
            if let Ok(choice) = crate::tui::read_line_tty() {
                let c = choice.trim();
                if !c.is_empty() {
                    return handle_ui_cmd(p, cfg, c);
                }
            }
        }
        return out;
    }

    let mut parts = trimmed.split_whitespace();
    let sub = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");

    if sub.eq_ignore_ascii_case("template") {
        let name = if rest.is_empty() { "my-custom" } else { rest };
        match scaffold_custom_theme(name) {
            Ok(path) => {
                out.push(p.emerald(&format!(
                    "✓ Created custom UI theme template at {}",
                    path.display()
                )));
                out.push(custom_ui_builder_guide().to_string());
                out.push(p.slate(&format!("Activate it with: /ui custom {name}")));
            }
            Err(e) => out.push(p.crimson(&format!("[terminos] failed creating theme: {e}"))),
        }
    } else if sub.eq_ignore_ascii_case("contrast") {
        cfg.high_contrast = !cfg.high_contrast;
        let _ = save_config(cfg);
        out.push(p.emerald(&format!(
            "✓ High-contrast accessibility mode: {}",
            if cfg.high_contrast { "ON" } else { "OFF" }
        )));
    } else if let Some(mode) = UiMode::from_str_loose(sub) {
        cfg.ui_mode = mode;
        if mode == UiMode::Custom && !rest.is_empty() {
            cfg.custom_ui_theme = Some(rest.to_string());
        }
        if let Err(e) = save_config(cfg) {
            out.push(p.crimson(&format!("[terminos] failed saving UI config: {e}")));
        } else {
            out.push(p.emerald(&format!(
                "✓ Active UI mode: {} ({})",
                mode.display_name(),
                cfg.custom_ui_theme.as_deref().unwrap_or(mode.id())
            )));
            if mode == UiMode::Custom && cfg.custom_ui_theme.is_none() {
                out.push(
                    p.slate("  Tip: run `/ui template my-theme` to build your own custom UI JSON."),
                );
            }
        }
    } else {
        out.push(p.crimson("[terminos] unknown UI option. Use /ui opencode|minimal|split|custom <name>|template <name>."));
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_connect_cmd(p: &Palette, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let parts: Vec<&str> = arg.split_whitespace().collect();
    if parts.is_empty() {
        out.push(p.steel_bold("Connected Provider API Keys (stored chmod 600):"));
        let keys = configured_provider_keys();
        for prov in ["gemini", "anthropic", "openai", "openrouter", "ollama"] {
            let val = keys
                .get(prov)
                .cloned()
                .unwrap_or_else(|| "(not set)".to_string());
            out.push(format!("  {:<12} : {}", p.cyan_cmd(prov), val));
        }
        out.push(p.slate(&format!(
            "  Usage: /connect <provider> [api_key]  (credentials: {})",
            credentials_path().display()
        )));
        for l in &out {
            println!("{l}");
        }
        return out;
    }

    let provider = parts[0].trim().to_ascii_lowercase();
    let key = if parts.len() >= 2 {
        parts[1].to_string()
    } else if io::stdin().is_terminal() {
        eprint!(
            "{}",
            p.cyan_cmd(&format!("? Paste API key for '{provider}' (hidden): "))
        );
        let _ = io::stderr().flush();
        tui::read_secret_line().unwrap_or_default()
    } else {
        String::new()
    };

    if key.trim().is_empty() {
        let msg = p.amber("[terminos] cancelled (empty API key).");
        println!("{msg}");
        out.push(msg);
        return out;
    }

    match save_provider_api_key(&provider, &key) {
        Ok(()) => {
            let msg = p.emerald(&format!(
                "✓ Saved API key for '{}' ({}) to {} (chmod 600).",
                provider,
                mask_api_key(&key),
                credentials_path().display()
            ));
            println!("{msg}");
            out.push(msg);
        }
        Err(e) => {
            let msg = p.crimson(&format!("[terminos] failed saving API key: {e}"));
            eprintln!("{msg}");
            out.push(msg);
        }
    }
    out
}

pub fn handle_model_cmd_multi(
    p: &Palette,
    cfg: &mut Config,
    arg: &str,
    allow_prompt: bool,
) -> ExitCode {
    let trimmed = arg.trim();
    if let Some(rest) = trimmed.strip_prefix("add ") {
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() < 2 {
            eprintln!(
                "{}",
                p.crimson("Usage: /model add <gemini|anthropic|openai|openrouter|ollama|custom> <model_id> [base_url]")
            );
            return ExitCode::from(1);
        }
        let prov_id = parts[0].to_ascii_lowercase();
        let kind = ProviderKind::from_str_loose(&prov_id).unwrap_or(ProviderKind::OpenAiCompatible);
        let model_id = parts[1].to_string();
        let base_url = parts.get(2).map(|s| s.to_string());
        cfg.custom_models.push(CustomModelEntry {
            provider: kind,
            provider_id: prov_id.clone(),
            id: model_id.clone(),
            display_name: model_id.clone(),
            base_url,
            rpm: 30,
            tpm: 300_000,
            thinking_level: "low".to_string(),
        });
        cfg.active_provider = prov_id;
        cfg.active_model = model_id.clone();
        cfg.normalize();
        if let Err(e) = save_config(cfg) {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed saving config: {e}"))
            );
            return ExitCode::from(1);
        }
        println!(
            "{} {}:{}",
            p.emerald("✓ Added and activated custom model:"),
            cfg.active_provider,
            cfg.active_model
        );
        return ExitCode::SUCCESS;
    }

    if !trimmed.is_empty() {
        return apply_multi_model_selection(p, cfg, trimmed);
    }

    let all = list_all_models(&cfg.custom_models);
    println!(
        "{}",
        p.steel_bold("Available terminOS Models (Multi-Provider):")
    );
    for (i, m) in all.iter().enumerate() {
        let lim = cfg.limits_for(&m.id);
        let is_active = cfg.active_model.eq_ignore_ascii_case(&m.id)
            && cfg.active_provider.eq_ignore_ascii_case(&m.provider_id);
        let marker = if is_active {
            p.emerald("* active")
        } else {
            p.slate(" ")
        };
        let has_key = load_provider_api_key(&m.provider_id).is_some();
        let key_badge = if has_key {
            p.emerald("[key]")
        } else if m.provider == ProviderKind::OpenAiCompatible {
            p.slate("[local/opt]")
        } else {
            p.amber("[no key]")
        };
        println!(
            "  {} {:>2}) [{:<10}] {} ({}) — {} RPM / {} TPM {}",
            marker,
            i + 1,
            m.provider_id,
            p.cyan_cmd(&m.display_name),
            p.slate(&m.id),
            lim.rpm,
            lim.tpm,
            key_badge
        );
    }
    println!(
        "{}",
        p.slate("  Tip: `/model add <provider> <model_id> [base_url]` | `/connect <provider>` for API key")
    );

    if !allow_prompt {
        return ExitCode::SUCCESS;
    }

    let stdin_is_tty = io::stdin().is_terminal();
    print!(
        "{}",
        p.silver(&format!(
            "Select model [1-{}] (Enter to keep current): ",
            all.len()
        ))
    );
    let _ = io::stdout().flush();

    match crate::tui::read_line_tty() {
        Ok(input) => {
            let t = input.trim();
            if t.is_empty() {
                if !stdin_is_tty && input.is_empty() {
                    println!();
                }
                ExitCode::SUCCESS
            } else {
                apply_multi_model_selection(p, cfg, t)
            }
        }
        Err(_) => ExitCode::SUCCESS,
    }
}

fn apply_multi_model_selection(p: &Palette, cfg: &mut Config, choice: &str) -> ExitCode {
    if let Some(resolved) = resolve_model_choice_with_custom(choice, &cfg.custom_models) {
        cfg.active_model = resolved.id.clone();
        cfg.active_provider = resolved.provider_id.clone();
        cfg.record_recent_model(&resolved.provider_id, &resolved.id);
        cfg.normalize();
        if let Err(e) = save_config(cfg) {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed to save config: {e}"))
            );
            return ExitCode::from(1);
        }
        let lim = cfg.limits_for(&resolved.id);
        println!(
            "{} {}:{} ({}) — {} RPM / {} TPM",
            p.emerald("✓ Active model:"),
            p.cyan_cmd(&resolved.provider_id),
            p.cyan_cmd(&resolved.display_name),
            resolved.id,
            lim.rpm,
            lim.tpm
        );
        if load_provider_api_key(&resolved.provider_id).is_none()
            && resolved.provider != ProviderKind::OpenAiCompatible
        {
            println!(
                "{}",
                p.amber(&format!(
                    "  Note: no API key set for '{}'. Run `/connect {}`.",
                    resolved.provider_id, resolved.provider_id
                ))
            );
        }
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "{}",
            p.crimson("[terminos] invalid model choice. Run `/model` to list options or `/model add ...`.")
        );
        ExitCode::from(1)
    }
}

pub fn handle_ecc_item_cmd(
    p: &Palette,
    store: &mut MemoryStore,
    kind: &str,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let parts: Vec<&str> = arg.split_whitespace().collect();
    let sub = parts.first().copied().unwrap_or("list");

    match sub {
        "list" => {
            let items = store.list_ecc_items(Some(kind), 35);
            out.push(p.steel_bold(&format!("Indexed ECC {kind}s (showing {}):", items.len())));
            for it in items {
                let state = if it.enabled { "on " } else { "off" };
                out.push(format!(
                    "  [{}|{}] {} — {}",
                    state,
                    it.source_scope,
                    p.cyan_cmd(&it.name),
                    p.slate(&it.description)
                ));
            }
            if out.len() == 1 {
                out.push(p.slate("  (none indexed yet)"));
            }
        }
        "search" => {
            let q = parts.get(1..).map(|s| s.join(" ")).unwrap_or_default();
            let hits = store.search_ecc_items(Some(kind), &q, 20);
            out.push(p.steel_bold(&format!("Matching {kind}s for '{q}':")));
            for it in hits {
                out.push(format!(
                    "  {} — {}",
                    p.cyan_cmd(&it.name),
                    p.slate(&it.description)
                ));
            }
        }
        "load" => {
            let name = parts.get(1).copied().unwrap_or("");
            match load_ecc_item_body(store, kind, name) {
                Ok(body) => {
                    for line in body.lines().take(60) {
                        out.push(line.to_string());
                    }
                }
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "add" => {
            let name = parts.get(1).copied().unwrap_or("");
            let src = parts.get(2).copied();
            match add_custom_item(store, kind, name, src) {
                Ok(msg) => out.push(p.emerald(&msg)),
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "enable" | "disable" => {
            let name = parts.get(1).copied().unwrap_or("");
            let en = sub == "enable";
            match store.toggle_ecc_item(kind, name, en) {
                Ok(0) => out.push(p.amber(&format!("{kind} '{name}' not found."))),
                Ok(_) => out.push(p.emerald(&format!(
                    "✓ {kind} '{name}' {}",
                    if en { "enabled" } else { "disabled" }
                ))),
                Err(e) => out.push(p.crimson(&format!("DB error: {e}"))),
            }
        }
        _ => {
            out.push(p.slate(&format!(
                "Usage: /{kind} [list|search <q>|load <name>|add <name> [src_file]|enable <name>|disable <name>]"
            )));
        }
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_plugin_cmd(
    p: &Palette,
    store: &mut MemoryStore,
    cwd: &Path,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let parts: Vec<&str> = arg.split_whitespace().collect();
    let sub = parts.first().copied().unwrap_or("list");

    match sub {
        "list" => {
            let _ = sync_ecc_index(store, cwd);
            let plugins = store.list_ecc_plugins();
            out.push(p.steel_bold("Discovered ECC & Antigravity Plugins:"));
            for pl in plugins {
                let state = if pl.enabled {
                    p.emerald("enabled")
                } else {
                    p.amber("disabled")
                };
                out.push(format!(
                    "  {} [{}] — {}",
                    p.cyan_cmd(&pl.name),
                    state,
                    p.slate(&pl.path)
                ));
            }
        }
        "add" => {
            let src = parts.get(1).copied().unwrap_or("");
            match add_plugin_from_source(store, src) {
                Ok(msg) => out.push(p.emerald(&msg)),
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "enable" | "disable" => {
            let name = parts.get(1).copied().unwrap_or("");
            let en = sub == "enable";
            match store.toggle_ecc_plugin(name, en) {
                Ok(0) => out.push(p.amber(&format!("Plugin '{name}' not found."))),
                Ok(_) => out.push(p.emerald(&format!(
                    "✓ Plugin '{name}' {}",
                    if en { "enabled" } else { "disabled" }
                ))),
                Err(e) => out.push(p.crimson(&format!("Failed toggling plugin: {e}"))),
            }
        }
        "sync" => {
            let c = sync_ecc_index(store, cwd);
            out.push(p.emerald(&format!(
                "✓ Synced ECC index: {} plugins, {} skills, {} rules, {} agents, {} workflows",
                c.plugins, c.skills, c.rules, c.agents, c.workflows
            )));
        }
        _ => out.push(p.slate(
            "Usage: /plugin [list|sync|add <local_dir|git_url>|enable <name>|disable <name>]",
        )),
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_hooks_cmd(p: &Palette, cfg: &mut Config, cwd: &Path, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    match arg.trim().to_ascii_lowercase().as_str() {
        "enable" => {
            cfg.external_hooks_enabled = true;
            let _ = save_config(cfg);
            out.push(p.emerald("✓ External hooks.json runner enabled."));
        }
        "disable" => {
            cfg.external_hooks_enabled = false;
            let _ = save_config(cfg);
            out.push(p.amber(
                "✓ External hooks.json runner disabled (native Rust guardrails remain active).",
            ));
        }
        _ => out.extend(describe_hooks(cfg, cwd)),
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_mcp_cmd(p: &Palette, cwd: &Path, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let parts: Vec<&str> = arg.split_whitespace().collect();
    let sub = parts.first().copied().unwrap_or("list");

    match sub {
        "list" => {
            let servers = load_all_mcp_servers(cwd);
            out.push(p.steel_bold(&format!("Configured MCP Servers ({}):", servers.len())));
            for s in servers {
                let state = if s.config.disabled { p.amber("disabled") } else { p.emerald("active") };
                out.push(format!(
                    "  {} [{}|{}|{}] — {}",
                    p.cyan_cmd(&s.name),
                    state,
                    s.config.transport_label(),
                    s.source,
                    p.slate(&s.config.target_summary())
                ));
            }
        }
        "add" => {
            if parts.len() < 3 {
                out.push(p.crimson("Usage: /mcp add <name> <url_or_command> [args...]"));
            } else {
                let extra: Vec<String> = parts[3..].iter().map(|s| s.to_string()).collect();
                match add_mcp_server(parts[1], parts[2], &extra) {
                    Ok(msg) => out.push(p.emerald(&msg)),
                    Err(e) => out.push(p.crimson(&e)),
                }
            }
        }
        "enable" | "disable" => {
            let name = parts.get(1).copied().unwrap_or("");
            match toggle_mcp_server(name, sub == "enable") {
                Ok(msg) => out.push(p.emerald(&msg)),
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "remove" => {
            let name = parts.get(1).copied().unwrap_or("");
            match remove_mcp_server(name) {
                Ok(msg) => out.push(p.emerald(&msg)),
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "test" => {
            let name = parts.get(1).copied().unwrap_or("");
            let servers = load_all_mcp_servers(cwd);
            if let Some(s) = servers.into_iter().find(|s| s.name.eq_ignore_ascii_case(name)) {
                match list_mcp_tools(&s.config) {
                    Ok(tools) => {
                        out.push(p.emerald(&format!(
                            "✓ MCP server '{}' reachable ({} tools):",
                            s.name,
                            tools.len()
                        )));
                        for t in tools.into_iter().take(15) {
                            out.push(format!("    - {}: {}", p.cyan_cmd(&t.name), p.slate(&t.description)));
                        }
                    }
                    Err(e) => out.push(p.crimson(&format!("MCP test failed: {e}"))),
                }
            } else {
                out.push(p.amber(&format!("MCP server '{name}' not found.")));
            }
        }
        _ => out.push(p.slate("Usage: /mcp [list|add <name> <cmd|url> [args]|test <name>|enable <name>|disable <name>|remove <name>]")),
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_security_scan_cmd(p: &Palette, cwd: &Path) -> Vec<String> {
    let report = run_zero_skip_security_scan(cwd);
    let mut lines = report.format_lines("Zero-Skip Security Audit (/security-scan)");
    lines.push(format!(
        "  Gate verdict: {}",
        if report.passed() {
            "PASS"
        } else {
            "BLOCKED (CRITICAL/HIGH findings)"
        }
    ));
    let mut styled = Vec::with_capacity(lines.len());
    for l in lines {
        let s = if l.contains("[CRITICAL]") || l.contains("[HIGH]") {
            p.crimson(&l)
        } else if l.contains("[MEDIUM]") {
            p.amber(&l)
        } else if l.contains("[PASS]") {
            p.emerald(&l)
        } else {
            p.steel_bold(&l)
        };
        println!("{s}");
        styled.push(s);
    }
    styled
}

pub fn handle_a11y_audit_cmd(p: &Palette, cwd: &Path) -> Vec<String> {
    let report = run_accessibility_audit(cwd);
    let lines = report.format_lines("Accessibility Audit (/a11y-audit, WCAG 2.2 AA)");
    let mut styled = Vec::with_capacity(lines.len());
    for l in lines {
        let s = if l.contains("[HIGH]") {
            p.crimson(&l)
        } else if l.contains("[PASS]") {
            p.emerald(&l)
        } else {
            p.steel_bold(&l)
        };
        println!("{s}");
        styled.push(s);
    }
    styled
}

pub fn handle_eval_cmd(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cwd: &Path,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let parts: Vec<&str> = arg.split_whitespace().collect();
    let sub = parts.first().copied().unwrap_or("list");

    match sub {
        "init" => {
            let name = parts.get(1).copied().unwrap_or("baseline");
            match scaffold_eval_suite(cwd, name) {
                Ok(path) => {
                    out.push(p.emerald(&format!("✓ Created eval suite at {}", path.display())))
                }
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        "run" => {
            let name = parts.get(1).copied().unwrap_or("baseline");
            match load_eval_suite(cwd, name) {
                Ok(suite) => {
                    let rep = run_eval_suite(&suite, &cfg.active_model, cwd, store);
                    out.push(p.steel_bold(&format!(
                        "EVAL REPORT: {} (model: {}, trials: {})",
                        rep.suite_name, cfg.active_model, rep.trials
                    )));
                    out.push(format!(
                        "  passed: {}/{}  |  pass@1: {:.0}%  |  pass@k: {:.0}%  |  pass^k: {:.0}%  |  avg: {}ms",
                        rep.passed_trials,
                        rep.trials,
                        rep.pass_at_1 * 100.0,
                        rep.pass_at_k * 100.0,
                        rep.pass_pow_k * 100.0,
                        rep.avg_ms
                    ));
                    out.extend(rep.details);
                }
                Err(e) => out.push(p.crimson(&e)),
            }
        }
        _ => {
            let recent = store.list_recent_eval_runs(10);
            out.push(p.steel_bold("Recent Eval Runs (pass@1 / pass@k / pass^k):"));
            if recent.is_empty() {
                out.push(p.slate(
                    "  (no eval runs yet — run `/eval init baseline` then `/eval run baseline`)",
                ));
            } else {
                for r in recent {
                    out.push(format!(
                        "  {} [{}] trials={} pass@1={:.0}% pass@k={:.0}% pass^k={:.0}% ({}ms)",
                        p.cyan_cmd(&r.suite_name),
                        r.model_id,
                        r.trials,
                        r.pass_at_1 * 100.0,
                        r.pass_at_k * 100.0,
                        r.pass_pow_k * 100.0,
                        r.avg_ms
                    ));
                }
            }
        }
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_status_multi(
    p: &Palette,
    cfg: &Config,
    store: &MemoryStore,
    db_path: &Path,
    cwd: &Path,
) -> Vec<String> {
    let active = cfg.active_resolved_model();
    let lim = cfg.limits_for(&active.id);
    let rate_key = format!("{}:{}", active.provider_id, active.id);
    let (rpm_used, tpm_used) = current_usage(store.conn(), &rate_key);
    let masked_key = load_provider_api_key(&active.provider_id)
        .map(|k| mask_api_key(&k))
        .unwrap_or_else(|| "(not set)".to_string());
    let stats = store.stats(Some(db_path)).ok();
    let ecc = store.ecc_counts();
    let mcps = load_all_mcp_servers(cwd).len();

    let mut out = vec![
        p.steel_bold("terminOS Status"),
        format!(
            "  provider   : {} ({})",
            p.cyan_cmd(&active.provider_id),
            active.base_url
        ),
        format!(
            "  model      : {} ({})",
            p.cyan_cmd(&active.display_name),
            active.id
        ),
        format!(
            "  agent mode : {}  |  ui: {}  |  access: {}",
            p.cyan_cmd(cfg.agent_mode.display_name()),
            cfg.ui_mode.display_name(),
            p.amber(cfg.access_mode.display_name())
        ),
        format!(
            "  rate limit : {}/{} RPM · {}/{} TPM (60s window)",
            rpm_used, lim.rpm, tpm_used, lim.tpm
        ),
        format!("  api key    : {}", masked_key),
        format!(
            "  ecc index  : {} plugins, {} skills, {} rules, {} agents, {} workflows",
            ecc.plugins, ecc.skills, ecc.rules, ecc.agents, ecc.workflows
        ),
        format!("  mcp servers: {}", mcps),
        format!("  config     : {}", config_path().display()),
        format!("  credentials: {}", credentials_path().display()),
    ];
    if let Some(s) = stats {
        out.push(format!(
            "  memory     : {} episodes, {} tiny chunks ({} bytes) at {}",
            s.episode_count,
            s.chunk_count,
            s.db_bytes,
            db_path.display()
        ));
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn run_build_fix_quick(p: &Palette, cwd: &Path) -> Vec<String> {
    let cmd = if cwd.join("Cargo.toml").is_file() {
        "cargo check --all-targets"
    } else if cwd.join("package.json").is_file() {
        "npm run build"
    } else if cwd.join("go.mod").is_file() {
        "go build ./..."
    } else {
        ""
    };
    if cmd.is_empty() {
        let msg = p.amber("[build-fix] No Cargo.toml, package.json, or go.mod detected in cwd.");
        println!("{msg}");
        return vec![msg];
    }
    let header = p.steel_bold(&format!("[build-fix] Running `{cmd}`..."));
    println!("{header}");
    let mut out = vec![header];
    match executor::run_command(cmd, cwd) {
        Ok(res) if res.exit_code == 0 => {
            let ok = p.emerald("✓ Build check passed with 0 errors.");
            println!("{ok}");
            out.push(ok);
        }
        Ok(res) => {
            let fail = p.crimson(&format!(
                "✗ Build exited {}. Use `/build` + describe the error to auto-fix.",
                res.exit_code
            ));
            println!("{fail}");
            out.push(fail);
            if !res.stderr.is_empty() {
                out.push(res.stderr);
            }
        }
        Err(e) => {
            let err = p.crimson(&format!("Failed running `{cmd}`: {e}"));
            println!("{err}");
            out.push(err);
        }
    }
    out
}

pub fn run_system_design_workflow(
    p: &Palette,
    cfg: &mut Config,
    store: &mut MemoryStore,
    session: &mut AgentSession,
    cwd: &mut PathBuf,
    session_log: &str,
    raw_idea: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    cfg.agent_mode = AgentMode::SystemDesign;
    let _ = save_config(cfg);

    let mode_notice = p.steel_bold(
        "✓ Agent mode: SYSTEM DESIGN (Senior System Design Expert — low-cost, low-RAM, secure)",
    );
    println!("{mode_notice}");
    out.push(mode_notice);

    let mut idea = raw_idea.trim().to_string();
    if idea.is_empty() {
        let ask_q = p.cyan_cmd(
            "? What are you planning to build? (Describe your app, target users, and VPS/device constraints):",
        );
        println!("{ask_q}");
        out.push(ask_q);
        if io::stdin().is_terminal() {
            eprint!("  {} ", p.silver("›"));
            let _ = io::stderr().flush();
            if let Ok(line) = crate::tui::read_line_tty() {
                idea = line.trim().to_string();
            }
        }
    }

    if idea.is_empty() {
        let tip = p.amber(
            "  Provide your project idea (e.g. `/system-design multi-tenant SaaS API on a 1GB VPS`) to run the security scan and generate the System Design + Fundamentals Graph.",
        );
        println!("{tip}");
        out.push(tip);
        return out;
    }

    // Run zero-skip security scan first so findings feed directly into the system design
    let sec_lines = handle_security_scan_cmd(p, cwd);
    let sec_summary = sec_lines.join("\n");
    out.extend(sec_lines);

    let design_prompt = format!(
        "[SYSTEM DESIGN EXPERT WORKFLOW]\n\
         Project to build: {idea}\n\n\
         PRE-DESIGN SECURITY SCAN (/security-scan):\n{sec_summary}\n\n\
         INSTRUCTIONS:\n\
         1. Use `todo_write` and `set_working_phase` to track your design steps.\n\
         2. Actively use tools (`glob`, `grep`, `read_file`, `security_scan`, `load_skill`, `run_subagent`, `mcp_call`) to inspect the workspace, consult relevant skills/MCPs, and select the right tools/databases/caching/cloud primitives (not just shrinking code).\n\
         3. Design a production-grade System Design + Implementation Plan optimized for:\n\
            - Minimal VPS / device cost\n\
            - Minimal RAM, Storage, and CPU/Processing Power\n\
            - Defense-in-depth Security (mitigating any `/security-scan` findings)\n\
         4. Include a **System Design Fundamentals Graph** (Mermaid `flowchart` + rationale table) explicitly showing WHICH System Design fundamentals & tools were used and WHY each was chosen.\n\
         5. Save the complete document to `docs/SYSTEM_DESIGN.md` using `save_system_design`."
    );

    let agent_lines = run_harness_agent(p, cfg, store, session, cwd, session_log, &design_prompt);
    out.extend(agent_lines);
    out
}

pub fn handle_settings_cmd(p: &Palette, cfg: &mut Config, cwd: &Path, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = arg.trim();
    if !trimmed.is_empty() {
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let key = parts.next().unwrap_or("").to_ascii_lowercase();
        let val = parts.next().unwrap_or("").trim();
        match key.as_str() {
            "1" | "ui" | "theme" => return handle_ui_cmd(p, cfg, val),
            "2" | "mode" => {
                match val.to_ascii_lowercase().as_str() {
                    "plan" => cfg.agent_mode = AgentMode::Plan,
                    "build" => cfg.agent_mode = AgentMode::Build,
                    "system-design" | "system_design" | "design" => {
                        cfg.agent_mode = AgentMode::SystemDesign
                    }
                    _ => cfg.agent_mode = cfg.agent_mode.toggle(),
                }
                let _ = save_config(cfg);
                let msg = p.emerald(&format!("✓ Agent mode: {}", cfg.agent_mode.display_name()));
                println!("{msg}");
                out.push(msg);
                return out;
            }
            "3" | "model" => {
                let _ = handle_model_cmd_multi(p, cfg, val, true);
                return out;
            }
            "4" | "key" | "keys" | "connect" => return handle_connect_cmd(p, val),
            "5" | "access" => {
                if let Some(m) = crate::config::resolve_access_choice(val) {
                    cfg.access_mode = m;
                } else {
                    cfg.access_mode = match cfg.access_mode {
                        crate::config::AccessMode::Ask => crate::config::AccessMode::AutoPilot,
                        crate::config::AccessMode::AutoPilot => crate::config::AccessMode::Ask,
                    };
                }
                let _ = save_config(cfg);
                let msg = p.emerald(&format!(
                    "✓ Access mode: {}",
                    cfg.access_mode.display_name()
                ));
                println!("{msg}");
                out.push(msg);
                return out;
            }
            "6" | "contrast" => return handle_ui_cmd(p, cfg, "contrast"),
            "7" | "hooks" => {
                let target = if val.is_empty() {
                    if cfg.external_hooks_enabled {
                        "disable"
                    } else {
                        "enable"
                    }
                } else {
                    val
                };
                return handle_hooks_cmd(p, cfg, cwd, target);
            }
            _ => {}
        }
    }

    let active = cfg.active_resolved_model();
    let has_key = load_provider_api_key(&active.provider_id).is_some();
    out.push(p.steel_bold("terminOS Settings:"));
    out.push(format!(
        "  1) UI Layout      : {} (terminos/stock | opencode | minimal | split | custom)",
        p.cyan_cmd(cfg.ui_mode.display_name())
    ));
    out.push(format!(
        "  2) Agent Mode     : {} (PLAN | BUILD | SYSTEM DESIGN)",
        p.cyan_cmd(cfg.agent_mode.display_name())
    ));
    out.push(format!(
        "  3) Active Model   : {}:{}",
        p.cyan_cmd(&active.provider_id),
        p.cyan_cmd(&active.display_name)
    ));
    out.push(format!(
        "  4) API Key        : {}",
        if has_key {
            p.emerald("configured (chmod 600)")
        } else {
            p.amber("not set (/connect)")
        }
    ));
    out.push(format!(
        "  5) Access Mode    : {}",
        p.amber(cfg.access_mode.display_name())
    ));
    out.push(format!(
        "  6) High Contrast  : {}",
        if cfg.high_contrast { "ON" } else { "OFF" }
    ));
    out.push(format!(
        "  7) External Hooks : {}",
        if cfg.external_hooks_enabled {
            "ON"
        } else {
            "OFF"
        }
    ));
    out.push(p.slate(
        "  Tip: `/settings <1-7>` or `/settings ui <terminos|opencode|minimal|split|custom>`",
    ));
    for l in &out {
        println!("{l}");
    }

    if io::stdin().is_terminal() {
        eprint!("{}", p.silver("Select setting [1-7] (Enter to close): "));
        let _ = io::stderr().flush();
        if let Ok(choice) = crate::tui::read_line_tty() {
            let c = choice.trim();
            if !c.is_empty() {
                return handle_settings_cmd(p, cfg, cwd, c);
            }
        }
    }
    out
}

pub fn cycle_recent_model(p: &Palette, cfg: &mut Config, reverse: bool) -> Vec<String> {
    let mut candidates = cfg.recent_models.clone();
    for m in list_all_models(&cfg.custom_models).into_iter().take(6) {
        let key = format!("{}:{}", m.provider_id, m.id);
        if !candidates.contains(&key) {
            candidates.push(key);
        }
    }
    if candidates.is_empty() {
        return Vec::new();
    }
    let cur = format!("{}:{}", cfg.active_provider, cfg.active_model);
    let pos = candidates.iter().position(|c| c == &cur).unwrap_or(0);
    let next_idx = if reverse {
        (pos + candidates.len() - 1) % candidates.len()
    } else {
        (pos + 1) % candidates.len()
    };
    let next_choice = &candidates[next_idx];
    let _ = apply_multi_model_selection(p, cfg, next_choice);
    vec![p.cyan_cmd(&format!("✓ Switched model (F2) -> {next_choice}"))]
}

pub fn handle_themes_cmd(p: &Palette, cfg: &mut Config, arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = arg.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        out.push(p.steel_bold("terminOS Surface Themes (/themes <name>):"));
        for (name, desc) in BUILTIN_THEME_PRESETS {
            let mark = if cfg.theme_preset.eq_ignore_ascii_case(name) {
                p.emerald("* active")
            } else {
                p.slate(" ")
            };
            out.push(format!(
                "  {mark} {:<18} — {}",
                p.cyan_cmd(name),
                p.slate(desc)
            ));
        }
        out.push(p.slate(&format!(
            "  Composer surface: {} (`/themes transparent` or `/themes slate`)",
            match cfg.theme_surface {
                ThemeSurface::SlatePill => "slate pill",
                ThemeSurface::TransparentBorderless => "100% transparent",
            }
        )));
    } else if matches!(trimmed.as_str(), "transparent" | "stock-transparent") {
        cfg.theme_preset = "stock-transparent".to_string();
        cfg.theme_surface = ThemeSurface::TransparentBorderless;
        let _ = save_config(cfg);
        out.push(p.emerald("✓ Theme set to 100% transparent borderless (zero background fills)."));
    } else if matches!(trimmed.as_str(), "slate" | "stock") {
        cfg.theme_preset = "stock".to_string();
        cfg.theme_surface = ThemeSurface::SlatePill;
        let _ = save_config(cfg);
        out.push(
            p.emerald("✓ Theme set to Stock (transparent canvas + subtle composer slate pill)."),
        );
    } else if BUILTIN_THEME_PRESETS.iter().any(|(n, _)| *n == trimmed) {
        cfg.theme_preset = trimmed.clone();
        cfg.theme_surface = ThemeSurface::SlatePill;
        let _ = save_config(cfg);
        out.push(p.emerald(&format!("✓ Active theme preset: {trimmed}")));
    } else {
        out.push(p.crimson("[themes] unknown preset. Run `/themes` to see built-in presets."));
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_session_cmd(
    p: &Palette,
    store: &MemoryStore,
    agent_session: &mut AgentSession,
    cfg: &Config,
    cwd: &Path,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut parts = arg.split_whitespace();
    let sub = parts.next().unwrap_or("list");
    let rest = parts.collect::<Vec<_>>().join(" ");

    match sub {
        "list" | "ls" => {
            let list = session::list_sessions(store.conn(), 20);
            out.push(p.steel_bold(&format!("Saved Sessions (active: {}):", agent_session.id)));
            if list.is_empty() {
                out.push(p.slate("  (no saved sessions yet)"));
            } else {
                for s in list {
                    let active = if s.id == agent_session.id { "*" } else { " " };
                    out.push(format!(
                        "  {} {}  {}  ({} turns, {} tok, {}:{})",
                        p.emerald(active),
                        p.cyan_cmd(&s.id),
                        p.silver(&s.title),
                        s.turn_count,
                        s.total_tokens,
                        s.provider,
                        s.model
                    ));
                }
            }
        }
        "resume" | "load" | "switch" => {
            if let Some(found) = session::find_session(store.conn(), &rest) {
                let msgs = session::load_messages(store.conn(), &found.id, 60);
                agent_session.id = found.id.clone();
                agent_session.messages = msgs
                    .iter()
                    .map(|m| {
                        if m.role == "assistant" {
                            ChatMessage::assistant(m.content.clone(), Vec::new())
                        } else {
                            ChatMessage::user(m.content.clone())
                        }
                    })
                    .collect();
                out.push(p.emerald(&format!(
                    "✓ Resumed session '{}' ({}, {} messages loaded)",
                    found.id,
                    found.title,
                    agent_session.messages.len()
                )));
            } else {
                out.push(p.amber(&format!("[session] session '{rest}' not found.")));
            }
        }
        "fork" => match session::fork_session(store.conn(), &agent_session.id, cwd, cfg) {
            Ok(new_id) => {
                agent_session.id = new_id.clone();
                out.push(p.emerald(&format!("✓ Forked active session -> {new_id}")));
            }
            Err(e) => out.push(p.crimson(&format!("[session] fork failed: {e}"))),
        },
        "rename" => {
            if rest.trim().is_empty() {
                out.push(p.amber("Usage: /session rename <new title>"));
            } else {
                let _ = session::ensure_session_exists(store.conn(), &agent_session.id, cwd, cfg);
                session::rename_session(store.conn(), &agent_session.id, &rest);
                out.push(p.emerald(&format!("✓ Renamed session -> {}", rest.trim())));
            }
        }
        "delete" | "rm" => {
            if let Some(found) = session::find_session(store.conn(), &rest) {
                session::delete_session(store.conn(), &found.id);
                out.push(p.emerald(&format!("✓ Deleted session {}", found.id)));
            } else {
                out.push(p.amber(&format!("[session] session '{rest}' not found.")));
            }
        }
        "export" => {
            let target_id = if rest.is_empty() {
                agent_session.id.clone()
            } else {
                session::find_session(store.conn(), rest.split_whitespace().next().unwrap_or(""))
                    .map(|s| s.id)
                    .unwrap_or_else(|| agent_session.id.clone())
            };
            if let Some(json) = session::export_session_json(store.conn(), &target_id) {
                let fname = format!("{target_id}.json");
                if std::fs::write(&fname, &json).is_ok() {
                    out.push(p.emerald(&format!("✓ Exported session {target_id} -> {fname}")));
                } else {
                    out.push(json);
                }
            } else {
                out.push(p.amber("[session] nothing to export for this session yet."));
            }
        }
        "import" => {
            if let Ok(raw) = std::fs::read_to_string(rest.trim()) {
                match session::import_session_json(store.conn(), &raw, cwd) {
                    Ok(new_id) => {
                        agent_session.id = new_id.clone();
                        out.push(p.emerald(&format!("✓ Imported & activated session {new_id}")));
                    }
                    Err(e) => out.push(p.crimson(&format!("[session] {e}"))),
                }
            } else {
                out.push(p.crimson("Usage: /session import <path/to/session.json>"));
            }
        }
        _ => {
            out.push(p.slate(
                "Usage: /session [list|resume <id>|fork|rename <title>|delete <id>|export|import <file>]",
            ));
        }
    }

    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_stats_cmd(
    p: &Palette,
    cfg: &Config,
    store: &MemoryStore,
    db_path: &Path,
    agent_session: &AgentSession,
) -> Vec<String> {
    let active = cfg.active_resolved_model();
    let limits = cfg.limits_for(&active.id);
    let rate_key = if active.provider_id == "gemini" {
        active.id.clone()
    } else {
        format!("{}:{}", active.provider_id, active.id)
    };
    let (rpm_used, tpm_used) = current_usage(store.conn(), &rate_key);
    let stats = session::usage_stats(store.conn());
    let mem = store.stats(Some(db_path)).ok();
    let mut out = vec![
        p.steel_bold("terminOS Telemetry & Usage Stats:"),
        format!("  Active Session  : {}", p.cyan_cmd(&agent_session.id)),
        format!(
            "  UI / Mode       : {} | {}",
            cfg.ui_mode.display_name(),
            cfg.agent_mode.display_name()
        ),
        format!(
            "  Active Model    : {}:{} ({rpm_used}/{limits_rpm} RPM, {tpm_used}/{limits_tpm} TPM)",
            active.provider_id,
            active.display_name,
            limits_rpm = limits.rpm,
            limits_tpm = limits.tpm
        ),
        format!("  Process Memory  : {}", p.emerald(&format_rss_badge())),
        format!(
            "  Sessions / Msgs : {} sessions, {} messages, {} file checkpoints",
            stats.session_count, stats.message_count, stats.snapshot_count
        ),
        format!("  Total Tokens    : {}", stats.total_tokens),
        format!(
            "  SQLite Storage  : {} KB",
            mem.map(|m| m.db_bytes / 1024).unwrap_or(0)
        ),
    ];
    if !stats.model_breakdown.is_empty() {
        out.push(p.slate("  Top Models:"));
        for (m_id, tok, calls) in stats.model_breakdown.iter().take(5) {
            out.push(format!("    - {m_id}: {calls} calls, {tok} tokens"));
        }
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_timeline_cmd(p: &Palette, store: &MemoryStore, session_id: &str) -> Vec<String> {
    let msgs = session::load_messages(store.conn(), session_id, 40);
    let mut out = vec![p.steel_bold(&format!("Session Timeline ({session_id}):"))];
    if msgs.is_empty() {
        out.push(p.slate("  (no recorded messages in this session yet)"));
    } else {
        for (idx, m) in msgs.iter().enumerate() {
            let preview: String = m
                .content
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(78)
                .collect();
            let role_tag = if m.role == "user" {
                p.cyan_cmd("USER")
            } else {
                p.emerald("ASST")
            };
            out.push(format!("  {:>2}. [{}] {}", idx + 1, role_tag, preview));
        }
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_init_cmd(p: &Palette, cwd: &Path) -> Vec<String> {
    let target = cwd.join("AGENTS.md");
    let mut out = Vec::new();
    if target.exists() {
        out.push(p.amber(&format!(
            "AGENTS.md already exists at {} (leaving untouched).",
            target.display()
        )));
    } else {
        let project_name = cwd
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("project");
        let stack = if cwd.join("Cargo.toml").exists() {
            "Rust (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`)"
        } else if cwd.join("package.json").exists() {
            "Node.js / TypeScript (`npm test`, lint & build)"
        } else if cwd.join("pyproject.toml").exists() {
            "Python (`pytest`, ruff/mypy)"
        } else {
            "General workspace"
        };
        let template = format!(
            "# {project_name} Agent Guide\n\n\
             ## Stack & Verification\n\
             - Detected stack: {stack}\n\
             - Always run automated tests & static checks after edits.\n\n\
             ## Working Agreements\n\
             - Plan before editing large subsystems (`Shift+Tab` to switch between `Plan`, `Build`, and `System Design`).\n\
             - Keep resource usage lean and never commit API keys or secrets.\n"
        );
        match std::fs::write(&target, template) {
            Ok(()) => out.push(p.emerald(&format!("✓ Created starter {}", target.display()))),
            Err(e) => out.push(p.crimson(&format!("[init] failed writing AGENTS.md: {e}"))),
        }
    }
    for l in &out {
        println!("{l}");
    }
    out
}

pub fn handle_copy_cmd(p: &Palette, agent_session: &AgentSession) -> Vec<String> {
    let last_reply = agent_session
        .messages
        .iter()
        .rev()
        .find(|m| matches!(m.role, ChatRole::Assistant) && !m.text.trim().is_empty())
        .map(|m| m.text.trim().to_string());

    let Some(text) = last_reply else {
        let msg = p.amber("[copy] no assistant reply in the active session yet.");
        println!("{msg}");
        return vec![msg];
    };

    // Standard OSC 52 terminal clipboard escape + best-effort native helper
    let b64 = base64_encode(text.as_bytes());
    let mut stdout = io::stdout().lock();
    let _ = write!(stdout, "\x1b]52;c;{b64}\x07");
    let _ = stdout.flush();

    #[cfg(target_os = "linux")]
    let _ = try_pipe_clipboard("wl-copy", &[], &text)
        || try_pipe_clipboard("xclip", &["-selection", "clipboard"], &text);
    #[cfg(windows)]
    let _ = try_pipe_clipboard("clip", &[], &text);

    let msg = p.emerald(&format!(
        "✓ Copied last reply ({} chars) to clipboard.",
        text.chars().count()
    ));
    println!("{msg}");
    vec![msg]
}

fn try_pipe_clipboard(cmd: &str, args: &[&str], text: &str) -> bool {
    let Ok(mut child) = std::process::Command::new(cmd)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(ref mut stdin) = child.stdin {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn handle_editor_cmd(p: &Palette, initial_draft: &str) -> Option<String> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::env::var("EDITOR")
                .ok()
                .filter(|s| !s.trim().is_empty())
        })
        .unwrap_or_else(|| {
            if cfg!(windows) {
                "notepad".to_string()
            } else {
                "nano".to_string()
            }
        });
    let tmp = std::env::temp_dir().join(format!("terminos_prompt_{}.md", std::process::id()));
    if std::fs::write(&tmp, initial_draft).is_err() {
        eprintln!(
            "{}",
            p.crimson("[editor] failed creating temporary draft file.")
        );
        return None;
    }
    let mut parts = editor.split_whitespace();
    let bin = parts.next().unwrap_or("nano");
    let extra: Vec<&str> = parts.collect();
    let status = std::process::Command::new(bin)
        .args(&extra)
        .arg(&tmp)
        .status();
    let res = match status {
        Ok(s) if s.success() => std::fs::read_to_string(&tmp).ok(),
        Ok(_) => {
            eprintln!(
                "{}",
                p.amber("[editor] editor exited with non-zero status.")
            );
            None
        }
        Err(e) => {
            eprintln!(
                "{}",
                p.crimson(&format!("[editor] failed launching {bin}: {e}"))
            );
            None
        }
    };
    let _ = std::fs::remove_file(&tmp);
    res.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn handle_btw_cmd(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    question: &str,
) -> Vec<String> {
    if question.trim().is_empty() {
        let msg = p.amber("Usage: /btw <quick side question>");
        println!("{msg}");
        return vec![msg];
    }
    let mut temp_cfg = cfg.clone();
    temp_cfg.agent_mode = AgentMode::Plan;
    let mut temp_session = AgentSession::new();
    let side_note = p.cyan_cmd("[btw side-question — session context untouched]");
    println!("{side_note}");
    let mut lines = vec![side_note];
    lines.extend(run_harness_agent(
        p,
        &mut temp_cfg,
        store,
        &mut temp_session,
        cwd,
        "",
        question,
    ));
    let _ = session::delete_session(store.conn(), &temp_session.id);
    lines
}

pub fn handle_diff_cmd(
    p: &Palette,
    store: &MemoryStore,
    session_id: &str,
    cwd: &Path,
) -> Vec<String> {
    let diff = snapshot::build_workspace_diff(cwd, store.conn(), Some(session_id));
    tui::run_diff_pager(p, &diff);
    vec![p.slate("[diff] closed diff viewer.")]
}

pub fn print_help_multi(p: &Palette) -> Vec<String> {
    let title = if cfg!(windows) {
        "terminOS — Low-RAM Rust Agentic Harness (Windows Native)"
    } else {
        "terminOS — Low-RAM Rust Agentic Harness (Linux/POSIX)"
    };
    let lines = vec![
        p.steel_bold(title),
        "Modes, Keybinds & UI:".to_string(),
        "  Shift+Tab / Ctrl+X a  Cycle agent mode (Plan -> Build -> System Design)".to_string(),
        "  Ctrl+P / `/`          Open Command Palette or upward slash suggestions".to_string(),
        "  Ctrl+X <key>          Leader chords: m(model) n(new) l(sessions) u(undo) r(redo) d(diff) e(editor) c(compact) s(stats) t(themes) y(copy)".to_string(),
        "  F2 / Shift+F2         Cycle recently used models | Ctrl+J / Shift+Enter newline | Ctrl+S stash".to_string(),
        "  /settings             Open interactive Settings (UI, mode, model, keys, access)".to_string(),
        "  /plan [task]          Switch to PLAN mode (read-only + Gate 1 approval)".to_string(),
        "  /build [task]         Switch to BUILD mode (read/write/exec)".to_string(),
        "  /system-design [idea] System Design Expert: intake -> /security-scan -> low-cost/RAM design + graph".to_string(),
        "  /ui [mode|template]   Switch UI: terminos (stock) | opencode | minimal | split | custom".to_string(),
        "  /themes [preset]      Switch surface theme: stock | stock-transparent | opencode-slate | nord | emerald-steel".to_string(),
        "  /model [choice|add]   Choose or add models (Gemini, Anthropic, OpenAI, Custom)".to_string(),
        "  /connect [provider]   Save per-provider API key securely (chmod 600)".to_string(),
        "  /access [1|2]         Switch between Ask (Y/N) and Auto Pilot".to_string(),
        "Sessions, Checkpoints & Tools:".to_string(),
        "  /new  /session [...]  Start, list, resume, fork, rename, export, or import sessions".to_string(),
        "  /undo  /redo  /diff   Revert or reapply turn edits and view diffs".to_string(),
        "  /editor  /btw  /copy  Open $EDITOR, ask side-question, or copy last reply".to_string(),
        "  /stats  /timeline     Token, RPM/TPM, live RAM stats & session timeline".to_string(),
        "  /init                 Scaffold AGENTS.md in workspace".to_string(),
        "Plugins, Skills & MCP:".to_string(),
        "  /plugin [list|add|..] Manage plugins".to_string(),
        "  /skill  /rule  /agent /workflow   Search, load, add, or toggle harness components".to_string(),
        "  /hooks [list|enable|disable]      Inspect/toggle lifecycle hooks".to_string(),
        "  /mcp [list|add|test|enable|..]    Manage stdio/HTTP MCP servers".to_string(),
        "Verification, Security & Release:".to_string(),
        "  /orch-add-feature <task>  Run Research -> Plan -> TDD -> Review -> Security pipeline".to_string(),
        "  /tdd <task>               Run Test-Driven Development workflow".to_string(),
        "  /build-fix                Run build verification".to_string(),
        "  /code-review              Review current workspace changes".to_string(),
        "  /security-scan            Run zero-skip security audit".to_string(),
        "  /a11y-audit               Run WCAG 2.2 AA accessibility audit".to_string(),
        "  /eval [init|run|list]     Run capability/regression evals (pass@k / pass^k)".to_string(),
        "  /pr                       Run security check + GitHub PR flow".to_string(),
        "  /compact /status /memory /history /stash /clear /clear-memory /help /exit".to_string(),
        "Subagents & Split Panes:".to_string(),
        "  /subagent [...]       Open split pane, spawn parallel subagents, or switch tabs".to_string(),
        "  /rate-limit [N]       Show or set subagent shared RPM cap (default 10 RPM)".to_string(),
        "  Ctrl+\\ / Ctrl+] / Ctrl+G   Toggle split pane / cycle tabs / focus subagent input | Drag │ resize".to_string(),
    ];
    for l in &lines {
        println!("{l}");
    }
    lines
}

pub fn handle_rate_limit_cmd(
    p: &Palette,
    cfg: &mut Config,
    store: &MemoryStore,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = arg.trim();
    if !trimmed.is_empty() {
        if let Ok(n) = trimmed.parse::<u32>() {
            cfg.subagent_rpm_cap = n;
            let _ = save_config(cfg);
            let msg = if n == 0 {
                p.emerald("✓ Subagent RPM cap removed (uses full model RPM limit).")
            } else {
                p.emerald(&format!(
                    "✓ Subagent RPM cap set to {n} RPM (shared across main agent & subagent tabs)."
                ))
            };
            println!("{msg}");
            out.push(msg);
            return out;
        }
        let err = p.amber(
            "[rate-limit] Usage: /rate-limit [N]  (e.g. /rate-limit 10, or 0 for model max)",
        );
        println!("{err}");
        out.push(err);
        return out;
    }

    let model = cfg.active_resolved_model();
    let base_lim = cfg.limits_for(&model.id);
    let sub_lim = cfg.effective_subagent_limits(&model.id);
    let rate_key = format!("{}:{}", model.provider_id, model.id);
    let (rpm_used, tpm_used) = current_usage(store.conn(), &rate_key);
    let lines = [
        p.steel_bold("Rate Limit Budget:"),
        format!(
            "  Active model   : {} ({}) — {rpm_used}/{} RPM · {tpm_used}/{} TPM",
            model.display_name, model.provider_id, base_lim.rpm, base_lim.tpm
        ),
        format!(
            "  Subagent cap   : {} RPM (effective subagent budget: {} RPM; `/rate-limit <N>` to change)",
            if cfg.subagent_rpm_cap == 0 {
                "unlimited (model max)".to_string()
            } else {
                cfg.subagent_rpm_cap.to_string()
            },
            sub_lim.rpm
        ),
    ];
    for l in lines {
        println!("{l}");
        out.push(l);
    }
    out
}

pub fn handle_subagent_cmd(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    arg: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = arg.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("toggle")
        || trimmed.eq_ignore_ascii_case("open")
    {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        if h.tabs.is_empty() {
            let msg = p.slate("[subagent] No subagent tabs yet. Use `/subagent spawn <role> <task>`, `/subagent parallel role1:task1 | role2:task2`, or ask the AI to delegate.");
            println!("{msg}");
            out.push(msg);
        } else {
            h.pane_open = if trimmed.eq_ignore_ascii_case("open") {
                true
            } else {
                !h.pane_open
            };
            h.version += 1;
            let state = if h.pane_open { "opened" } else { "hidden" };
            let msg = p.emerald(&format!(
                "✓ Subagent split pane {state} ({} tab(s), Ctrl+\\ toggle, drag │ to resize).",
                h.tabs.len()
            ));
            println!("{msg}");
            out.push(msg);
        }
        return out;
    }

    if trimmed.eq_ignore_ascii_case("close") || trimmed.eq_ignore_ascii_case("hide") {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        h.pane_open = false;
        h.version += 1;
        let msg = p.slate("[subagent] Hidden split pane (tabs preserved; Ctrl+\\ to reopen).");
        println!("{msg}");
        out.push(msg);
        return out;
    }

    if trimmed.eq_ignore_ascii_case("list") {
        let h = hub().lock().unwrap_or_else(|e| e.into_inner());
        if h.tabs.is_empty() {
            let msg = p.slate("  (no subagent tabs yet)");
            println!("{msg}");
            out.push(msg);
            return out;
        }
        let hdr = p.steel_bold("Subagent Tabs:");
        println!("{hdr}");
        out.push(hdr);
        for (i, t) in h.tabs.iter().enumerate() {
            let mark = if i == h.active_tab { "*" } else { " " };
            let st = match t.status {
                SubagentStatus::Running => "running",
                SubagentStatus::WaitingLimit { .. } => "waiting-limit",
                SubagentStatus::Done => "done",
                SubagentStatus::Failed => "failed",
            };
            let line = format!(
                " {mark} [{i}] {} ({}) · {} · {}/{} RPM · {st}",
                t.name, t.role, t.model_name, t.rpm_used, t.rpm_limit
            );
            println!("{line}");
            out.push(line);
        }
        return out;
    }

    if trimmed.eq_ignore_ascii_case("prev") {
        let ok = hub().lock().unwrap_or_else(|e| e.into_inner()).prev_tab();
        let msg = if ok {
            p.emerald("✓ Switched to previous subagent tab.")
        } else {
            p.slate("[subagent] No additional tabs to switch.")
        };
        println!("{msg}");
        out.push(msg);
        return out;
    }

    if trimmed.eq_ignore_ascii_case("next") {
        let ok = hub().lock().unwrap_or_else(|e| e.into_inner()).next_tab();
        let msg = if ok {
            p.emerald("✓ Switched to next subagent tab.")
        } else {
            p.slate("[subagent] No additional tabs to switch.")
        };
        println!("{msg}");
        out.push(msg);
        return out;
    }

    if let Some(q) = trimmed.strip_prefix("tab ") {
        let ok = hub()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .select_tab_query(q);
        let msg = if ok {
            p.emerald(&format!("✓ Switched subagent tab to `{}`.", q.trim()))
        } else {
            p.amber(&format!("[subagent] No tab matching `{}`.", q.trim()))
        };
        println!("{msg}");
        out.push(msg);
        return out;
    }

    if let Some(spec) = trimmed.strip_prefix("parallel ") {
        let mut reqs = Vec::new();
        for seg in spec.split('|') {
            let s = seg.trim();
            if s.is_empty() {
                continue;
            }
            let (left, task) = s.split_once(':').unwrap_or(("deep-coder", s));
            let (role, name) = if let Some((r, n)) = left.trim().split_once('@') {
                (r.trim(), Some(n.trim().to_string()))
            } else {
                (left.trim(), None)
            };
            reqs.push(SubagentRequest {
                name,
                role: role.to_string(),
                task: task.trim().to_string(),
                model: None,
                allow_writes: cfg.agent_mode != AgentMode::Plan,
            });
        }
        if reqs.is_empty() {
            let err = p.amber(
                "[subagent] Usage: /subagent parallel deep-coder@coder-0:task1 | explorer@exp-1:task2",
            );
            println!("{err}");
            out.push(err);
            return out;
        }
        let model = cfg.active_resolved_model();
        let reports = if io::stdout().is_terminal() && cfg.ui_mode == UiMode::Terminos {
            let left_feed = Arc::new(Mutex::new(vec![p.steel_bold(&format!(
                "Firing {} parallel subagents (shared {} RPM cap)...",
                reqs.len(),
                cfg.effective_subagent_limits(&model.id).rpm
            ))]));
            let done = AtomicBool::new(false);
            let cfg_c = cfg.clone();
            std::thread::scope(|scope| {
                let worker = scope.spawn(|| {
                    let r = spawn_subagents_parallel(&reqs, &cfg_c, &model, cwd, None, 0);
                    done.store(true, Ordering::Release);
                    r
                });
                tui::monitor_live_split_until(p, &left_feed, &cfg_c, cwd, &done);
                worker.join().unwrap_or_default()
            })
        } else {
            spawn_subagents_parallel(&reqs, cfg, &model, cwd, None, 0)
        };
        for l in format_batch_reports(&reports).lines() {
            let s = l.to_string();
            println!("{s}");
            out.push(s);
        }
        return out;
    }

    let body = trimmed.strip_prefix("spawn ").unwrap_or(trimmed).trim();
    let mut sp = body.splitn(2, char::is_whitespace);
    let target = sp.next().unwrap_or("deep-coder");
    let task = sp.next().unwrap_or("Inspect workspace");
    let (role, name) = if let Some((r, n)) = target.split_once('@') {
        (r, Some(n.to_string()))
    } else {
        (target, None)
    };
    let req = SubagentRequest {
        name,
        role: role.to_string(),
        task: task.to_string(),
        model: None,
        allow_writes: cfg.agent_mode != AgentMode::Plan,
    };
    let model = cfg.active_resolved_model();
    let res = if io::stdout().is_terminal() && cfg.ui_mode == UiMode::Terminos {
        let left_feed = Arc::new(Mutex::new(vec![p.steel_bold(&format!(
            "Running subagent [{}] (shared {} RPM cap)...",
            req.name.as_deref().unwrap_or(&req.role),
            cfg.effective_subagent_limits(&model.id).rpm
        ))]));
        let done = AtomicBool::new(false);
        let cfg_c = cfg.clone();
        let db_path = crate::config::memory_db_path();
        let mut sub_cwd = cwd.clone();
        std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let r = match MemoryStore::open_at(&db_path) {
                    Ok(mut sub_store) => run_subagent_task_nested(
                        &req,
                        &cfg_c,
                        &model,
                        &mut sub_store,
                        &mut sub_cwd,
                        None,
                        0,
                    ),
                    Err(e) => Err(format!("Failed opening subagent store: {e}")),
                };
                done.store(true, Ordering::Release);
                r
            });
            tui::monitor_live_split_until(p, &left_feed, &cfg_c, cwd, &done);
            worker
                .join()
                .unwrap_or_else(|_| Err("Subagent worker panicked".to_string()))
        })
    } else {
        run_subagent_task_nested(&req, cfg, &model, store, cwd, None, 0)
    };
    match res {
        Ok(rep) => {
            for l in rep.lines() {
                let styled = p.steel_bold(l);
                println!("{styled}");
                out.push(styled);
            }
        }
        Err(e) => {
            let msg = p.crimson(&format!("[subagent] {e}"));
            eprintln!("{msg}");
            out.push(msg);
        }
    }
    out
}

pub fn handle_subagent_followup(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    tab_idx: usize,
    followup: &str,
) -> Vec<String> {
    let model = cfg.active_resolved_model();
    let tab_name = {
        let h = hub().lock().unwrap_or_else(|e| e.into_inner());
        h.tabs
            .get(tab_idx)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "subagent".to_string())
    };
    let mut out = vec![p.cyan_cmd(&format!("↳ Follow-up -> [{tab_name}]: {followup}"))];
    let res = if io::stdout().is_terminal() && cfg.ui_mode == UiMode::Terminos {
        let left_feed = Arc::new(Mutex::new(out.clone()));
        let done = AtomicBool::new(false);
        let cfg_c = cfg.clone();
        let db_path = crate::config::memory_db_path();
        let mut sub_cwd = cwd.clone();
        std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let r = match MemoryStore::open_at(&db_path) {
                    Ok(mut sub_store) => continue_subagent_tab(
                        tab_idx,
                        followup,
                        &cfg_c,
                        &model,
                        &mut sub_store,
                        &mut sub_cwd,
                    ),
                    Err(e) => Err(format!("Failed opening subagent store: {e}")),
                };
                done.store(true, Ordering::Release);
                r
            });
            tui::monitor_live_split_until(p, &left_feed, &cfg_c, cwd, &done);
            worker
                .join()
                .unwrap_or_else(|_| Err("Subagent worker panicked".to_string()))
        })
    } else {
        continue_subagent_tab(tab_idx, followup, cfg, &model, store, cwd)
    };
    match res {
        Ok(rep) => {
            for l in rep.lines() {
                out.push(p.steel_bold(l));
            }
        }
        Err(e) => {
            out.push(p.crimson(&format!("[subagent] {e}")));
        }
    }
    out
}
