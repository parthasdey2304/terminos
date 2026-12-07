# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~74,061 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1064 nodes · 2871 edges · 47 communities (37 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 192 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3b616c67`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- rate_limit.rs
- super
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
- session.rs
- apt/add-repo.sh
- read_prompt_tty_docked
- pacman/add-repo.sh
- install.ps1
- redraw_prompt_with_suggestions
- commands.rs
- uninstall.sh
- super
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- provider.rs
- redraw_stock_dock_screen
- Config
- EscapeAction
- read_line_from_bytes
- agent.rs
- main.rs
- evals.rs
- context.rs
- shell_detect.rs
- pathbuf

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
- `current_logo_lines()` --calls--> `logo_lines()`  [INFERRED]
  src/main.rs → src/ui.rs
- `redraw_stock_dock_screen()` --calls--> `render_centered_hero()`  [INFERRED]
  src/tui.rs → src/ui.rs
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs
- `complete_path_token()` --calls--> `home_dir()`  [INFERRED]
  src/path_complete.rs → src/config.rs
- `read_prompt_tty()` --calls--> `complete_path_token()`  [INFERRED]
  src/tui.rs → src/path_complete.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (47 total, 10 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (24): cap_ghost_suffix(), decode_leader_key(), decode_special_escape(), decode_wheel_direction(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT (+16 more)

### Community 1 - "rate_limit.rs"
Cohesion: 0.22
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 2 - "super"
Cohesion: 0.24
Nodes (7): centered_hero_centers_terminos_without_black_background(), colors_enabled(), logo_lines(), LogoInfo, render_centered_hero(), TERMINOS_ART, TERMINOS_GRADIENT

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "executor.rs"
Cohesion: 0.21
Nodes (12): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+4 more)

### Community 5 - "memory.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.09
Nodes (33): load_api_key(), build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+25 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.08
Nodes (47): exec_mcp_tool(), handle_mcp_cmd(), config_dir(), ensure_private_dir(), home_dir(), add_custom_item(), add_plugin_from_source(), copy_dir_recursive() (+39 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.13
Nodes (24): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), poll_raw_byte_timeout(), PollByte (+16 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.09
Nodes (27): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+19 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.08
Nodes (34): TuiAgentObserver, ThemeSurface, SlatePill, TransparentBorderless, apply_theme_preset(), BoxGlyphs, BUILTIN_THEME_PRESETS, custom_ui_builder_guide() (+26 more)

### Community 14 - "config.rs"
Cohesion: 0.13
Nodes (26): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), configured_provider_keys(), credentials_path() (+18 more)

### Community 15 - "session.rs"
Cohesion: 0.05
Nodes (46): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+38 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (19): HistoryEntry, replace_token_in_buf(), char_to_byte_idx(), lookup_bang_history(), matching_history_suggestion(), PromptOutcome, CycleRecentModel, Exit (+11 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "redraw_prompt_with_suggestions"
Cohesion: 0.22
Nodes (11): clear_suggestions_and_draw_plain(), compute_prompt_layout(), prompt_layout_positions_cursor_across_wrapped_lines(), prompt_layout_wraps_long_input_cleanly_on_word_boundaries(), PromptRenderState, PromptWrappedLayout, redraw_prompt_with_suggestions(), strip_ansi_plain() (+3 more)

### Community 22 - "commands.rs"
Cohesion: 0.14
Nodes (19): base64_encode(), handle_btw_cmd(), handle_copy_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_eval_cmd(), handle_plugin_cmd(), handle_timeline_cmd() (+11 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.31
Nodes (10): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+2 more)

### Community 25 - "UiMode"
Cohesion: 0.11
Nodes (16): build_footer_status(), handle_stats_cmd(), handle_status_multi(), config_path(), UiMode, Custom, Minimal, OpenCode (+8 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 38 - "provider.rs"
Cohesion: 0.09
Nodes (35): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+27 more)

### Community 39 - "redraw_stock_dock_screen"
Cohesion: 0.21
Nodes (13): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry() (+5 more)

### Community 40 - "Config"
Cohesion: 0.19
Nodes (26): apply_multi_model_selection(), cycle_recent_model(), handle_a11y_audit_cmd(), handle_hooks_cmd(), handle_init_cmd(), handle_model_cmd_multi(), handle_security_scan_cmd(), handle_session_cmd() (+18 more)

### Community 41 - "EscapeAction"
Cohesion: 0.40
Nodes (5): EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab

### Community 42 - "read_line_from_bytes"
Cohesion: 0.27
Nodes (8): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), read_line_tty_inner(), read_secret_line(), utf8_width()

### Community 44 - "agent.rs"
Cohesion: 0.06
Nodes (37): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+29 more)

### Community 45 - "main.rs"
Cohesion: 0.11
Nodes (23): handle_editor_cmd(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), build_stock_dock_context(), confirm_if_high_risk() (+15 more)

### Community 49 - "evals.rs"
Cohesion: 0.18
Nodes (10): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+2 more)

### Community 50 - "context.rs"
Cohesion: 0.23
Nodes (10): build_system_snapshot(), detect_available_tools(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), read_terminal_session_context() (+2 more)

### Community 51 - "shell_detect.rs"
Cohesion: 0.27
Nodes (12): extra_user_bin_dirs(), BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file() (+4 more)

### Community 53 - "pathbuf"
Cohesion: 0.42
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `Critical`, `High`, `Medium`, `Safe` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 246 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `Config` to `tui.rs`, `rate_limit.rs`, `memory.rs`, `provider.rs`, `cli_integration.rs`, `redraw_stock_dock_screen`, `security_audit.rs`, `agent.rs`, `theme.rs`, `config.rs`, `main.rs`, `session.rs`, `read_prompt_tty_docked`, `commands.rs`, `UiMode`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Critical`, `High` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10153846153846154 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `main.rs` to `tui.rs`, `markdown.rs`, `super`, `cli_integration.rs`, `redraw_stock_dock_screen`, `Config`, `install.sh`, `enter_raw_mode`, `theme.rs`, `config.rs`, `read_prompt_tty_docked`, `redraw_prompt_with_suggestions`, `commands.rs`, `super`, `UiMode`?**
  _High betweenness centrality (0.071) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10195035460992907 - nodes in this community are weakly interconnected._