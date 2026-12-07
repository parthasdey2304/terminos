# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~76,727 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1075 nodes · 2910 edges · 53 communities (44 shown, 9 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d7fed334`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- main.rs
- run_interactive
- shell_detect.rs
- ecc.rs
- execute_builtin_tool
- ResolvedModel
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
- decode_utf8_char
- save_config
- MemoryStore
- uninstall.sh
- super
- memory.rs
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- AgentMode
- hover_docs.rs
- redraw_stock_dock_screen_with_overlay
- AccessMode
- read_prompt_tty
- agent.rs
- gemini.rs
- tools.rs
- provider.rs
- Palette
- rate_limit.rs
- snapshot.rs
- TodoStatus
- path
- ProviderKind
- poll_raw_byte_timeout
- ChatRole

## God Nodes (most connected - your core abstractions)
1. `Palette` - 98 edges
2. `Config` - 86 edges
3. `MemoryStore` - 79 edges
4. `read_prompt_tty_docked()` - 37 edges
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

## Communities (53 total, 9 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (33): cap_ghost_suffix(), ComposerLayout, compute_dock_geometry(), compute_upward_overlay_rows(), decode_leader_key(), decode_special_escape(), decode_wheel_direction(), ENABLE_ECHO_INPUT (+25 more)

### Community 1 - "main.rs"
Cohesion: 0.13
Nodes (23): memory_db_path(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), confirm_if_high_risk(), execute_task() (+15 more)

### Community 2 - "run_interactive"
Cohesion: 0.35
Nodes (14): Config, apply_access_selection(), build_stock_dock_context(), connect_in_stock_ui(), current_logo_lines(), current_usage_and_counts(), handle_access_cmd(), handle_clear_screen_cmd() (+6 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "ecc.rs"
Cohesion: 0.15
Nodes (23): handle_ecc_item_cmd(), handle_plugin_cmd(), ensure_private_dir(), add_custom_item(), add_plugin_from_source(), build_progressive_ecc_context(), copy_dir_recursive(), file_mtime_secs() (+15 more)

### Community 5 - "execute_builtin_tool"
Cohesion: 0.33
Nodes (17): redact_secrets(), AgentProgress, compact_diff_lines(), exec_edit_file(), exec_glob(), exec_grep(), exec_read_file(), exec_run_command() (+9 more)

### Community 6 - "ResolvedModel"
Cohesion: 0.19
Nodes (11): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, resolve_model_choice() (+3 more)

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
Cohesion: 0.10
Nodes (31): handle_a11y_audit_cmd(), contains_real_secret_literal(), describe_hooks(), HookCommandEntry, HookDecision, Allow, Deny, Note (+23 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.05
Nodes (57): base64_encode(), build_footer_status(), handle_btw_cmd(), handle_copy_cmd(), handle_editor_cmd(), handle_init_cmd(), print_help_multi(), run_build_fix_quick() (+49 more)

### Community 14 - "config.rs"
Cohesion: 0.15
Nodes (26): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), config_path(), configured_provider_keys(), credentials_path() (+18 more)

### Community 15 - "session.rs"
Cohesion: 0.20
Nodes (24): now_unix_secs(), append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session() (+16 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (12): char_to_byte_idx(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd, Line, OpenEditor, StashToggle (+4 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "decode_utf8_char"
Cohesion: 0.38
Nodes (5): consume_x10_mouse_tail(), decode_utf8_char(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), utf8_width()

### Community 21 - "save_config"
Cohesion: 0.29
Nodes (11): apply_multi_model_selection(), cycle_recent_model(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_security_scan_cmd(), handle_settings_cmd(), handle_themes_cmd(), handle_ui_cmd() (+3 more)

### Community 22 - "MemoryStore"
Cohesion: 0.13
Nodes (7): handle_diff_cmd(), handle_timeline_cmd(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, fts_query_sanitizes_special_characters(), MemoryStore, numbered_prompt_history_tracks_code_vs_gemini_and_recalls_by_id()

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.23
Nodes (13): data_dir(), home_dir(), active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix() (+5 more)

### Community 25 - "memory.rs"
Cohesion: 0.09
Nodes (17): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), EccPluginRow, EvalRunRow, insert_chunks_for_kind(), MAX_CHUNK_CHARS (+9 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 37 - "hover_docs.rs"
Cohesion: 0.22
Nodes (16): fetch_command_hover_doc(), ActiveTooltip, CommandDoc, compute_tooltip_rect(), extract_token_at_col(), extracts_command_token_under_cursor(), fallback_system_doc(), highlight_vscode_command() (+8 more)

### Community 38 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.21
Nodes (16): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), compute_composer_lines(), matching_palette_commands(), OverlaySpec (+8 more)

### Community 39 - "AccessMode"
Cohesion: 0.50
Nodes (3): AccessMode, Ask, AutoPilot

### Community 40 - "read_prompt_tty"
Cohesion: 0.17
Nodes (18): HistoryEntry, clear_suggestions_and_draw_plain(), compute_prompt_layout(), history_autosuggestion_picks_most_recent_match(), lookup_bang_history(), matching_history_suggestion(), matching_slash_commands(), prompt_layout_positions_cursor_across_wrapped_lines() (+10 more)

### Community 41 - "agent.rs"
Cohesion: 0.10
Nodes (20): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+12 more)

### Community 42 - "gemini.rs"
Cohesion: 0.20
Nodes (16): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan, HoverDocPayload (+8 more)

### Community 43 - "tools.rs"
Cohesion: 0.15
Nodes (16): check_write_safety(), clean_path(), confirm_action(), glob_match_bytes(), glob_matcher_handles_recursive_and_single_wildcards(), glob_matches(), is_mutating_tool(), is_within_cwd() (+8 more)

### Community 44 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 45 - "Palette"
Cohesion: 0.15
Nodes (12): handle_eval_cmd(), handle_session_cmd(), centered_hero_centers_terminos_without_black_background(), colors_enabled(), format_reply_blue(), logo_lines(), LogoInfo, Palette (+4 more)

### Community 46 - "rate_limit.rs"
Cohesion: 0.17
Nodes (13): handle_stats_cmd(), RateLimitConfig, current_usage(), effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RateLimitError (+5 more)

### Community 47 - "snapshot.rs"
Cohesion: 0.31
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 48 - "TodoStatus"
Cohesion: 0.18
Nodes (9): TodoStatus, CommitToGithub, Done, Failed, GettingInfo, Listed, SecurityCheck, Skipped (+1 more)

### Community 49 - "path"
Cohesion: 0.05
Nodes (53): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+45 more)

### Community 50 - "ProviderKind"
Cohesion: 0.25
Nodes (5): ProviderKind, Anthropic, Gemini, OpenAi, OpenAiCompatible

### Community 51 - "poll_raw_byte_timeout"
Cohesion: 0.33
Nodes (7): GetNumberOfConsoleInputEvents(), poll_raw_byte_timeout(), PollByte, Byte, Eof, Timeout, Sleep()

### Community 52 - "ChatRole"
Cohesion: 0.50
Nodes (4): ChatRole, Assistant, Tool, User

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `ToggleMode`, `CycleRecentModel`, `Exit`, `F2` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 245 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `Palette` to `tui.rs`, `main.rs`, `run_interactive`, `markdown.rs`, `ecc.rs`, `hover_docs.rs`, `redraw_stock_dock_screen_with_overlay`, `read_prompt_tty`, `install.sh`, `security_audit.rs`, `theme.rs`, `config.rs`, `rate_limit.rs`, `read_prompt_tty_docked`, `save_config`, `MemoryStore`, `super`?**
  _High betweenness centrality (0.099) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `ToggleMode`, `CycleRecentModel` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0773109243697479 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `run_interactive` to `tui.rs`, `main.rs`, `execute_builtin_tool`, `ResolvedModel`, `security_audit.rs`, `theme.rs`, `config.rs`, `session.rs`, `read_prompt_tty_docked`, `save_config`, `AgentMode`, `hover_docs.rs`, `redraw_stock_dock_screen_with_overlay`, `AccessMode`, `read_prompt_tty`, `agent.rs`, `tools.rs`, `Palette`, `rate_limit.rs`?**
  _High betweenness centrality (0.069) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12698412698412698 - nodes in this community are weakly interconnected._