# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 45 files · ~68,349 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1027 nodes · 2809 edges · 50 communities (36 shown, 14 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 191 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5caba938`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- session.rs
- Palette
- shell_detect.rs
- provider.rs
- memory.rs
- cli_integration.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- Parthasdey.Terminos.installer.yaml
- Parthasdey.Terminos.locale.en-US.yaml
- rate_limit.rs
- uninstall.sh
- executor.rs
- apt/add-repo.sh
- redraw_prompt_with_suggestions
- pacman/add-repo.sh
- install.ps1
- hooks.rs
- MemoryStore
- commands.rs
- uninstall.sh
- path_complete.rs
- MemoryStore
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- read_line_from_bytes
- AgentSession
- run_agent_prompt
- rate_limit.rs
- agent.rs
- Config
- read_prompt_tty
- redraw_stock_dock_screen
- AgentMode
- EscapeAction
- main.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 83 edges
2. `Config` - 77 edges
3. `MemoryStore` - 73 edges
4. `run_interactive()` - 58 edges
5. `main()` - 37 edges
6. `read_prompt_tty()` - 35 edges
7. `read_prompt_tty_docked()` - 35 edges
8. `run_agent_prompt()` - 31 edges
9. `run_harness_agent()` - 25 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs
- `run_command_pty()` --calls--> `tcgetattr()`  [INFERRED]
  src/executor.rs → src/tui.rs
- `run_command_pty()` --calls--> `tcsetattr()`  [INFERRED]
  src/executor.rs → src/tui.rs
- `run_command_pty()` --calls--> `cfmakeraw()`  [INFERRED]
  src/executor.rs → src/tui.rs
- `read_prompt_tty()` --calls--> `extract_token_at_col()`  [INFERRED]
  src/tui.rs → src/hover_docs.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (50 total, 14 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.09
Nodes (27): cap_ghost_suffix(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), decode_leader_key(), decode_special_escape(), decode_wheel_direction(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+19 more)

### Community 1 - "session.rs"
Cohesion: 0.06
Nodes (45): handle_session_cmd(), build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow (+37 more)

### Community 2 - "Palette"
Cohesion: 0.19
Nodes (11): execute_task(), execute_task_capture(), centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_reply_blue(), logo_lines(), LogoInfo, Palette (+3 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.22
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 4 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 5 - "memory.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.06
Nodes (48): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+40 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.16
Nodes (22): add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), extract_mcp_call_text(), list_http_mcp_tools(), list_mcp_tools(), list_stdio_mcp_tools() (+14 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.16
Nodes (19): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), RawGuard, read() (+11 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.06
Nodes (50): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+42 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "rate_limit.rs"
Cohesion: 0.07
Nodes (35): ThemeSurface, SlatePill, TransparentBorderless, UiMode, Custom, Minimal, OpenCode, Split (+27 more)

### Community 14 - "uninstall.sh"
Cohesion: 0.09
Nodes (40): access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), configured_provider_keys(), credentials_path(), data_dir(), DEFAULT_API_BASE_URL, default_config_includes_all_curated_models_and_stock_terminos_ui() (+32 more)

### Community 15 - "executor.rs"
Cohesion: 0.10
Nodes (20): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+12 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "redraw_prompt_with_suggestions"
Cohesion: 0.27
Nodes (8): history_autosuggestion_picks_most_recent_match(), matching_history_suggestion(), redraw_prompt_with_suggestions(), run_diff_pager(), strip_ansi_plain(), terminal_size(), visible_char_len(), visible_len_strips_ansi()

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "hooks.rs"
Cohesion: 0.10
Nodes (28): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+20 more)

### Community 21 - "MemoryStore"
Cohesion: 0.17
Nodes (19): handle_a11y_audit_cmd(), handle_connect_cmd(), handle_editor_cmd(), handle_eval_cmd(), handle_init_cmd(), handle_security_scan_cmd(), print_help_multi(), run_build_fix_quick() (+11 more)

### Community 22 - "commands.rs"
Cohesion: 0.11
Nodes (33): base64_encode(), build_footer_status(), exec_mcp_tool(), handle_btw_cmd(), handle_copy_cmd(), handle_ecc_item_cmd(), handle_mcp_cmd(), handle_stats_cmd() (+25 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "path_complete.rs"
Cohesion: 0.27
Nodes (10): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+2 more)

### Community 25 - "MemoryStore"
Cohesion: 0.17
Nodes (8): handle_diff_cmd(), handle_plugin_cmd(), handle_timeline_cmd(), current_logo_lines(), current_usage_and_counts(), handle_clear_cmd(), handle_clear_screen_cmd(), MemoryStore

### Community 34 - "read_line_from_bytes"
Cohesion: 0.36
Nodes (6): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), utf8_width()

### Community 37 - "run_agent_prompt"
Cohesion: 0.15
Nodes (12): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+4 more)

### Community 38 - "rate_limit.rs"
Cohesion: 0.18
Nodes (11): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), estimate_tokens(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation, reserve_slot() (+3 more)

### Community 39 - "agent.rs"
Cohesion: 0.20
Nodes (9): build_agent_system_prompt(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes(), ChatRole, Assistant, Tool (+1 more)

### Community 40 - "Config"
Cohesion: 0.21
Nodes (15): apply_multi_model_selection(), cycle_recent_model(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_settings_cmd(), handle_themes_cmd(), handle_ui_cmd(), Config (+7 more)

### Community 41 - "read_prompt_tty"
Cohesion: 0.18
Nodes (16): HistoryEntry, replace_token_in_buf(), char_to_byte_idx(), lookup_bang_history(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd (+8 more)

### Community 42 - "redraw_stock_dock_screen"
Cohesion: 0.20
Nodes (11): ComposerLayout, compute_composer_lines(), compute_dock_geometry(), compute_upward_overlay_rows(), matching_palette_commands(), matching_slash_commands(), redraw_stock_dock_screen(), render_upward_overlay() (+3 more)

### Community 43 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 44 - "EscapeAction"
Cohesion: 0.40
Nodes (5): EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab

### Community 45 - "main.rs"
Cohesion: 0.12
Nodes (19): AccessMode, Ask, AutoPilot, load_config(), resolve_access_choice(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ (+11 more)

## Knowledge Gaps
- **51 isolated node(s):** `ToggleMode`, `CycleRecentModel`, `Exit`, `F2`, `ShiftF2` (+46 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 244 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `MemoryStore` to `session.rs`, `Palette`, `run_agent_prompt`, `rate_limit.rs`, `agent.rs`, `Parthasdey.Terminos.installer.yaml`, `main.rs`, `uninstall.sh`, `MemoryStore`, `commands.rs`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `ToggleMode`, `CycleRecentModel`, `Exit` to the rest of the system?**
  _51 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09425287356321839 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `tui.rs`, `session.rs`, `Palette`, `run_agent_prompt`, `cli_integration.rs`, `agent.rs`, `rate_limit.rs`, `memory.rs`, `read_prompt_tty`, `AgentMode`, `redraw_stock_dock_screen`, `main.rs`, `uninstall.sh`, `rate_limit.rs`, `hooks.rs`, `MemoryStore`, `commands.rs`, `MemoryStore`?**
  _High betweenness centrality (0.068) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `session.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.059076682316118935 - nodes in this community are weakly interconnected._