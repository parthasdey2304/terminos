# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~89,380 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1163 nodes · 3284 edges · 50 communities (42 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 234 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2ac52d7d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- main.rs
- Palette
- shell_detect.rs
- SubagentHub
- execute_builtin_tool
- gemini.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- hooks.rs
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- provider.rs
- apt/add-repo.sh
- SubagentStatus
- pacman/add-repo.sh
- install.ps1
- ui.rs
- evals.rs
- read_prompt_tty_docked
- uninstall.sh
- super
- session.rs
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- context.rs
- subagent.rs
- shell_detect.rs
- snapshot.rs
- decode_wheel_direction
- path
- agent.rs
- MemoryStore
- AgentMode
- monitor_live_split_until
- executor.rs
- commands.rs
- Scrollback
- EscapeAction
- ThemeSurface

## God Nodes (most connected - your core abstractions)
1. `Palette` - 107 edges
2. `Config` - 100 edges
3. `MemoryStore` - 86 edges
4. `run_interactive()` - 57 edges
5. `read_prompt_tty_docked()` - 44 edges
6. `read_prompt_tty()` - 36 edges
7. `main()` - 35 edges
8. `run_agent_prompt_with_limits()` - 29 edges
9. `run_harness_agent()` - 27 edges
10. `Scrollback` - 26 edges

## Surprising Connections (you probably didn't know these)
- `build_footer_status()` --calls--> `load_all_mcp_servers()`  [INFERRED]
  src/commands.rs → src/mcp.rs
- `build_footer_status()` --calls--> `render_footer_bar()`  [INFERRED]
  src/commands.rs → src/theme.rs
- `run_harness_agent()` --calls--> `run_agent_prompt()`  [INFERRED]
  src/commands.rs → src/agent.rs
- `run_harness_agent()` --calls--> `build_progressive_ecc_context()`  [INFERRED]
  src/commands.rs → src/ecc.rs
- `run_harness_agent()` --calls--> `load_ecc_item_body()`  [INFERRED]
  src/commands.rs → src/ecc.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (50 total, 8 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (32): format_fish_grid_lines(), longest_common_prefix(), PathMatch, cap_ghost_suffix(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+24 more)

### Community 1 - "main.rs"
Cohesion: 0.16
Nodes (22): handle_themes_cmd(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, apply_access_selection(), build_stock_dock_context(), connect_in_stock_ui() (+14 more)

### Community 2 - "Palette"
Cohesion: 0.17
Nodes (15): handle_editor_cmd(), append_session_entry(), confirm_if_high_risk(), current_logo_lines(), execute_task(), execute_task_capture(), handle_clear_screen_cmd(), run_direct_command() (+7 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "SubagentHub"
Cohesion: 0.17
Nodes (3): hub_tracks_tabs_resizing_and_mouse_drag(), is_split_open(), SubagentHub

### Community 5 - "execute_builtin_tool"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "gemini.rs"
Cohesion: 0.10
Nodes (32): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+24 more)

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
Nodes (23): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), poll_raw_byte_timeout(), PollByte (+15 more)

### Community 11 - "hooks.rs"
Cohesion: 0.10
Nodes (28): contains_real_secret_literal(), HookCommandEntry, HookDecision, Allow, Deny, Note, HookRuleEntry, hooks_config_path() (+20 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.06
Nodes (40): TuiAgentObserver<'a>, UiMode, Custom, Minimal, OpenCode, Split, Terminos, apply_theme_preset() (+32 more)

### Community 14 - "config.rs"
Cohesion: 0.12
Nodes (30): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_path() (+22 more)

### Community 15 - "provider.rs"
Cohesion: 0.14
Nodes (16): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+8 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "SubagentStatus"
Cohesion: 0.15
Nodes (11): MouseSplitAction, None, Redraw, ScrollLeftDown, ScrollLeftUp, SubagentStatus, Done, Failed (+3 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "ui.rs"
Cohesion: 0.20
Nodes (10): centered_hero_centers_terminos_without_black_background(), colors_enabled(), expand_scrollback_line(), format_user_message_right(), LogoInfo, render_centered_hero(), TERMINOS_ART, TERMINOS_GRADIENT (+2 more)

### Community 21 - "evals.rs"
Cohesion: 0.23
Nodes (9): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+1 more)

### Community 22 - "read_prompt_tty_docked"
Cohesion: 0.16
Nodes (23): HistoryEntry, replace_token_in_buf(), char_to_byte_idx(), consume_x10_mouse_tail(), decode_utf8_char(), edit_text_buffer(), lookup_bang_history(), prompt_stock_inline_input() (+15 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.21
Nodes (7): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), grid_layout_formats_multiple_files_compactly(), MAX_DIR_ENTRIES, MAX_GRID_ROWS, PathCompletionResult

### Community 25 - "session.rs"
Cohesion: 0.05
Nodes (45): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+37 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "context.rs"
Cohesion: 0.24
Nodes (11): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+3 more)

### Community 36 - "subagent.rs"
Cohesion: 0.17
Nodes (22): handle_subagent_cmd(), memory_db_path(), load_ecc_item_body(), continue_subagent_tab(), execute_subagent_tool(), format_batch_reports(), GLOBAL_HUB, hub() (+14 more)

### Community 37 - "shell_detect.rs"
Cohesion: 0.29
Nodes (11): BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file(), is_terminal_statement() (+3 more)

### Community 38 - "snapshot.rs"
Cohesion: 0.35
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 39 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 40 - "path"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

### Community 41 - "agent.rs"
Cohesion: 0.06
Nodes (54): AgentEvent, AssistantReply, Phase, RateLimitCleared, RateLimitWait, Todos, ToolEnd, ToolStart (+46 more)

### Community 43 - "MemoryStore"
Cohesion: 0.19
Nodes (6): handle_subagent_followup(), handle_timeline_cmd(), build_progressive_ecc_context(), handle_clear_cmd(), handle_history_cmd(), MemoryStore

### Community 44 - "AgentMode"
Cohesion: 0.20
Nodes (6): AgentMode, Build, Plan, SystemDesign, render_footer_bar(), StatusBarContext

### Community 48 - "monitor_live_split_until"
Cohesion: 0.22
Nodes (7): hub_version(), monitor_live_split_until(), parse_sgr_mouse_fields(), read_raw_byte_timeout(), run_diff_pager(), split_pane_renders_tabs_and_parses_mouse_drag(), terminal_size()

### Community 49 - "executor.rs"
Cohesion: 0.25
Nodes (14): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+6 more)

### Community 51 - "commands.rs"
Cohesion: 0.11
Nodes (40): AgentSession, compaction_bounds_long_conversation_history(), apply_multi_model_selection(), base64_encode(), build_footer_status(), cycle_recent_model(), handle_a11y_audit_cmd(), handle_btw_cmd() (+32 more)

### Community 58 - "Scrollback"
Cohesion: 0.11
Nodes (25): current_split_layout(), SplitPaneLayout, compute_stock_box_geometry(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry(), compute_upward_overlay_rows() (+17 more)

### Community 59 - "EscapeAction"
Cohesion: 0.25
Nodes (8): decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab, leader_and_special_escape_decoders_handle_opencode_keybinds()

### Community 61 - "ThemeSurface"
Cohesion: 0.67
Nodes (3): ThemeSurface, SlatePill, TransparentBorderless

## Knowledge Gaps
- **66 isolated node(s):** `terminos`, `Command`, `FileExists`, `Grep`, `Allow` (+61 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 266 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `commands.rs` to `tui.rs`, `main.rs`, `Palette`, `subagent.rs`, `execute_builtin_tool`, `gemini.rs`, `agent.rs`, `MemoryStore`, `AgentMode`, `theme.rs`, `config.rs`, `provider.rs`, `hooks.rs`, `monitor_live_split_until`, `read_prompt_tty_docked`, `session.rs`, `Scrollback`, `ThemeSurface`?**
  _High betweenness centrality (0.071) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Command`, `FileExists` to the rest of the system?**
  _66 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09982174688057041 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `MemoryStore` to `main.rs`, `Palette`, `subagent.rs`, `snapshot.rs`, `agent.rs`, `install.sh`, `config.rs`, `commands.rs`, `evals.rs`, `session.rs`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09948979591836735 - nodes in this community are weakly interconnected._