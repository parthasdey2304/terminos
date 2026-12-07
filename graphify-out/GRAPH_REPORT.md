# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~73,783 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1061 nodes · 2869 edges · 47 communities (35 shown, 12 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 192 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cbc63524`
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
- Parthasdey.Terminos.installer.yaml
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- memory.rs
- apt/add-repo.sh
- redraw_stock_dock_screen
- pacman/add-repo.sh
- install.ps1
- hooks.rs
- .open_in_memory
- commands.rs
- uninstall.sh
- path_complete.rs
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- ecc_items_and_eval_runs_persist_cleanly
- agent.rs
- rate_limit.rs
- redraw_stock_dock_screen
- Config
- read_prompt_tty_docked
- read_line_from_bytes
- decode_wheel_direction
- ThemeSurface
- main.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 89 edges
2. `Config` - 77 edges
3. `MemoryStore` - 73 edges
4. `run_interactive()` - 51 edges
5. `main()` - 36 edges
6. `read_prompt_tty()` - 35 edges
7. `read_prompt_tty_docked()` - 35 edges
8. `run_agent_prompt()` - 31 edges
9. `run_harness_agent()` - 24 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs
- `redraw_prompt_with_suggestions()` --calls--> `complete_path_token()`  [INFERRED]
  src/tui.rs → src/path_complete.rs
- `redraw_prompt_with_suggestions()` --calls--> `format_fish_grid_lines()`  [INFERRED]
  src/tui.rs → src/path_complete.rs
- `handle_memory_cmd()` --calls--> `now_unix_secs()`  [INFERRED]
  src/main.rs → src/memory.rs
- `run_command_pty()` --calls--> `cfmakeraw()`  [INFERRED]
  src/executor.rs → src/tui.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (47 total, 12 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (31): HistoryEntry, cap_ghost_suffix(), compute_prompt_layout(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, EXIT_ON_SIGINT (+23 more)

### Community 1 - "session.rs"
Cohesion: 0.20
Nodes (24): now_unix_secs(), append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session() (+16 more)

### Community 2 - "Palette"
Cohesion: 0.20
Nodes (8): current_logo_lines(), handle_clear_screen_cmd(), centered_hero_centers_terminos_without_black_background(), colors_enabled(), logo_lines(), LogoInfo, Palette, render_centered_hero()

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "executor.rs"
Cohesion: 0.11
Nodes (22): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+14 more)

### Community 5 - "memory.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.06
Nodes (49): load_api_key(), build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+41 more)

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
Cohesion: 0.14
Nodes (22): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), poll_raw_byte_timeout(), PollByte (+14 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.06
Nodes (44): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+36 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.08
Nodes (38): build_footer_status(), TuiAgentObserver, apply_theme_preset(), BoxGlyphs, BUILTIN_THEME_PRESETS, current_rss_kb(), custom_ui_builder_guide(), def_accent() (+30 more)

### Community 14 - "config.rs"
Cohesion: 0.08
Nodes (47): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir(), config_path() (+39 more)

### Community 15 - "memory.rs"
Cohesion: 0.09
Nodes (19): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), EccPluginRow, EvalRunRow, format_relative_age(), fts_query_sanitizes_special_characters() (+11 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "redraw_stock_dock_screen"
Cohesion: 0.26
Nodes (5): clear_suggestions_and_draw_plain(), read_prompt_tty(), Scrollback, scrollback_scrolls_up_and_down_cleanly(), terminal_size()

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
Cohesion: 0.16
Nodes (32): base64_encode(), handle_a11y_audit_cmd(), handle_btw_cmd(), handle_copy_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_editor_cmd(), handle_eval_cmd() (+24 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "path_complete.rs"
Cohesion: 0.22
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 34 - "markdown.rs"
Cohesion: 0.15
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 37 - "agent.rs"
Cohesion: 0.05
Nodes (53): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+45 more)

### Community 38 - "rate_limit.rs"
Cohesion: 0.17
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 39 - "redraw_stock_dock_screen"
Cohesion: 0.20
Nodes (14): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry() (+6 more)

### Community 40 - "Config"
Cohesion: 0.24
Nodes (14): apply_multi_model_selection(), cycle_recent_model(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_settings_cmd(), handle_themes_cmd(), handle_ui_cmd(), Config (+6 more)

### Community 41 - "read_prompt_tty_docked"
Cohesion: 0.14
Nodes (18): char_to_byte_idx(), decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab (+10 more)

### Community 42 - "read_line_from_bytes"
Cohesion: 0.27
Nodes (8): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), read_line_tty_inner(), read_secret_line(), utf8_width()

### Community 43 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 44 - "ThemeSurface"
Cohesion: 0.67
Nodes (3): ThemeSurface, SlatePill, TransparentBorderless

### Community 45 - "main.rs"
Cohesion: 0.12
Nodes (25): save_api_key(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), confirm_if_high_risk(), current_usage_and_counts() (+17 more)

## Knowledge Gaps
- **53 isolated node(s):** `Eof`, `Timeout`, `Critical`, `High`, `Medium` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 244 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `Palette` to `tui.rs`, `markdown.rs`, `cli_integration.rs`, `redraw_stock_dock_screen`, `Config`, `install.sh`, `read_prompt_tty_docked`, `enter_raw_mode`, `theme.rs`, `config.rs`, `main.rs`, `redraw_stock_dock_screen`, `commands.rs`, `path_complete.rs`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Eof`, `Timeout`, `Critical` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10160427807486631 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `tui.rs`, `session.rs`, `Palette`, `agent.rs`, `cli_integration.rs`, `rate_limit.rs`, `redraw_stock_dock_screen`, `memory.rs`, `read_prompt_tty_docked`, `ThemeSurface`, `theme.rs`, `config.rs`, `main.rs`, `redraw_stock_dock_screen`, `hooks.rs`, `commands.rs`, `UiMode`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10195035460992907 - nodes in this community are weakly interconnected._