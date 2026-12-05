use crate::agent::{run_agent_prompt, AgentEvent, AgentObserver, AgentSession};
use crate::config::{
    config_path, configured_provider_keys, credentials_path, load_provider_api_key, mask_api_key,
    save_config, save_provider_api_key, AgentMode, Config, UiMode,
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
use crate::provider::ToolSpec;
use crate::rate_limit::current_usage;
use crate::security_audit::{run_accessibility_audit, run_zero_skip_security_scan};
use crate::subagent::run_subagent_task;
use crate::theme::{
    custom_ui_builder_guide, list_custom_themes, render_footer_bar, render_split_sidebar_lines,
    render_todo_lines, render_tool_card, render_working_banner, resolve_active_theme,
    scaffold_custom_theme, StatusBarContext, UiThemeSpec,
};
use crate::tools::{execute_builtin_tool, AgentProgress, ToolOutcome};
use crate::tui;
use crate::ui::Palette;
use serde_json::{json, Value};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub struct TuiAgentObserver<'a> {
    pub palette: &'a Palette,
    pub theme: &'a UiThemeSpec,
    pub captured_lines: Vec<String>,
}

impl<'a> TuiAgentObserver<'a> {
    pub fn new(palette: &'a Palette, theme: &'a UiThemeSpec) -> Self {
        Self {
            palette,
            theme,
            captured_lines: Vec::new(),
        }
    }

    fn emit(&mut self, line: String) {
        println!("{line}");
        self.captured_lines.push(line);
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
                    println!("{line}");
                    self.captured_lines.push(line);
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
                    for line in text.lines() {
                        self.emit(self.palette.steel_bold(line));
                    }
                }
            }
            AgentEvent::Warning { text } => {
                self.emit(self.palette.amber(text));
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
            description: "Delegate a focused sub-task to an isolated ECC subagent (planner, code-reviewer, security-reviewer, tdd-guide, build-error-resolver, research).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "role": { "type": "string" },
                    "task": { "type": "string" },
                    "allow_writes": { "type": "boolean" }
                },
                "required": ["role", "task"]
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
            extra_tools[2].description = format!(
                "Invoke a tool on an active MCP server [{}]. Pass tool='tools/list' to discover its tools lazily.",
                names.join(", ")
            );
        }
    }

    let cfg_snapshot = cfg.clone();
    let mut observer = TuiAgentObserver::new(p, &theme);

    // Clone a lightweight store path? Wait: run_agent_prompt needs &mut store!
    // We handle `load_skill`, `run_subagent`, `mcp_call`, and `hooks` inside custom_tool_exec
    // by passing `ecc_ctx` and loading files directly from disk or `mcp_servers`.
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
                    let role = args
                        .get("role")
                        .and_then(|v| v.as_str())
                        .unwrap_or("research");
                    let task = args.get("task").and_then(|v| v.as_str()).unwrap_or("");
                    let allow_writes = args
                        .get("allow_writes")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    match MemoryStore::open_at(&db_path) {
                        Ok(mut sub_store) => match run_subagent_task(
                            role,
                            task,
                            allow_writes,
                            &cfg_snapshot,
                            &model,
                            &mut sub_store,
                            cur_cwd,
                        ) {
                            Ok(summary) => ToolOutcome::ok(summary),
                            Err(e) => ToolOutcome::err(e),
                        },
                        Err(e) => ToolOutcome::err(format!("Failed opening subagent store: {e}")),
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

    if let Some(stop_note) = run_stop_hooks(&cfg_snapshot, cwd) {
        let line = p.slate(&format!("[stop-hook] {stop_note}"));
        println!("{line}");
        observer.captured_lines.push(line);
    }

    if let Err(e) = res {
        let msg = p.crimson(&format!("[terminos] {e}"));
        eprintln!("{msg}");
        observer.captured_lines.push(msg);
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
        let mut ans = String::new();
        if io::stdin().lock().read_line(&mut ans).is_ok() {
            let norm = ans.trim().to_ascii_lowercase();
            if norm == "y" || norm == "yes" {
                cfg.agent_mode = AgentMode::Build;
                let _ = save_config(cfg);
                let ok_msg = p.emerald("✓ Switched to BUILD mode. Executing approved plan...");
                println!("{ok_msg}");
                observer.captured_lines.push(ok_msg);
                let exec_lines = run_harness_agent(
                    p,
                    cfg,
                    store,
                    session,
                    cwd,
                    session_log,
                    "The plan is approved. Execute it step-by-step now, updating todo_write and verifying changes.",
                );
                observer.captured_lines.extend(exec_lines);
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
            observer.captured_lines.push(l);
        }
    }

    observer.captured_lines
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
            p.slate("  Usage: /ui <opencode|minimal|split|custom <name>|template <name>|contrast>"),
        );
        out.push(p.slate(custom_ui_builder_guide()));
        for l in &out {
            println!("{l}");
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

    let mut input = String::new();
    match io::stdin().lock().read_line(&mut input) {
        Ok(0) => {
            if !stdin_is_tty {
                println!();
            }
            ExitCode::SUCCESS
        }
        Ok(_) => {
            let t = input.trim();
            if t.is_empty() {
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
) {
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

    println!("{}", p.steel_bold("terminOS Status"));
    println!(
        "  provider   : {} ({})",
        p.cyan_cmd(&active.provider_id),
        active.base_url
    );
    println!(
        "  model      : {} ({})",
        p.cyan_cmd(&active.display_name),
        active.id
    );
    println!(
        "  agent mode : {}  |  ui: {}  |  access: {}",
        p.cyan_cmd(cfg.agent_mode.display_name()),
        cfg.ui_mode.display_name(),
        p.amber(cfg.access_mode.display_name())
    );
    println!(
        "  rate limit : {}/{} RPM · {}/{} TPM (60s window)",
        rpm_used, lim.rpm, tpm_used, lim.tpm
    );
    println!("  api key    : {}", masked_key);
    println!(
        "  ecc index  : {} plugins, {} skills, {} rules, {} agents, {} workflows",
        ecc.plugins, ecc.skills, ecc.rules, ecc.agents, ecc.workflows
    );
    println!("  mcp servers: {}", mcps);
    println!("  config     : {}", config_path().display());
    println!("  credentials: {}", credentials_path().display());
    if let Some(s) = stats {
        println!(
            "  memory     : {} episodes, {} tiny chunks ({} bytes) at {}",
            s.episode_count,
            s.chunk_count,
            s.db_bytes,
            db_path.display()
        );
    }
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
            let mut line = String::new();
            if io::stdin().lock().read_line(&mut line).is_ok() {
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
        "  1) UI Layout      : {} (Stock: opencode | minimal | split | custom)",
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
    out.push(p.slate("  Tip: `/settings <1-7>` or `/settings ui <opencode|minimal|split|custom>`"));
    for l in &out {
        println!("{l}");
    }

    if io::stdin().is_terminal() {
        eprint!("{}", p.silver("Select setting [1-7] (Enter to close): "));
        let _ = io::stderr().flush();
        let mut choice = String::new();
        if io::stdin().lock().read_line(&mut choice).is_ok() {
            let c = choice.trim();
            if !c.is_empty() {
                return handle_settings_cmd(p, cfg, cwd, c);
            }
        }
    }
    out
}

pub fn print_help_multi(p: &Palette) {
    let title = if cfg!(windows) {
        "terminOS — Low-RAM Rust Agentic Harness (Windows Native)"
    } else {
        "terminOS — Low-RAM Rust Agentic Harness (Linux/POSIX)"
    };
    println!("{}", p.steel_bold(title));
    println!("Modes & UI:");
    println!("  /settings             Open interactive Settings (UI, mode, model, keys, access)");
    println!("  /plan [task]          Switch to PLAN mode (read-only + Gate 1 approval)");
    println!(
        "  /build [task]         Switch to BUILD mode (Ctrl+P cycles PLAN/BUILD/SYSTEM DESIGN)"
    );
    println!("  /system-design [idea] System Design Expert: intake -> /security-scan -> low-cost/RAM design + graph");
    println!("  /ui [mode|template]   Switch UI: opencode | minimal | split | custom | template");
    println!("  /model [choice|add]   Choose or add models (Gemini, Anthropic, OpenAI, Custom)");
    println!("  /connect [provider]   Save per-provider API key securely (chmod 600)");
    println!("  /access [1|2]         Switch between Ask (Y/N) and Auto Pilot");
    println!("ECC Harness & MCP:");
    println!("  /plugin [list|add|..] Manage ECC & custom plugins");
    println!("  /skill  /rule  /agent /workflow   Search, load, add, or toggle ECC components");
    println!("  /hooks [list|enable|disable]      Inspect/toggle lifecycle hooks");
    println!("  /mcp [list|add|test|enable|..]    Manage stdio/HTTP MCP servers");
    println!("Verification, Security & Release:");
    println!(
        "  /orch-add-feature <task>  Run Research -> Plan -> TDD -> Review -> Security pipeline"
    );
    println!("  /tdd <task>               Run Test-Driven Development workflow");
    println!("  /build-fix                Run build verification");
    println!("  /code-review              Review current workspace changes");
    println!("  /security-scan            Run zero-skip security audit");
    println!("  /a11y-audit               Run WCAG 2.2 AA accessibility audit");
    println!("  /eval [init|run|list]     Run capability/regression evals (pass@k / pass^k)");
    println!("  /pr                       Run security check + GitHub PR flow");
    println!("  /compact /status /memory /history /clear /clear-memory /help /exit");
}
