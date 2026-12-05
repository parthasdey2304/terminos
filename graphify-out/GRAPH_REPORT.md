# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 49 files · ~57,097 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 902 nodes · 2392 edges · 34 communities (26 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 167 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 28
- Community 29
- Community 30
- Community 33

## God Nodes (most connected - your core abstractions)
1. `MemoryStore` - 65 edges
2. `Palette` - 65 edges
3. `Config` - 59 edges
4. `run_interactive()` - 44 edges
5. `main()` - 34 edges
6. `read_prompt_tty()` - 29 edges
7. `run_agent_prompt()` - 27 edges
8. `run_harness_agent()` - 23 edges
9. `execute_task_capture()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `run_agent_prompt()` --calls--> `load_provider_api_key()`  [INFERRED]
  src/agent.rs → src/config.rs
- `run_agent_prompt()` --calls--> `build_system_snapshot()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `redact_secrets()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `estimate_tokens()`  [INFERRED]
  src/agent.rs → src/rate_limit.rs
- `run_agent_prompt()` --calls--> `finalize_tokens()`  [INFERRED]
  src/agent.rs → src/rate_limit.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (34 total, 8 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.06
Nodes (66): HistoryEntry, active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES (+58 more)

### Community 1 - "Community 1"
Cohesion: 0.05
Nodes (46): handle_plugin_cmd(), config_dir(), ensure_private_dir(), home_dir(), add_custom_item(), add_plugin_from_source(), build_progressive_ecc_context(), copy_dir_recursive() (+38 more)

### Community 2 - "Community 2"
Cohesion: 0.07
Nodes (54): handle_a11y_audit_cmd(), handle_ecc_item_cmd(), handle_eval_cmd(), handle_security_scan_cmd(), print_help_multi(), run_build_fix_quick(), run_harness_agent(), run_system_design_workflow() (+46 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (34): a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan(), security_scan_flags_hardcoded_secret_and_sql_interpolation() (+26 more)

### Community 4 - "Community 4"
Cohesion: 0.08
Nodes (38): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+30 more)

### Community 5 - "Community 5"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "Community 6"
Cohesion: 0.08
Nodes (32): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+24 more)

### Community 7 - "Community 7"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "Community 8"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "Community 9"
Cohesion: 0.14
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 10 - "Community 10"
Cohesion: 0.10
Nodes (23): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+15 more)

### Community 11 - "Community 11"
Cohesion: 0.11
Nodes (29): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+21 more)

### Community 12 - "Community 12"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "Community 13"
Cohesion: 0.15
Nodes (15): def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err(), def_muted(), def_ok(), def_tool() (+7 more)

### Community 14 - "Community 14"
Cohesion: 0.20
Nodes (18): handle_connect_cmd(), handle_status_multi(), canonical_cred_key(), configured_provider_keys(), credentials_path(), data_dir(), DEFAULT_API_BASE_URL, ensure_not_symlink() (+10 more)

### Community 15 - "Community 15"
Cohesion: 0.18
Nodes (16): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+8 more)

### Community 16 - "Community 16"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "Community 17"
Cohesion: 0.23
Nodes (15): ActiveTooltip, CommandDoc, compute_tooltip_rect(), extract_token_at_col(), extracts_command_token_under_cursor(), fallback_system_doc(), highlight_vscode_command(), HoverDocCache (+7 more)

### Community 18 - "Community 18"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "Community 19"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "Community 20"
Cohesion: 0.19
Nodes (11): TuiAgentObserver, TuiAgentObserver<'a>, BoxGlyphs, def_sidebar_sections(), render_split_sidebar_lines(), render_todo_lines(), render_tool_card(), render_working_banner() (+3 more)

### Community 21 - "Community 21"
Cohesion: 0.36
Nodes (12): apply_multi_model_selection(), build_footer_status(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_settings_cmd(), handle_ui_cmd(), Config, save_config() (+4 more)

### Community 22 - "Community 22"
Cohesion: 0.18
Nodes (9): access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, config_path(), default_config_includes_all_curated_models_and_opencode_ui(), default_provider_id(), load_config() (+1 more)

### Community 23 - "Community 23"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "Community 24"
Cohesion: 0.25
Nodes (6): AgentMode, Build, Plan, SystemDesign, render_footer_bar(), StatusBarContext

### Community 25 - "Community 25"
Cohesion: 0.25
Nodes (5): UiMode, Custom, Minimal, OpenCode, Split

## Knowledge Gaps
- **41 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+36 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 225 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 1` to `Community 2`, `Community 4`, `Community 10`, `Community 14`, `Community 21`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _41 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05660945498343872 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Community 21` to `Community 0`, `Community 2`, `Community 4`, `Community 5`, `Community 6`, `Community 13`, `Community 14`, `Community 15`, `Community 17`, `Community 22`, `Community 24`, `Community 25`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05185185185185185 - nodes in this community are weakly interconnected._