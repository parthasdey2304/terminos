# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 45 files · ~69,063 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1034 nodes · 2785 edges · 49 communities (33 shown, 16 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 191 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `eec6cbf5`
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
- theme.rs
- config.rs
- memory.rs
- apt/add-repo.sh
- redraw_stock_dock_screen
- pacman/add-repo.sh
- install.ps1
- hooks.rs
- now_unix_secs
- commands.rs
- uninstall.sh
- path_complete.rs
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- redraw_prompt_with_suggestions
- ecc_items_and_eval_runs_persist_cleanly
- agent.rs
- poll_raw_byte_timeout
- commands.rs
- read_prompt_tty_docked
- EscapeAction
- main.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 83 edges
2. `Config` - 77 edges
3. `MemoryStore` - 73 edges
4. `run_interactive()` - 48 edges
5. `read_prompt_tty_docked()` - 35 edges
6. `main()` - 35 edges
7. `read_prompt_tty()` - 34 edges
8. `run_agent_prompt()` - 31 edges
9. `run_harness_agent()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `themes_dir()` --calls--> `config_dir()`  [INFERRED]
  src/theme.rs → src/config.rs
- `build_footer_status()` --calls--> `resolve_active_theme()`  [INFERRED]
  src/commands.rs → src/theme.rs
- `run_harness_agent()` --calls--> `resolve_active_theme()`  [INFERRED]
  src/commands.rs → src/theme.rs
- `handle_ui_cmd()` --calls--> `scaffold_custom_theme()`  [INFERRED]
  src/commands.rs → src/theme.rs
- `scaffold_custom_theme()` --calls--> `ensure_private_dir()`  [INFERRED]
  src/theme.rs → src/config.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (49 total, 16 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.09
Nodes (29): compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), decode_leader_key(), decode_special_escape(), decode_wheel_direction(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+21 more)

### Community 1 - "session.rs"
Cohesion: 0.20
Nodes (23): append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session(), fork_session() (+15 more)

### Community 2 - "Palette"
Cohesion: 0.30
Nodes (4): handle_editor_cmd(), format_reply_blue(), Palette, print_reply_blue()

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "provider.rs"
Cohesion: 0.09
Nodes (35): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+27 more)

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
Cohesion: 0.15
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.19
Nodes (16): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+8 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.06
Nodes (47): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+39 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.08
Nodes (36): TuiAgentObserver, TuiAgentObserver<'a>, apply_theme_preset(), BoxGlyphs, BUILTIN_THEME_PRESETS, current_rss_kb(), def_accent(), def_assistant() (+28 more)

### Community 14 - "config.rs"
Cohesion: 0.08
Nodes (47): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir(), config_path() (+39 more)

### Community 15 - "memory.rs"
Cohesion: 0.11
Nodes (12): chunking_keeps_each_chunk_small_and_bounded(), compact_line(), EccPluginRow, EvalRunRow, insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND, MAX_MEMORY_CONTEXT_CHARS (+4 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "redraw_stock_dock_screen"
Cohesion: 0.15
Nodes (13): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), matching_palette_commands() (+5 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "hooks.rs"
Cohesion: 0.07
Nodes (37): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+29 more)

### Community 21 - "now_unix_secs"
Cohesion: 0.16
Nodes (8): build_fts_query(), compact_cwd(), format_relative_age(), fts_query_sanitizes_special_characters(), MemoryChunk, now_unix_secs(), numbered_prompt_history_tracks_code_vs_gemini_and_recalls_by_id(), recalls_week_old_episode_and_caps_total_context()

### Community 22 - "commands.rs"
Cohesion: 0.18
Nodes (24): build_footer_status(), handle_a11y_audit_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_init_cmd(), handle_plugin_cmd(), handle_security_scan_cmd(), handle_session_cmd() (+16 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "path_complete.rs"
Cohesion: 0.27
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 34 - "redraw_prompt_with_suggestions"
Cohesion: 0.20
Nodes (12): HistoryEntry, cap_ghost_suffix(), ghost_suffix_is_capped_to_20_chars_and_bang_history_parses(), history_autosuggestion_picks_most_recent_match(), lookup_bang_history(), matching_history_suggestion(), matching_slash_commands(), parse_bang_history_num() (+4 more)

### Community 37 - "agent.rs"
Cohesion: 0.05
Nodes (43): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+35 more)

### Community 38 - "poll_raw_byte_timeout"
Cohesion: 0.33
Nodes (7): GetNumberOfConsoleInputEvents(), poll_raw_byte_timeout(), PollByte, Byte, Eof, Timeout, Sleep()

### Community 40 - "commands.rs"
Cohesion: 0.15
Nodes (27): apply_multi_model_selection(), base64_encode(), cycle_recent_model(), handle_btw_cmd(), handle_copy_cmd(), handle_eval_cmd(), handle_hooks_cmd(), handle_model_cmd_multi() (+19 more)

### Community 41 - "read_prompt_tty_docked"
Cohesion: 0.16
Nodes (22): char_to_byte_idx(), clear_suggestions_and_draw_plain(), consume_x10_mouse_tail(), decode_utf8_char(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd (+14 more)

### Community 44 - "EscapeAction"
Cohesion: 0.40
Nodes (5): EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab

### Community 45 - "main.rs"
Cohesion: 0.13
Nodes (23): save_api_key(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), apply_access_selection(), build_stock_dock_context() (+15 more)

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `ToggleMode`, `CycleRecentModel`, `Exit`, `F2` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 246 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `commands.rs` to `tui.rs`, `session.rs`, `provider.rs`, `agent.rs`, `cli_integration.rs`, `memory.rs`, `read_prompt_tty_docked`, `main.rs`, `config.rs`, `theme.rs`, `redraw_stock_dock_screen`, `hooks.rs`, `commands.rs`, `UiMode`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `ToggleMode`, `CycleRecentModel` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09247311827956989 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `commands.rs` to `session.rs`, `ecc_items_and_eval_runs_persist_cleanly`, `agent.rs`, `Connection`, `commands.rs`, `main.rs`, `config.rs`, `memory.rs`, `hooks.rs`, `now_unix_secs`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10195035460992907 - nodes in this community are weakly interconnected._