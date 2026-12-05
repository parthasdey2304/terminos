# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 45 files · ~68,477 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1027 nodes · 2771 edges · 49 communities (35 shown, 14 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 191 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `998eb765`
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
- render_stock_composer_meta_row
- apt/add-repo.sh
- redraw_stock_dock_screen
- pacman/add-repo.sh
- install.ps1
- hooks.rs
- TodoStatus
- commands.rs
- uninstall.sh
- path_complete.rs
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- read_line_from_bytes
- render_todo_lines
- agent.rs
- scaffold_custom_theme
- WheelDirection
- Config
- read_prompt_tty
- EscapeAction
- main.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 83 edges
2. `Config` - 77 edges
3. `MemoryStore` - 73 edges
4. `run_interactive()` - 48 edges
5. `main()` - 35 edges
6. `read_prompt_tty_docked()` - 35 edges
7. `read_prompt_tty()` - 34 edges
8. `run_agent_prompt()` - 31 edges
9. `run_harness_agent()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `build_footer_status()` --calls--> `load_all_mcp_servers()`  [INFERRED]
  src/commands.rs → src/mcp.rs
- `build_footer_status()` --calls--> `resolve_active_theme()`  [INFERRED]
  src/commands.rs → src/theme.rs
- `run_harness_agent()` --calls--> `run_agent_prompt()`  [INFERRED]
  src/commands.rs → src/agent.rs
- `run_harness_agent()` --calls--> `save_config()`  [INFERRED]
  src/commands.rs → src/config.rs
- `run_harness_agent()` --calls--> `run_post_tool_hooks()`  [INFERRED]
  src/commands.rs → src/hooks.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (49 total, 14 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.09
Nodes (27): cap_ghost_suffix(), compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT (+19 more)

### Community 1 - "session.rs"
Cohesion: 0.05
Nodes (45): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+37 more)

### Community 2 - "Palette"
Cohesion: 0.13
Nodes (16): handle_editor_cmd(), TuiAgentObserver, apply_theme_preset(), render_tool_card(), render_working_banner(), resolve_active_theme(), style_diff_line(), UiThemeSpec (+8 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "provider.rs"
Cohesion: 0.08
Nodes (35): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+27 more)

### Community 5 - "memory.rs"
Cohesion: 0.17
Nodes (32): AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob(), exec_grep() (+24 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.10
Nodes (32): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+24 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.09
Nodes (46): handle_mcp_cmd(), config_dir(), ensure_private_dir(), home_dir(), add_custom_item(), add_plugin_from_source(), copy_dir_recursive(), file_mtime_secs() (+38 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.16
Nodes (20): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), RawGuard, read() (+12 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.05
Nodes (53): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+45 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.16
Nodes (12): BUILTIN_THEME_PRESETS, def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err(), def_muted(), def_ok() (+4 more)

### Community 14 - "config.rs"
Cohesion: 0.12
Nodes (30): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_path() (+22 more)

### Community 15 - "render_stock_composer_meta_row"
Cohesion: 0.20
Nodes (11): ThemeSurface, SlatePill, TransparentBorderless, current_rss_kb(), format_rss_badge(), git_branch_short(), render_stock_composer_meta_row(), render_stock_footer_line() (+3 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "redraw_stock_dock_screen"
Cohesion: 0.19
Nodes (8): ComposerLayout, compute_composer_lines(), matching_palette_commands(), redraw_stock_dock_screen(), Scrollback, scrollback_scrolls_up_and_down_cleanly(), visible_char_len(), visible_len_strips_ansi()

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "hooks.rs"
Cohesion: 0.10
Nodes (28): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+20 more)

### Community 21 - "TodoStatus"
Cohesion: 0.18
Nodes (9): TodoStatus, CommitToGithub, Done, Failed, GettingInfo, Listed, SecurityCheck, Skipped (+1 more)

### Community 22 - "commands.rs"
Cohesion: 0.14
Nodes (36): base64_encode(), build_footer_status(), exec_mcp_tool(), handle_a11y_audit_cmd(), handle_btw_cmd(), handle_copy_cmd(), handle_diff_cmd(), handle_ecc_item_cmd() (+28 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "path_complete.rs"
Cohesion: 0.21
Nodes (15): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+7 more)

### Community 25 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 34 - "read_line_from_bytes"
Cohesion: 0.36
Nodes (6): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), utf8_width()

### Community 35 - "render_todo_lines"
Cohesion: 0.25
Nodes (5): BoxGlyphs, def_sidebar_sections(), render_todo_lines(), renders_todo_badges_and_working_banner_without_panics(), TodoItem

### Community 37 - "agent.rs"
Cohesion: 0.05
Nodes (45): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+37 more)

### Community 38 - "scaffold_custom_theme"
Cohesion: 0.50
Nodes (5): list_custom_themes(), load_custom_theme(), sanitize_theme_name(), scaffold_custom_theme(), themes_dir()

### Community 39 - "WheelDirection"
Cohesion: 0.67
Nodes (3): WheelDirection, Down, Up

### Community 40 - "Config"
Cohesion: 0.20
Nodes (15): apply_multi_model_selection(), cycle_recent_model(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_settings_cmd(), handle_ui_cmd(), Config, save_config() (+7 more)

### Community 41 - "read_prompt_tty"
Cohesion: 0.20
Nodes (17): HistoryEntry, replace_token_in_buf(), char_to_byte_idx(), decode_wheel_direction(), history_autosuggestion_picks_most_recent_match(), lookup_bang_history(), matching_history_suggestion(), PromptOutcome (+9 more)

### Community 44 - "EscapeAction"
Cohesion: 0.25
Nodes (8): decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab, leader_and_special_escape_decoders_handle_opencode_keybinds()

### Community 45 - "main.rs"
Cohesion: 0.15
Nodes (19): alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), apply_access_selection(), confirm_if_high_risk(), execute_task() (+11 more)

## Knowledge Gaps
- **51 isolated node(s):** `terminos`, `Down`, `Up`, `Command`, `FileExists` (+46 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 244 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `commands.rs` to `session.rs`, `agent.rs`, `Config`, `install.sh`, `read_prompt_tty`, `Parthasdey.Terminos.installer.yaml`, `main.rs`, `config.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Down`, `Up` to the rest of the system?**
  _51 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09425287356321839 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `tui.rs`, `session.rs`, `Palette`, `provider.rs`, `agent.rs`, `cli_integration.rs`, `memory.rs`, `read_prompt_tty`, `main.rs`, `config.rs`, `render_stock_composer_meta_row`, `theme.rs`, `redraw_stock_dock_screen`, `hooks.rs`, `commands.rs`, `UiMode`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `session.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05028305028305028 - nodes in this community are weakly interconnected._