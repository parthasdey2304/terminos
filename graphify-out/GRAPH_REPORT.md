# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~76,289 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1074 nodes · 2904 edges · 52 communities (41 shown, 11 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f0497a09`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- snapshot.rs
- memory.rs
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
- UiThemeSpec
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- hooks.rs
- subagent.rs
- redraw_stock_dock_screen_with_overlay
- redraw_prompt_with_suggestions
- UiMode
- AgentSession
- build_footer_status
- ThemeSurface
- agent.rs
- commands.rs
- EccCounts
- evals.rs
- context.rs
- shell_detect.rs
- pathbuf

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
- `main()` --calls--> `load_config()`  [INFERRED]
  src/main.rs → src/config.rs
- `main()` --calls--> `memory_db_path()`  [INFERRED]
  src/main.rs → src/config.rs
- `main()` --calls--> `save_config()`  [INFERRED]
  src/main.rs → src/config.rs
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (52 total, 11 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (30): cap_ghost_suffix(), decode_leader_key(), decode_special_escape(), decode_wheel_direction(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT (+22 more)

### Community 1 - "snapshot.rs"
Cohesion: 0.35
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 2 - "memory.rs"
Cohesion: 0.09
Nodes (18): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), EccPluginRow, EvalRunRow, fts_query_sanitizes_special_characters(), insert_chunks_for_kind() (+10 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.07
Nodes (33): append_bounded(), apply_color_env(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward(), run_command() (+25 more)

### Community 4 - "ecc.rs"
Cohesion: 0.17
Nodes (22): handle_plugin_cmd(), config_dir(), ensure_private_dir(), home_dir(), add_custom_item(), add_plugin_from_source(), build_progressive_ecc_context(), copy_dir_recursive() (+14 more)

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
Cohesion: 0.14
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.19
Nodes (16): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+8 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.16
Nodes (15): handle_a11y_audit_cmd(), contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit() (+7 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.13
Nodes (17): def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err(), def_muted(), def_ok(), def_tool() (+9 more)

### Community 14 - "config.rs"
Cohesion: 0.12
Nodes (30): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_path() (+22 more)

### Community 15 - "session.rs"
Cohesion: 0.20
Nodes (24): now_unix_secs(), append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session() (+16 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.13
Nodes (20): HistoryEntry, char_to_byte_idx(), history_autosuggestion_picks_most_recent_match(), lookup_bang_history(), matching_history_suggestion(), matching_slash_commands(), PromptOutcome, CycleRecentModel (+12 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "pick_stock_overlay"
Cohesion: 0.16
Nodes (18): consume_x10_mouse_tail(), decode_utf8_char(), GetNumberOfConsoleInputEvents(), pick_stock_overlay(), poll_raw_byte_timeout(), PollByte, Byte, Eof (+10 more)

### Community 21 - "commands.rs"
Cohesion: 0.21
Nodes (21): apply_multi_model_selection(), base64_encode(), cycle_recent_model(), handle_btw_cmd(), handle_copy_cmd(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_security_scan_cmd() (+13 more)

### Community 22 - "MemoryStore"
Cohesion: 0.13
Nodes (6): handle_diff_cmd(), handle_timeline_cmd(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, MemoryStore, numbered_prompt_history_tracks_code_vs_gemini_and_recalls_by_id()

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.27
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "UiThemeSpec"
Cohesion: 0.16
Nodes (14): TuiAgentObserver, TuiAgentObserver<'a>, apply_theme_preset(), BoxGlyphs, def_sidebar_sections(), render_split_sidebar_lines(), render_todo_lines(), render_tool_card() (+6 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "hooks.rs"
Cohesion: 0.24
Nodes (14): HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path(), load_hook_rules() (+6 more)

### Community 37 - "subagent.rs"
Cohesion: 0.15
Nodes (13): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+5 more)

### Community 38 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.19
Nodes (14): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry() (+6 more)

### Community 39 - "redraw_prompt_with_suggestions"
Cohesion: 0.22
Nodes (11): clear_suggestions_and_draw_plain(), compute_prompt_layout(), prompt_layout_positions_cursor_across_wrapped_lines(), prompt_layout_wraps_long_input_cleanly_on_word_boundaries(), PromptRenderState, PromptWrappedLayout, redraw_prompt_with_suggestions(), strip_ansi_plain() (+3 more)

### Community 40 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 41 - "AgentSession"
Cohesion: 0.33
Nodes (3): AgentSession, compaction_bounds_long_conversation_history(), handle_session_cmd()

### Community 42 - "build_footer_status"
Cohesion: 0.29
Nodes (7): build_footer_status(), handle_stats_cmd(), current_rss_kb(), format_rss_badge(), render_footer_bar(), render_stock_mode_bar_plain(), StatusBarContext

### Community 43 - "ThemeSurface"
Cohesion: 0.67
Nodes (3): ThemeSurface, SlatePill, TransparentBorderless

### Community 44 - "agent.rs"
Cohesion: 0.10
Nodes (29): build_agent_system_prompt(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes(), AgentMode, Build, Plan (+21 more)

### Community 45 - "commands.rs"
Cohesion: 0.06
Nodes (59): run_agent_prompt(), handle_editor_cmd(), handle_init_cmd(), print_help_multi(), run_build_fix_quick(), RateLimitConfig, alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq() (+51 more)

### Community 49 - "evals.rs"
Cohesion: 0.20
Nodes (12): handle_eval_cmd(), eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite (+4 more)

### Community 50 - "context.rs"
Cohesion: 0.18
Nodes (12): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+4 more)

### Community 51 - "shell_detect.rs"
Cohesion: 0.29
Nodes (11): BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file(), is_terminal_statement() (+3 more)

### Community 53 - "pathbuf"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `Allow`, `Note`, `Critical`, `High` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 246 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `commands.rs` to `tui.rs`, `ecc.rs`, `cli_integration.rs`, `install.sh`, `security_audit.rs`, `theme.rs`, `config.rs`, `read_prompt_tty_docked`, `pick_stock_overlay`, `commands.rs`, `MemoryStore`, `super`, `UiThemeSpec`, `markdown.rs`, `subagent.rs`, `redraw_stock_dock_screen_with_overlay`, `redraw_prompt_with_suggestions`, `AgentSession`, `build_footer_status`, `evals.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Allow`, `Note` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08266129032258064 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `commands.rs` to `tui.rs`, `memory.rs`, `cli_integration.rs`, `theme.rs`, `config.rs`, `session.rs`, `read_prompt_tty_docked`, `pick_stock_overlay`, `UiThemeSpec`, `hooks.rs`, `subagent.rs`, `redraw_stock_dock_screen_with_overlay`, `UiMode`, `AgentSession`, `build_footer_status`, `ThemeSurface`, `agent.rs`, `commands.rs`, `evals.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `memory.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09032258064516129 - nodes in this community are weakly interconnected._