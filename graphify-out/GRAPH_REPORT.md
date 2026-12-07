# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~76,994 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1077 nodes · 2916 edges · 44 communities (35 shown, 9 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `cda747ab`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- Palette
- commands.rs
- shell_detect.rs
- ecc.rs
- tools.rs
- gemini.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- security_audit.rs
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- evals.rs
- apt/add-repo.sh
- read_prompt_tty_docked
- pacman/add-repo.sh
- install.ps1
- decode_utf8_char
- shell_detect.rs
- context.rs
- uninstall.sh
- super
- session.rs
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- path
- load_all_mcp_servers
- redraw_stock_dock_screen_with_overlay
- decode_wheel_direction
- agent.rs
- super
- rate_limit.rs
- executor.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 99 edges
2. `Config` - 86 edges
3. `MemoryStore` - 79 edges
4. `read_prompt_tty_docked()` - 38 edges
5. `read_prompt_tty()` - 34 edges
6. `run_agent_prompt()` - 31 edges
7. `run_interactive()` - 27 edges
8. `Scrollback` - 26 edges
9. `redraw_stock_dock_screen_with_overlay()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `connect_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs
- `pick_access_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs
- `pick_model_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs
- `pick_settings_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs
- `pick_themes_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (44 total, 9 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (33): cap_ghost_suffix(), clear_suggestions_and_draw_plain(), ComposerLayout, compute_composer_lines(), compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), decode_leader_key() (+25 more)

### Community 1 - "Palette"
Cohesion: 0.06
Nodes (73): apply_multi_model_selection(), build_footer_status(), cycle_recent_model(), handle_btw_cmd(), handle_diff_cmd(), handle_eval_cmd(), handle_hooks_cmd(), handle_model_cmd_multi() (+65 more)

### Community 2 - "commands.rs"
Cohesion: 0.15
Nodes (13): base64_encode(), exec_mcp_tool(), handle_copy_cmd(), handle_ecc_item_cmd(), handle_editor_cmd(), handle_init_cmd(), print_help_multi(), run_build_fix_quick() (+5 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "ecc.rs"
Cohesion: 0.17
Nodes (18): ensure_private_dir(), add_custom_item(), add_plugin_from_source(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir(), index_plugins_dir() (+10 more)

### Community 5 - "tools.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "gemini.rs"
Cohesion: 0.06
Nodes (48): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+40 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.19
Nodes (16): call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), extract_mcp_call_text(), list_http_mcp_tools(), list_mcp_tools(), list_stdio_mcp_tools(), McpFileFormat (+8 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.18
Nodes (17): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+9 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.10
Nodes (31): handle_a11y_audit_cmd(), contains_real_secret_literal(), describe_hooks(), HookCommandEntry, HookDecision, Allow, Deny, Note (+23 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.05
Nodes (47): TuiAgentObserver, TuiAgentObserver<'a>, AgentMode, Build, Plan, SystemDesign, UiMode, Custom (+39 more)

### Community 14 - "config.rs"
Cohesion: 0.12
Nodes (26): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir() (+18 more)

### Community 15 - "evals.rs"
Cohesion: 0.20
Nodes (11): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+3 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.12
Nodes (25): HistoryEntry, char_to_byte_idx(), history_autosuggestion_picks_most_recent_match(), lookup_bang_history(), matching_history_suggestion(), matching_palette_commands(), matching_slash_commands(), PromptOutcome (+17 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "decode_utf8_char"
Cohesion: 0.27
Nodes (8): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), read_line_tty_inner(), read_secret_line(), utf8_width()

### Community 21 - "shell_detect.rs"
Cohesion: 0.27
Nodes (12): extra_user_bin_dirs(), BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file() (+4 more)

### Community 22 - "context.rs"
Cohesion: 0.23
Nodes (10): build_system_snapshot(), detect_available_tools(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), read_terminal_session_context() (+2 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.22
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "session.rs"
Cohesion: 0.06
Nodes (45): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+37 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "path"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

### Community 37 - "load_all_mcp_servers"
Cohesion: 0.47
Nodes (8): handle_mcp_cmd(), add_mcp_server(), load_all_mcp_servers(), read_mcp_file(), remove_mcp_server(), terminos_mcp_path(), toggle_mcp_server(), write_terminos_mcp_file()

### Community 38 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.15
Nodes (21): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), GetNumberOfConsoleInputEvents(), OverlaySpec, pick_stock_overlay() (+13 more)

### Community 39 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 41 - "agent.rs"
Cohesion: 0.06
Nodes (50): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+42 more)

### Community 45 - "super"
Cohesion: 0.22
Nodes (6): centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_user_message_right(), TERMINOS_ART, TERMINOS_GRADIENT, user_message_right_aligns_bubble_inside_terminal_width()

### Community 46 - "rate_limit.rs"
Cohesion: 0.16
Nodes (9): RateLimitConfig, effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS (+1 more)

### Community 49 - "executor.rs"
Cohesion: 0.25
Nodes (12): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+4 more)

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `ToggleMode`, `CycleRecentModel`, `Exit`, `F2` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 245 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `Palette` to `tui.rs`, `commands.rs`, `markdown.rs`, `load_all_mcp_servers`, `gemini.rs`, `redraw_stock_dock_screen_with_overlay`, `enter_raw_mode`, `security_audit.rs`, `theme.rs`, `config.rs`, `super`, `read_prompt_tty_docked`, `super`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `ToggleMode`, `CycleRecentModel` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08403361344537816 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Palette` to `tui.rs`, `commands.rs`, `tools.rs`, `gemini.rs`, `redraw_stock_dock_screen_with_overlay`, `agent.rs`, `security_audit.rs`, `theme.rs`, `config.rs`, `rate_limit.rs`, `read_prompt_tty_docked`, `session.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `Palette` be split into smaller, more focused modules?**
  _Cohesion score 0.0645227788084931 - nodes in this community are weakly interconnected._