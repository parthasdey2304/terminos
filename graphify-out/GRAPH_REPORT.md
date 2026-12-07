# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~89,664 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1162 nodes · 3276 edges · 49 communities (41 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 234 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `51422eca`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- Config
- Palette
- shell_detect.rs
- provider.rs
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
- pick_stock_overlay
- apt/add-repo.sh
- AgentEvent
- pacman/add-repo.sh
- install.ps1
- ui.rs
- evals.rs
- read_prompt_tty_docked
- uninstall.sh
- agent.rs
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
- rate_limit.rs
- run_agent_prompt_with_limits
- UiMode
- AgentMode
- monitor_live_split_until
- executor.rs
- commands.rs
- Scrollback

## God Nodes (most connected - your core abstractions)
1. `Palette` - 107 edges
2. `Config` - 100 edges
3. `MemoryStore` - 86 edges
4. `run_interactive()` - 57 edges
5. `read_prompt_tty_docked()` - 42 edges
6. `read_prompt_tty()` - 36 edges
7. `main()` - 35 edges
8. `run_agent_prompt_with_limits()` - 29 edges
9. `run_harness_agent()` - 27 edges
10. `Scrollback` - 26 edges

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

## Communities (49 total, 8 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (42): HistoryEntry, cap_ghost_suffix(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), decode_leader_key(), decode_special_escape(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+34 more)

### Community 1 - "Config"
Cohesion: 0.18
Nodes (18): AccessMode, Ask, AutoPilot, Config, resolve_access_choice(), ThemeSurface, SlatePill, TransparentBorderless (+10 more)

### Community 2 - "Palette"
Cohesion: 0.10
Nodes (27): load_config(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), confirm_if_high_risk(), current_logo_lines() (+19 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 5 - "execute_builtin_tool"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "gemini.rs"
Cohesion: 0.07
Nodes (39): load_api_key(), build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+31 more)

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

### Community 11 - "hooks.rs"
Cohesion: 0.18
Nodes (14): contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan() (+6 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.08
Nodes (38): handle_ui_cmd(), TuiAgentObserver, apply_theme_preset(), BoxGlyphs, BUILTIN_THEME_PRESETS, current_rss_kb(), custom_ui_builder_guide(), def_accent() (+30 more)

### Community 14 - "config.rs"
Cohesion: 0.07
Nodes (51): access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), configured_provider_keys(), credentials_path(), data_dir(), DEFAULT_API_BASE_URL, default_config_includes_all_curated_models_and_stock_terminos_ui() (+43 more)

### Community 15 - "pick_stock_overlay"
Cohesion: 0.16
Nodes (18): consume_x10_mouse_tail(), decode_utf8_char(), GetNumberOfConsoleInputEvents(), pick_stock_overlay(), poll_raw_byte_timeout(), PollByte, Byte, Eof (+10 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "AgentEvent"
Cohesion: 0.18
Nodes (10): AgentEvent, AssistantReply, Phase, RateLimitCleared, RateLimitWait, Todos, ToolEnd, ToolStart (+2 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "ui.rs"
Cohesion: 0.21
Nodes (8): centered_hero_centers_terminos_without_black_background(), colors_enabled(), expand_scrollback_line(), format_user_message_right(), TERMINOS_ART, TERMINOS_GRADIENT, USER_BUBBLE_MARKER, user_message_right_aligns_bubble_inside_terminal_width()

### Community 21 - "evals.rs"
Cohesion: 0.18
Nodes (10): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+2 more)

### Community 22 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (16): replace_token_in_buf(), char_to_byte_idx(), edit_text_buffer(), PromptOutcome, CycleRecentModel, Exit, LeaderCmd, Line (+8 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "agent.rs"
Cohesion: 0.15
Nodes (12): build_agent_system_prompt(), DEFAULT_MAX_HISTORY_CHARS, DEFAULT_MAX_TURNS, summarize_tool_args(), system_prompt_distinguishes_plan_and_build_modes(), ChatRole, Assistant, Tool (+4 more)

### Community 25 - "session.rs"
Cohesion: 0.05
Nodes (45): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+37 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "context.rs"
Cohesion: 0.22
Nodes (11): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+3 more)

### Community 36 - "subagent.rs"
Cohesion: 0.06
Nodes (48): handle_subagent_cmd(), memory_db_path(), load_ecc_item_body(), CustomModelEntry, find_resolved_model(), list_all_models(), ProviderKind, Anthropic (+40 more)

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

### Community 41 - "rate_limit.rs"
Cohesion: 0.15
Nodes (13): RateLimitConfig, effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RATE_TX_LOCK, RateLimitError, Reservation (+5 more)

### Community 42 - "run_agent_prompt_with_limits"
Cohesion: 0.27
Nodes (5): AgentObserver, AgentSession, compaction_bounds_long_conversation_history(), run_agent_prompt(), run_agent_prompt_with_limits()

### Community 43 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 44 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 48 - "monitor_live_split_until"
Cohesion: 0.29
Nodes (5): hub_version(), monitor_live_split_until(), parse_sgr_mouse_fields(), scrollback_scrolls_up_and_down_cleanly(), split_pane_renders_tabs_and_parses_mouse_drag()

### Community 49 - "executor.rs"
Cohesion: 0.12
Nodes (28): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+20 more)

### Community 51 - "commands.rs"
Cohesion: 0.11
Nodes (42): apply_multi_model_selection(), base64_encode(), build_footer_status(), cycle_recent_model(), handle_a11y_audit_cmd(), handle_btw_cmd(), handle_connect_cmd(), handle_copy_cmd() (+34 more)

### Community 58 - "Scrollback"
Cohesion: 0.16
Nodes (21): compute_stock_box_geometry(), render_stock_composer_meta_row(), render_stock_footer_line(), stock_composer_and_footer_avoid_black_canvas_fill(), stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry() (+13 more)

## Knowledge Gaps
- **66 isolated node(s):** `terminos`, `SubagentFollowup`, `ToggleMode`, `CycleRecentModel`, `Exit` (+61 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 266 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `Config` to `tui.rs`, `Palette`, `execute_builtin_tool`, `gemini.rs`, `theme.rs`, `config.rs`, `pick_stock_overlay`, `read_prompt_tty_docked`, `agent.rs`, `session.rs`, `subagent.rs`, `rate_limit.rs`, `run_agent_prompt_with_limits`, `UiMode`, `AgentMode`, `monitor_live_split_until`, `executor.rs`, `commands.rs`, `Scrollback`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `SubagentFollowup`, `ToggleMode` to the rest of the system?**
  _66 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07505285412262157 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `Palette` to `tui.rs`, `Config`, `markdown.rs`, `subagent.rs`, `gemini.rs`, `install.sh`, `theme.rs`, `config.rs`, `pick_stock_overlay`, `monitor_live_split_until`, `commands.rs`, `ui.rs`, `read_prompt_tty_docked`, `Scrollback`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `Palette` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._