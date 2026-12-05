# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 49 files · ~56,372 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 900 nodes · 2374 edges · 32 communities (24 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 165 edges (avg confidence: 0.85)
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
- Community 26
- Community 27
- Community 28
- Community 31

## God Nodes (most connected - your core abstractions)
1. `MemoryStore` - 65 edges
2. `Palette` - 64 edges
3. `Config` - 58 edges
4. `run_interactive()` - 42 edges
5. `main()` - 33 edges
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
- `run_agent_prompt()` --calls--> `request_agent_turn()`  [INFERRED]
  src/agent.rs → src/provider.rs
- `run_agent_prompt()` --calls--> `reserve_slot()`  [INFERRED]
  src/agent.rs → src/rate_limit.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (32 total, 8 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (79): AgentObserver, AgentSession, compaction_bounds_long_conversation_history(), run_agent_prompt(), apply_multi_model_selection(), build_footer_status(), exec_mcp_tool(), handle_a11y_audit_cmd() (+71 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (66): HistoryEntry, active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES (+58 more)

### Community 2 - "Community 2"
Cohesion: 0.07
Nodes (60): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, build_agent_system_prompt() (+52 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (34): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+26 more)

### Community 4 - "Community 4"
Cohesion: 0.09
Nodes (35): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+27 more)

### Community 5 - "Community 5"
Cohesion: 0.09
Nodes (43): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir(), configured_provider_keys() (+35 more)

### Community 6 - "Community 6"
Cohesion: 0.06
Nodes (23): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccCounts, EccItemRow, EccPluginRow (+15 more)

### Community 7 - "Community 7"
Cohesion: 0.08
Nodes (30): TuiAgentObserver<'a>, UiMode, Custom, Minimal, OpenCode, Split, BoxGlyphs, def_accent() (+22 more)

### Community 8 - "Community 8"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 9 - "Community 9"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 10 - "Community 10"
Cohesion: 0.11
Nodes (33): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+25 more)

### Community 11 - "Community 11"
Cohesion: 0.15
Nodes (22): add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), extract_mcp_call_text(), list_http_mcp_tools(), list_mcp_tools(), list_stdio_mcp_tools() (+14 more)

### Community 12 - "Community 12"
Cohesion: 0.22
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 13 - "Community 13"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 14 - "Community 14"
Cohesion: 0.16
Nodes (6): HarnessWorkspace, MockAgentServer, read_http(), test_ecc_discovery_mcp_security_scan_and_eval_commands(), test_system_design_workflow_asks_and_generates_design_with_security_scan_and_graph(), test_ui_modes_connect_custom_model_and_agent_tool_loop()

### Community 15 - "Community 15"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 16 - "Community 16"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 17 - "Community 17"
Cohesion: 0.18
Nodes (14): contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan() (+6 more)

### Community 18 - "Community 18"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 19 - "Community 19"
Cohesion: 0.17
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 20 - "Community 20"
Cohesion: 0.27
Nodes (12): extra_user_bin_dirs(), BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file() (+4 more)

### Community 21 - "Community 21"
Cohesion: 0.23
Nodes (9): build_system_snapshot(), detect_available_tools(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), redacts_secrets_and_bounds_session_context() (+1 more)

### Community 22 - "Community 22"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

### Community 23 - "Community 23"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **41 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+36 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 225 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 0` to `Community 2`, `Community 3`, `Community 5`, `Community 6`, `Community 19`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _41 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05388961321164711 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Community 0` to `Community 1`, `Community 2`, `Community 3`, `Community 4`, `Community 5`, `Community 7`, `Community 10`, `Community 19`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05660945498343872 - nodes in this community are weakly interconnected._