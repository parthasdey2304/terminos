# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~76,513 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1074 nodes · 2909 edges · 50 communities (41 shown, 9 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7d8f2801`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- main.rs
- run_interactive
- shell_detect.rs
- ecc.rs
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
- session.rs
- apt/add-repo.sh
- read_prompt_tty_docked
- pacman/add-repo.sh
- install.ps1
- pick_stock_overlay
- commands.rs
- MemoryStore
- uninstall.sh
- super
- ensure_private_dir
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- AgentMode
- subagent.rs
- redraw_stock_dock_screen_with_overlay
- AccessMode
- UiMode
- agent.rs
- alt_screen_enter_seq
- ThemeSurface
- provider.rs
- Palette
- rate_limit.rs
- decode_wheel_direction
- EscapeAction
- path

## God Nodes (most connected - your core abstractions)
1. `Palette` - 98 edges
2. `Config` - 86 edges
3. `MemoryStore` - 79 edges
4. `read_prompt_tty_docked()` - 37 edges
5. `read_prompt_tty()` - 34 edges
6. `run_agent_prompt()` - 31 edges
7. `run_interactive()` - 27 edges
8. `Scrollback` - 25 edges
9. `redraw_stock_dock_screen_with_overlay()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `execute_task_capture()` --calls--> `estimate_tokens()`  [INFERRED]
  src/main.rs → src/rate_limit.rs
- `build_footer_status()` --calls--> `current_usage()`  [INFERRED]
  src/commands.rs → src/rate_limit.rs
- `handle_stats_cmd()` --calls--> `current_usage()`  [INFERRED]
  src/commands.rs → src/rate_limit.rs
- `handle_status_multi()` --calls--> `current_usage()`  [INFERRED]
  src/commands.rs → src/rate_limit.rs
- `current_usage_and_counts()` --calls--> `current_usage()`  [INFERRED]
  src/main.rs → src/rate_limit.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (50 total, 9 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (31): HistoryEntry, cap_ghost_suffix(), compute_prompt_layout(), decode_leader_key(), decode_special_escape(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT (+23 more)

### Community 1 - "main.rs"
Cohesion: 0.19
Nodes (19): load_api_key(), ALT_SCREEN_EXIT_SEQ, append_session_entry(), confirm_if_high_risk(), ensure_api_key_interactive(), execute_task(), execute_task_capture(), handle_clear_cmd() (+11 more)

### Community 2 - "run_interactive"
Cohesion: 0.42
Nodes (12): build_stock_dock_context(), connect_in_stock_ui(), current_logo_lines(), current_usage_and_counts(), ignore_sigint_during_child(), install_prompt_sigint_handler(), pick_access_in_stock_ui(), pick_model_in_stock_ui() (+4 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.07
Nodes (34): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+26 more)

### Community 4 - "ecc.rs"
Cohesion: 0.18
Nodes (16): add_plugin_from_source(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir(), index_plugins_dir(), index_root_dir(), index_single_file() (+8 more)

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
Cohesion: 0.17
Nodes (16): call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), extract_mcp_call_text(), list_http_mcp_tools(), list_mcp_tools(), list_stdio_mcp_tools(), McpFileFormat (+8 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.19
Nodes (16): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+8 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.10
Nodes (29): handle_a11y_audit_cmd(), contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry (+21 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.09
Nodes (31): TuiAgentObserver, TuiAgentObserver<'a>, apply_theme_preset(), BoxGlyphs, def_accent(), def_assistant(), def_diff_add(), def_diff_del() (+23 more)

### Community 14 - "config.rs"
Cohesion: 0.16
Nodes (26): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), config_path(), configured_provider_keys(), credentials_path() (+18 more)

### Community 15 - "session.rs"
Cohesion: 0.08
Nodes (39): chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), EccPluginRow, EvalRunRow, insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+31 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (16): clear_suggestions_and_draw_plain(), history_autosuggestion_picks_most_recent_match(), matching_history_suggestion(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd, Line (+8 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "pick_stock_overlay"
Cohesion: 0.16
Nodes (16): consume_x10_mouse_tail(), decode_utf8_char(), GetNumberOfConsoleInputEvents(), pick_stock_overlay(), poll_raw_byte_timeout(), PollByte, Byte, Eof (+8 more)

### Community 21 - "commands.rs"
Cohesion: 0.14
Nodes (30): apply_multi_model_selection(), base64_encode(), cycle_recent_model(), exec_mcp_tool(), handle_btw_cmd(), handle_copy_cmd(), handle_eval_cmd(), handle_hooks_cmd() (+22 more)

### Community 22 - "MemoryStore"
Cohesion: 0.10
Nodes (11): handle_diff_cmd(), handle_plugin_cmd(), handle_session_cmd(), handle_timeline_cmd(), build_fts_query(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, fts_query_sanitizes_special_characters() (+3 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.24
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "ensure_private_dir"
Cohesion: 0.35
Nodes (11): handle_ecc_item_cmd(), handle_mcp_cmd(), ensure_private_dir(), add_custom_item(), add_mcp_server(), load_all_mcp_servers(), read_mcp_file(), remove_mcp_server() (+3 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 37 - "subagent.rs"
Cohesion: 0.16
Nodes (10): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+2 more)

### Community 38 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.16
Nodes (18): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), char_to_byte_idx(), ComposerLayout, compute_composer_lines() (+10 more)

### Community 39 - "AccessMode"
Cohesion: 0.29
Nodes (6): AccessMode, Ask, AutoPilot, resolve_access_choice(), apply_access_selection(), handle_access_cmd()

### Community 40 - "UiMode"
Cohesion: 0.12
Nodes (13): build_footer_status(), handle_stats_cmd(), UiMode, Custom, Minimal, OpenCode, Split, Terminos (+5 more)

### Community 41 - "agent.rs"
Cohesion: 0.15
Nodes (13): AgentSession, build_agent_system_prompt(), compaction_bounds_long_conversation_history(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, run_agent_prompt(), summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes() (+5 more)

### Community 42 - "alt_screen_enter_seq"
Cohesion: 0.40
Nodes (3): alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), AltScreenGuard

### Community 43 - "ThemeSurface"
Cohesion: 0.67
Nodes (3): ThemeSurface, SlatePill, TransparentBorderless

### Community 44 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 45 - "Palette"
Cohesion: 0.14
Nodes (14): handle_editor_cmd(), handle_init_cmd(), print_help_multi(), run_build_fix_quick(), centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_reply_blue(), logo_lines() (+6 more)

### Community 46 - "rate_limit.rs"
Cohesion: 0.18
Nodes (12): RateLimitConfig, current_usage(), effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation (+4 more)

### Community 47 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 48 - "EscapeAction"
Cohesion: 0.40
Nodes (5): EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab

### Community 49 - "path"
Cohesion: 0.06
Nodes (49): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+41 more)

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `F2`, `ShiftEnter`, `ShiftF2`, `ShiftTab` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 245 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `commands.rs` to `tui.rs`, `main.rs`, `run_interactive`, `memory.rs`, `cli_integration.rs`, `security_audit.rs`, `theme.rs`, `config.rs`, `session.rs`, `read_prompt_tty_docked`, `pick_stock_overlay`, `MemoryStore`, `AgentMode`, `subagent.rs`, `redraw_stock_dock_screen_with_overlay`, `AccessMode`, `UiMode`, `agent.rs`, `ThemeSurface`, `rate_limit.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `F2`, `ShiftEnter` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10227272727272728 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `Palette` to `tui.rs`, `main.rs`, `run_interactive`, `markdown.rs`, `cli_integration.rs`, `AccessMode`, `UiMode`, `redraw_stock_dock_screen_with_overlay`, `security_audit.rs`, `theme.rs`, `config.rs`, `read_prompt_tty_docked`, `pick_stock_overlay`, `commands.rs`, `MemoryStore`, `super`, `ensure_private_dir`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06734867860187553 - nodes in this community are weakly interconnected._