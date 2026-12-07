# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~74,029 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1062 nodes · 2871 edges · 56 communities (44 shown, 12 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 192 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0d2ffaa2`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- session.rs
- Palette
- shell_detect.rs
- executor.rs
- memory.rs
- cli_integration.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- security_audit.rs
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- memory.rs
- apt/add-repo.sh
- read_prompt_tty_docked
- pacman/add-repo.sh
- install.ps1
- hooks.rs
- .open_in_memory
- commands.rs
- uninstall.sh
- super
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- ecc_items_and_eval_runs_persist_cleanly
- provider.rs
- ResolvedModel
- redraw_stock_dock_screen
- commands.rs
- EscapeAction
- read_line_from_bytes
- decode_wheel_direction
- run_agent_prompt
- main.rs
- harness_integration.rs
- agent.rs
- evals.rs
- context.rs
- shell_detect.rs
- snapshot.rs
- pathbuf
- AgentMode
- poll_raw_byte_timeout

## God Nodes (most connected - your core abstractions)
1. `Palette` - 89 edges
2. `Config` - 77 edges
3. `MemoryStore` - 73 edges
4. `run_interactive()` - 51 edges
5. `read_prompt_tty_docked()` - 37 edges
6. `main()` - 36 edges
7. `read_prompt_tty()` - 35 edges
8. `run_agent_prompt()` - 31 edges
9. `run_harness_agent()` - 24 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `append_session_entry()` --calls--> `strip_ansi()`  [INFERRED]
  src/main.rs → src/markdown.rs
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs
- `complete_path_token()` --calls--> `home_dir()`  [INFERRED]
  src/path_complete.rs → src/config.rs
- `read_prompt_tty()` --calls--> `complete_path_token()`  [INFERRED]
  src/tui.rs → src/path_complete.rs
- `read_prompt_tty_docked()` --calls--> `complete_path_token()`  [INFERRED]
  src/tui.rs → src/path_complete.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (56 total, 12 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (33): HistoryEntry, complete_path_token(), format_fish_grid_lines(), longest_common_prefix(), PathCompletionResult, PathMatch, cap_ghost_suffix(), compute_prompt_layout() (+25 more)

### Community 1 - "session.rs"
Cohesion: 0.20
Nodes (24): now_unix_secs(), append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session() (+16 more)

### Community 2 - "Palette"
Cohesion: 0.20
Nodes (8): centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_reply_blue(), logo_lines(), LogoInfo, Palette, print_reply_blue(), render_centered_hero()

### Community 3 - "shell_detect.rs"
Cohesion: 0.19
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 4 - "executor.rs"
Cohesion: 0.10
Nodes (20): RateLimitConfig, append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command() (+12 more)

### Community 5 - "memory.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.09
Nodes (36): load_api_key(), build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+28 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.14
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.19
Nodes (16): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+8 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.16
Nodes (14): contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan() (+6 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.08
Nodes (36): build_footer_status(), TuiAgentObserver, apply_theme_preset(), BoxGlyphs, current_rss_kb(), def_accent(), def_assistant(), def_diff_add() (+28 more)

### Community 14 - "config.rs"
Cohesion: 0.08
Nodes (47): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir(), config_path() (+39 more)

### Community 15 - "memory.rs"
Cohesion: 0.09
Nodes (19): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), EccPluginRow, EvalRunRow, format_relative_age(), fts_query_sanitizes_special_characters() (+11 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.17
Nodes (16): replace_token_in_buf(), char_to_byte_idx(), clear_suggestions_and_draw_plain(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd, Line (+8 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "hooks.rs"
Cohesion: 0.22
Nodes (13): HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path(), load_hook_rules() (+5 more)

### Community 22 - "commands.rs"
Cohesion: 0.15
Nodes (27): handle_a11y_audit_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_init_cmd(), handle_plugin_cmd(), handle_security_scan_cmd(), handle_session_cmd(), handle_stats_cmd() (+19 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.22
Nodes (5): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), grid_layout_formats_multiple_files_compactly(), MAX_DIR_ENTRIES, MAX_GRID_ROWS

### Community 25 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 37 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 38 - "ResolvedModel"
Cohesion: 0.14
Nodes (13): CustomModelEntry, DEFAULT_MODEL_ID, find_resolved_model(), list_all_models(), ProviderKind, Anthropic, Gemini, OpenAi (+5 more)

### Community 39 - "redraw_stock_dock_screen"
Cohesion: 0.18
Nodes (14): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry() (+6 more)

### Community 40 - "commands.rs"
Cohesion: 0.15
Nodes (28): apply_multi_model_selection(), base64_encode(), cycle_recent_model(), handle_btw_cmd(), handle_copy_cmd(), handle_editor_cmd(), handle_eval_cmd(), handle_hooks_cmd() (+20 more)

### Community 41 - "EscapeAction"
Cohesion: 0.25
Nodes (8): decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab, leader_and_special_escape_decoders_handle_opencode_keybinds()

### Community 42 - "read_line_from_bytes"
Cohesion: 0.27
Nodes (8): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), read_line_tty_inner(), read_secret_line(), utf8_width()

### Community 43 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 44 - "run_agent_prompt"
Cohesion: 0.15
Nodes (12): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+4 more)

### Community 45 - "main.rs"
Cohesion: 0.12
Nodes (22): save_api_key(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), apply_access_selection(), build_stock_dock_context() (+14 more)

### Community 47 - "harness_integration.rs"
Cohesion: 0.22
Nodes (8): HarnessWorkspace, MockAgentServer, read_http(), test_ecc_discovery_mcp_security_scan_and_eval_commands(), test_settings_command_lists_and_updates_preferences(), test_stock_terminos_ui_sessions_stats_and_themes(), test_system_design_workflow_asks_and_generates_design_with_security_scan_and_graph(), test_ui_modes_connect_custom_model_and_agent_tool_loop()

### Community 48 - "agent.rs"
Cohesion: 0.15
Nodes (11): AgentSession, build_agent_system_prompt(), compaction_bounds_long_conversation_history(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes(), ChatRole (+3 more)

### Community 49 - "evals.rs"
Cohesion: 0.23
Nodes (9): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+1 more)

### Community 50 - "context.rs"
Cohesion: 0.24
Nodes (11): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+3 more)

### Community 51 - "shell_detect.rs"
Cohesion: 0.29
Nodes (11): BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file(), is_terminal_statement() (+3 more)

### Community 52 - "snapshot.rs"
Cohesion: 0.35
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 53 - "pathbuf"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

### Community 54 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 55 - "poll_raw_byte_timeout"
Cohesion: 0.25
Nodes (9): GetNumberOfConsoleInputEvents(), poll_raw_byte_timeout(), PollByte, Byte, Eof, Timeout, read_raw_byte_timeout(), run_diff_pager() (+1 more)

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `Critical`, `High`, `Medium`, `Safe` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 244 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `commands.rs` to `session.rs`, `ecc_items_and_eval_runs_persist_cleanly`, `executor.rs`, `commands.rs`, `run_agent_prompt`, `theme.rs`, `config.rs`, `main.rs`, `agent.rs`, `evals.rs`, `memory.rs`, `snapshot.rs`, `.open_in_memory`?**
  _High betweenness centrality (0.078) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Critical`, `High` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `commands.rs` to `tui.rs`, `session.rs`, `executor.rs`, `memory.rs`, `ResolvedModel`, `cli_integration.rs`, `redraw_stock_dock_screen`, `run_agent_prompt`, `theme.rs`, `config.rs`, `main.rs`, `agent.rs`, `read_prompt_tty_docked`, `hooks.rs`, `commands.rs`, `AgentMode`, `UiMode`?**
  _High betweenness centrality (0.070) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `executor.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0957983193277311 - nodes in this community are weakly interconnected._