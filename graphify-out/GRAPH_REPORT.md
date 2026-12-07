# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~85,904 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1163 nodes · 3316 edges · 48 communities (38 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 234 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6572dda3`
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
- hooks.rs
- Parthasdey.Terminos.locale.en-US.yaml
- theme.rs
- config.rs
- provider.rs
- apt/add-repo.sh
- pacman/add-repo.sh
- install.ps1
- memory.rs
- ecc.rs
- pick_stock_overlay
- uninstall.sh
- super
- session.rs
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- SubagentHub
- now_unix_secs
- decode_wheel_direction
- agent.rs
- .open_in_memory
- AgentMode
- provider.rs
- rate_limit.rs
- redraw_stock_dock_screen_with_overlay
- executor.rs
- Config
- read_prompt_tty
- read_prompt_tty_docked
- commands.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 107 edges
2. `Config` - 100 edges
3. `MemoryStore` - 86 edges
4. `run_interactive()` - 61 edges
5. `read_prompt_tty_docked()` - 44 edges
6. `read_prompt_tty()` - 37 edges
7. `main()` - 36 edges
8. `run_harness_agent()` - 30 edges
9. `run_agent_prompt_with_limits()` - 29 edges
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

## Communities (48 total, 10 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (37): HistoryEntry, cap_ghost_suffix(), clear_suggestions_and_draw_plain(), ComposerLayout, compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), ENABLE_ECHO_INPUT (+29 more)

### Community 1 - "main.rs"
Cohesion: 0.17
Nodes (17): alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), confirm_if_high_risk(), execute_task(), execute_task_capture() (+9 more)

### Community 2 - "commands.rs"
Cohesion: 0.11
Nodes (26): handle_a11y_audit_cmd(), handle_diff_cmd(), handle_ecc_item_cmd(), handle_eval_cmd(), handle_init_cmd(), handle_plugin_cmd(), handle_security_scan_cmd(), handle_session_cmd() (+18 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 5 - "execute_builtin_tool"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "gemini.rs"
Cohesion: 0.11
Nodes (32): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+24 more)

### Community 7 - "gemini.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 8 - "safety.rs"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 9 - "install.sh"
Cohesion: 0.14
Nodes (24): exec_mcp_tool(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text(), list_http_mcp_tools() (+16 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.17
Nodes (18): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetNumberOfConsoleInputEvents(), GetStdHandle(), RawGuard, read() (+10 more)

### Community 11 - "hooks.rs"
Cohesion: 0.07
Nodes (39): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+31 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.10
Nodes (30): ensure_private_dir(), apply_theme_preset(), BoxGlyphs, def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err() (+22 more)

### Community 14 - "config.rs"
Cohesion: 0.13
Nodes (30): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir() (+22 more)

### Community 15 - "provider.rs"
Cohesion: 0.15
Nodes (16): ALLOWED_MODELS, CustomModelEntry, DEFAULT_MODEL_ID, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind (+8 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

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
Cohesion: 0.20
Nodes (17): add_plugin_from_source(), build_progressive_ecc_context(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir(), index_plugins_dir(), index_root_dir() (+9 more)

### Community 22 - "pick_stock_overlay"
Cohesion: 0.17
Nodes (16): char_to_byte_idx(), consume_x10_mouse_tail(), decode_utf8_char(), pick_stock_overlay(), poll_raw_byte_timeout(), PollByte, Byte, Eof (+8 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.23
Nodes (13): data_dir(), home_dir(), active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix() (+5 more)

### Community 25 - "session.rs"
Cohesion: 0.20
Nodes (23): append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session(), fork_session() (+15 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 36 - "SubagentHub"
Cohesion: 0.07
Nodes (33): memory_db_path(), load_ecc_item_body(), continue_subagent_tab(), execute_subagent_tool(), format_batch_reports(), GLOBAL_HUB, hub_tracks_tabs_resizing_and_mouse_drag(), HubSubagentObserver (+25 more)

### Community 37 - "now_unix_secs"
Cohesion: 0.23
Nodes (7): build_fts_query(), compact_cwd(), fts_query_sanitizes_special_characters(), MemoryChunk, now_unix_secs(), recalls_week_old_episode_and_caps_total_context(), strip_ansi()

### Community 39 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 41 - "agent.rs"
Cohesion: 0.08
Nodes (27): AgentEvent, AssistantReply, Phase, RateLimitCleared, RateLimitWait, Todos, ToolEnd, ToolStart (+19 more)

### Community 44 - "AgentMode"
Cohesion: 0.25
Nodes (4): AgentMode, Build, Plan, SystemDesign

### Community 45 - "provider.rs"
Cohesion: 0.26
Nodes (15): build_anthropic_body(), build_gemini_body(), build_openai_body(), ChatMessage, parse_anthropic_response(), parse_gemini_response(), parse_openai_response(), parses_anthropic_tool_use_and_usage() (+7 more)

### Community 46 - "rate_limit.rs"
Cohesion: 0.12
Nodes (14): RateLimitConfig, effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), estimate_tokens(), finalize_tokens(), now_unix_ms(), RATE_TX_LOCK, RateLimitError (+6 more)

### Community 48 - "redraw_stock_dock_screen_with_overlay"
Cohesion: 0.16
Nodes (20): TuiAgentObserver<'a>, current_split_layout(), hub(), hub_version(), is_split_open(), SplitPaneLayout, compute_stock_box_geometry(), render_stock_composer_meta_row() (+12 more)

### Community 49 - "executor.rs"
Cohesion: 0.05
Nodes (59): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+51 more)

### Community 51 - "Config"
Cohesion: 0.21
Nodes (27): apply_multi_model_selection(), cycle_recent_model(), handle_btw_cmd(), handle_hooks_cmd(), handle_model_cmd_multi(), handle_rate_limit_cmd(), handle_settings_cmd(), handle_subagent_cmd() (+19 more)

### Community 58 - "read_prompt_tty"
Cohesion: 0.14
Nodes (15): matching_palette_commands(), OverlaySpec, read_prompt_tty(), redraw_stock_dock_screen(), redraw_stock_dock_screen_with_overlay(), Scrollback, scrollback_scrolls_up_and_down_cleanly(), StockDockContext (+7 more)

### Community 59 - "read_prompt_tty_docked"
Cohesion: 0.14
Nodes (18): decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab, leader_and_special_escape_decoders_handle_opencode_keybinds() (+10 more)

### Community 61 - "commands.rs"
Cohesion: 0.09
Nodes (26): base64_encode(), build_footer_status(), handle_copy_cmd(), handle_editor_cmd(), handle_mcp_cmd(), handle_stats_cmd(), try_pipe_clipboard(), TuiAgentObserver (+18 more)

## Knowledge Gaps
- **66 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+61 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 266 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `Config` to `tui.rs`, `main.rs`, `commands.rs`, `execute_builtin_tool`, `gemini.rs`, `hooks.rs`, `theme.rs`, `config.rs`, `provider.rs`, `pick_stock_overlay`, `session.rs`, `SubagentHub`, `agent.rs`, `AgentMode`, `rate_limit.rs`, `redraw_stock_dock_screen_with_overlay`, `read_prompt_tty`, `read_prompt_tty_docked`, `commands.rs`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _66 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08333333333333333 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `commands.rs` to `tui.rs`, `main.rs`, `markdown.rs`, `gemini.rs`, `enter_raw_mode`, `theme.rs`, `config.rs`, `redraw_stock_dock_screen_with_overlay`, `executor.rs`, `Config`, `pick_stock_overlay`, `super`, `read_prompt_tty`, `read_prompt_tty_docked`, `commands.rs`?**
  _High betweenness centrality (0.068) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Should `commands.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1066066066066066 - nodes in this community are weakly interconnected._