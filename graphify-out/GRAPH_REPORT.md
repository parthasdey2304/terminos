# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 49 files · ~55,225 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 894 nodes · 2343 edges · 36 communities (27 shown, 9 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 164 edges (avg confidence: 0.85)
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
- Community 26
- Community 28
- Community 30
- Community 31
- Community 32
- Community 35

## God Nodes (most connected - your core abstractions)
1. `MemoryStore` - 64 edges
2. `Palette` - 63 edges
3. `Config` - 57 edges
4. `run_interactive()` - 41 edges
5. `main()` - 32 edges
6. `read_prompt_tty()` - 29 edges
7. `run_agent_prompt()` - 27 edges
8. `execute_task_capture()` - 23 edges
9. `run_harness_agent()` - 22 edges
10. `ResolvedModel` - 20 edges

## Surprising Connections (you probably didn't know these)
- `run_agent_prompt()` --calls--> `load_provider_api_key()`  [INFERRED]
  src/agent.rs → src/config.rs
- `run_agent_prompt()` --calls--> `build_system_snapshot()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `redact_secrets()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `request_agent_turn()`  [INFERRED]
  src/agent.rs → src/provider.rs
- `run_agent_prompt()` --calls--> `estimate_tokens()`  [INFERRED]
  src/agent.rs → src/rate_limit.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (36 total, 9 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (67): data_dir(), home_dir(), active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix() (+59 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (50): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+42 more)

### Community 2 - "Community 2"
Cohesion: 0.09
Nodes (38): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), config_path(), configured_provider_keys(), credentials_path(), DEFAULT_API_BASE_URL (+30 more)

### Community 3 - "Community 3"
Cohesion: 0.11
Nodes (40): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+32 more)

### Community 4 - "Community 4"
Cohesion: 0.10
Nodes (19): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+11 more)

### Community 5 - "Community 5"
Cohesion: 0.07
Nodes (22): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+14 more)

### Community 6 - "Community 6"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 7 - "Community 7"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 8 - "Community 8"
Cohesion: 0.13
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 9 - "Community 9"
Cohesion: 0.11
Nodes (33): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+25 more)

### Community 10 - "Community 10"
Cohesion: 0.10
Nodes (26): TuiAgentObserver, TuiAgentObserver<'a>, BoxGlyphs, def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err() (+18 more)

### Community 11 - "Community 11"
Cohesion: 0.10
Nodes (28): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+20 more)

### Community 12 - "Community 12"
Cohesion: 0.14
Nodes (24): apply_multi_model_selection(), build_footer_status(), handle_eval_cmd(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_status_multi(), handle_ui_cmd(), Config (+16 more)

### Community 13 - "Community 13"
Cohesion: 0.12
Nodes (21): AccessMode, Ask, AutoPilot, resolve_access_choice(), AltScreenGuard, append_session_entry(), apply_access_selection(), confirm_if_high_risk() (+13 more)

### Community 14 - "Community 14"
Cohesion: 0.17
Nodes (18): handle_a11y_audit_cmd(), handle_ecc_item_cmd(), handle_plugin_cmd(), handle_security_scan_cmd(), print_help_multi(), run_build_fix_quick(), run_harness_agent(), memory_db_path() (+10 more)

### Community 15 - "Community 15"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 16 - "Community 16"
Cohesion: 0.17
Nodes (18): ensure_private_dir(), add_custom_item(), add_plugin_from_source(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir(), index_plugins_dir() (+10 more)

### Community 17 - "Community 17"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 18 - "Community 18"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 19 - "Community 19"
Cohesion: 0.14
Nodes (10): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS (+2 more)

### Community 20 - "Community 20"
Cohesion: 0.19
Nodes (9): current_logo_lines(), handle_clear_screen_cmd(), colors_enabled(), format_reply_blue(), logo_lines(), LogoInfo, Palette, print_command_line() (+1 more)

### Community 21 - "Community 21"
Cohesion: 0.15
Nodes (11): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+3 more)

### Community 22 - "Community 22"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 23 - "Community 23"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 24 - "Community 24"
Cohesion: 0.19
Nodes (9): build_agent_system_prompt(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes(), AgentMode, Build, Plan (+1 more)

### Community 25 - "Community 25"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 28 - "Community 28"
Cohesion: 0.50
Nodes (4): ChatRole, Assistant, Tool, User

## Knowledge Gaps
- **40 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+35 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 224 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 14` to `Community 1`, `Community 5`, `Community 12`, `Community 13`, `Community 16`, `Community 19`, `Community 20`, `Community 21`, `Community 24`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _40 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05393000573723465 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Community 12` to `Community 0`, `Community 2`, `Community 3`, `Community 9`, `Community 10`, `Community 11`, `Community 13`, `Community 14`, `Community 19`, `Community 20`, `Community 21`, `Community 24`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05673076923076923 - nodes in this community are weakly interconnected._