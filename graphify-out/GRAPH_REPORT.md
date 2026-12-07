# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~83,546 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1150 nodes · 3249 edges · 62 communities (52 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 223 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9a07c3b1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- main.rs
- commands.rs
- shell_detect.rs
- ecc_items_and_eval_runs_persist_cleanly
- execute_builtin_tool
- gemini.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- security_audit.rs
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- provider.rs
- apt/add-repo.sh
- .is_empty
- pacman/add-repo.sh
- install.ps1
- memory.rs
- ecc.rs
- read_prompt_tty_docked
- uninstall.sh
- super
- session.rs
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- Palette
- SubagentHub
- now_unix_secs
- poll_raw_byte_timeout
- decode_wheel_direction
- snapshot.rs
- agent.rs
- subagent.rs
- AgentMode
- provider.rs
- rate_limit.rs
- hover_docs.rs
- redraw_stock_dock_screen_with_overlay
- shell_detect.rs
- evals.rs
- Config
- AgentEvent
- save_config
- pathbuf
- super
- path
- now_unix_secs
- monitor_live_split_until
- EscapeAction
- ChatRole
- ThemeSurface

## God Nodes (most connected - your core abstractions)
1. `Palette` - 104 edges
2. `Config` - 96 edges
3. `MemoryStore` - 84 edges
4. `run_interactive()` - 60 edges
5. `read_prompt_tty_docked()` - 41 edges
6. `main()` - 35 edges
7. `read_prompt_tty()` - 35 edges
8. `run_harness_agent()` - 31 edges
9. `run_agent_prompt_with_limits()` - 27 edges
10. `Scrollback` - 26 edges

## Surprising Connections (you probably didn't know these)
- `run_harness_agent()` --calls--> `run_agent_prompt()`  [INFERRED]
  src/commands.rs → src/agent.rs
- `run_agent_prompt_with_limits()` --calls--> `load_provider_api_key()`  [INFERRED]
  src/agent.rs → src/config.rs
- `run_agent_prompt_with_limits()` --calls--> `build_system_snapshot()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt_with_limits()` --calls--> `redact_secrets()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt_with_limits()` --calls--> `request_agent_turn()`  [INFERRED]
  src/agent.rs → src/provider.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (62 total, 10 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.10
Nodes (26): clear_suggestions_and_draw_plain(), compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), decode_leader_key(), decode_special_escape(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+18 more)

### Community 1 - "main.rs"
Cohesion: 0.12
Nodes (25): alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), apply_access_selection(), confirm_if_high_risk(), execute_task() (+17 more)

### Community 2 - "commands.rs"
Cohesion: 0.15
Nodes (32): base64_encode(), build_footer_status(), handle_a11y_audit_cmd(), handle_btw_cmd(), handle_copy_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_editor_cmd() (+24 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.07
Nodes (36): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+28 more)

### Community 5 - "execute_builtin_tool"
Cohesion: 0.16
Nodes (33): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+25 more)

### Community 6 - "gemini.rs"
Cohesion: 0.18
Nodes (17): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+9 more)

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
Cohesion: 0.18
Nodes (17): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+9 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.18
Nodes (14): contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan() (+6 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.05
Nodes (41): UiMode, Custom, Minimal, OpenCode, Split, Terminos, apply_theme_preset(), BoxGlyphs (+33 more)

### Community 14 - "config.rs"
Cohesion: 0.13
Nodes (28): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_path() (+20 more)

### Community 15 - "provider.rs"
Cohesion: 0.14
Nodes (16): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+8 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - ".is_empty"
Cohesion: 0.16
Nodes (15): HistoryEntry, cap_ghost_suffix(), ComposerLayout, compute_composer_lines(), ghost_suffix_is_capped_to_20_chars_and_bang_history_parses(), history_autosuggestion_picks_most_recent_match(), is_subsequence(), lookup_bang_history() (+7 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "memory.rs"
Cohesion: 0.11
Nodes (12): chunking_keeps_each_chunk_small_and_bounded(), compact_line(), EccPluginRow, EvalRunRow, insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND, MAX_MEMORY_CONTEXT_CHARS (+4 more)

### Community 21 - "ecc.rs"
Cohesion: 0.10
Nodes (35): config_dir(), add_plugin_from_source(), build_progressive_ecc_context(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir(), index_plugins_dir() (+27 more)

### Community 22 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (21): replace_token_in_buf(), char_to_byte_idx(), consume_x10_mouse_tail(), decode_utf8_char(), decode_wheel_direction(), prompt_stock_inline_input(), PromptOutcome, CycleRecentModel (+13 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.26
Nodes (12): data_dir(), home_dir(), active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix() (+4 more)

### Community 25 - "session.rs"
Cohesion: 0.22
Nodes (20): delete_session(), export_session_json(), ExportedSession, find_session(), fork_session(), import_session_json(), latest_session_for_cwd(), list_sessions() (+12 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "Palette"
Cohesion: 0.25
Nodes (5): TuiAgentObserver, current_logo_lines(), handle_clear_screen_cmd(), logo_lines(), Palette

### Community 36 - "SubagentHub"
Cohesion: 0.10
Nodes (14): hub_tracks_tabs_resizing_and_mouse_drag(), HubSubagentObserver, MouseSplitAction, None, Redraw, ScrollLeftDown, ScrollLeftUp, SubagentHub (+6 more)

### Community 37 - "now_unix_secs"
Cohesion: 0.19
Nodes (7): build_fts_query(), compact_cwd(), format_relative_age(), fts_query_sanitizes_special_characters(), MemoryChunk, recalls_week_old_episode_and_caps_total_context(), strip_ansi()

### Community 38 - "poll_raw_byte_timeout"
Cohesion: 0.33
Nodes (7): GetNumberOfConsoleInputEvents(), poll_raw_byte_timeout(), PollByte, Byte, Eof, Timeout, Sleep()

### Community 39 - "decode_wheel_direction"
Cohesion: 0.67
Nodes (3): WheelDirection, Down, Up

### Community 40 - "snapshot.rs"
Cohesion: 0.35
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 41 - "agent.rs"
Cohesion: 0.18
Nodes (12): Todos, AgentObserver, AgentSession, build_agent_system_prompt(), compaction_bounds_long_conversation_history(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, run_agent_prompt() (+4 more)

### Community 42 - "subagent.rs"
Cohesion: 0.20
Nodes (21): handle_subagent_cmd(), run_harness_agent(), memory_db_path(), load_ecc_item_body(), format_batch_reports(), GLOBAL_HUB, hub(), is_split_open() (+13 more)

### Community 44 - "AgentMode"
Cohesion: 0.25
Nodes (4): AgentMode, Build, Plan, SystemDesign

### Community 45 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 46 - "rate_limit.rs"
Cohesion: 0.11
Nodes (13): RateLimitConfig, effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RATE_TX_LOCK, RateLimitError, RateSlotStatus, Cleared (+5 more)

### Community 47 - "hover_docs.rs"
Cohesion: 0.22
Nodes (16): load_api_key(), ActiveTooltip, CommandDoc, compute_tooltip_rect(), extract_token_at_col(), extracts_command_token_under_cursor(), fallback_system_doc(), highlight_vscode_command() (+8 more)

### Community 48 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.14
Nodes (19): TuiAgentObserver<'a>, current_split_layout(), SplitPaneLayout, compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq() (+11 more)

### Community 49 - "shell_detect.rs"
Cohesion: 0.27
Nodes (12): extra_user_bin_dirs(), BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file() (+4 more)

### Community 50 - "evals.rs"
Cohesion: 0.18
Nodes (10): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+2 more)

### Community 51 - "Config"
Cohesion: 0.38
Nodes (13): Config, build_stock_dock_context(), connect_in_stock_ui(), current_usage_and_counts(), pick_access_in_stock_ui(), pick_model_in_stock_ui(), pick_settings_in_stock_ui(), pick_themes_in_stock_ui() (+5 more)

### Community 52 - "AgentEvent"
Cohesion: 0.14
Nodes (13): AgentEvent, AssistantReply, Phase, RateLimitCleared, RateLimitWait, ToolEnd, ToolStart, Warning (+5 more)

### Community 53 - "save_config"
Cohesion: 0.24
Nodes (13): apply_multi_model_selection(), cycle_recent_model(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_settings_cmd(), handle_ui_cmd(), ensure_private_dir(), save_config() (+5 more)

### Community 54 - "pathbuf"
Cohesion: 0.23
Nodes (10): build_system_snapshot(), detect_available_tools(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), read_terminal_session_context() (+2 more)

### Community 55 - "super"
Cohesion: 0.22
Nodes (7): centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_user_message_right(), render_centered_hero(), TERMINOS_ART, TERMINOS_GRADIENT, user_message_right_aligns_bubble_inside_terminal_width()

### Community 56 - "path"
Cohesion: 0.36
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

### Community 57 - "now_unix_secs"
Cohesion: 0.29
Nodes (5): now_unix_secs(), numbered_prompt_history_tracks_code_vs_gemini_and_recalls_by_id(), append_message(), derive_title(), ensure_session_exists()

### Community 58 - "monitor_live_split_until"
Cohesion: 0.25
Nodes (3): hub_version(), monitor_live_split_until(), scrollback_scrolls_up_and_down_cleanly()

### Community 59 - "EscapeAction"
Cohesion: 0.40
Nodes (5): EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab

### Community 60 - "ChatRole"
Cohesion: 0.50
Nodes (4): ChatRole, Assistant, Tool, User

### Community 61 - "ThemeSurface"
Cohesion: 0.67
Nodes (3): ThemeSurface, SlatePill, TransparentBorderless

## Knowledge Gaps
- **65 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+60 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 263 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `Config` to `tui.rs`, `main.rs`, `commands.rs`, `execute_builtin_tool`, `theme.rs`, `config.rs`, `provider.rs`, `ecc.rs`, `read_prompt_tty_docked`, `session.rs`, `Palette`, `agent.rs`, `subagent.rs`, `AgentMode`, `rate_limit.rs`, `hover_docs.rs`, `redraw_stock_dock_screen_with_overlay`, `save_config`, `now_unix_secs`, `monitor_live_split_until`, `ThemeSurface`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _65 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10317460317460317 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `commands.rs` to `main.rs`, `Palette`, `ecc_items_and_eval_runs_persist_cleanly`, `now_unix_secs`, `snapshot.rs`, `agent.rs`, `subagent.rs`, `Connection`, `config.rs`, `rate_limit.rs`, `evals.rs`, `Config`, `memory.rs`, `ecc.rs`, `now_unix_secs`, `session.rs`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11612903225806452 - nodes in this community are weakly interconnected._