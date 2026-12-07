# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~77,246 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1079 nodes · 2920 edges · 50 communities (38 shown, 12 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a23b3c72`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- Config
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
- read_prompt_tty_docked
- pacman/add-repo.sh
- install.ps1
- memory.rs
- tools.rs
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
- now_unix_secs
- pick_stock_overlay
- decode_wheel_direction
- snapshot.rs
- agent.rs
- TodoStatus
- .open_in_memory
- AgentMode
- UiMode
- rate_limit.rs
- alt_screen_enter_seq
- .on_event
- super

## God Nodes (most connected - your core abstractions)
1. `Palette` - 99 edges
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

## Communities (50 total, 12 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.09
Nodes (35): stock_composer_bg_seq(), ComposerLayout, compute_composer_lines(), compute_dock_geometry(), compute_upward_overlay_rows(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT (+27 more)

### Community 1 - "Config"
Cohesion: 0.12
Nodes (41): handle_diff_cmd(), handle_plugin_cmd(), handle_session_cmd(), handle_timeline_cmd(), Config, load_api_key(), save_api_key(), ALT_SCREEN_EXIT_SEQ (+33 more)

### Community 2 - "commands.rs"
Cohesion: 0.11
Nodes (38): apply_multi_model_selection(), base64_encode(), cycle_recent_model(), handle_btw_cmd(), handle_copy_cmd(), handle_ecc_item_cmd(), handle_eval_cmd(), handle_hooks_cmd() (+30 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 5 - "execute_builtin_tool"
Cohesion: 0.35
Nodes (16): AgentProgress, compact_diff_lines(), exec_edit_file(), exec_glob(), exec_grep(), exec_read_file(), exec_run_command(), exec_save_system_design() (+8 more)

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
Cohesion: 0.14
Nodes (26): exec_mcp_tool(), handle_mcp_cmd(), add_mcp_server(), call_http_mcp_tool(), call_mcp_tool(), call_stdio_mcp_tool(), DiscoveredMcpServer, extract_mcp_call_text() (+18 more)

### Community 10 - "enter_raw_mode"
Cohesion: 0.19
Nodes (16): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_raw_byte() (+8 more)

### Community 11 - "security_audit.rs"
Cohesion: 0.07
Nodes (37): eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport, EvalSuite, evaluate_judge() (+29 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.07
Nodes (41): build_footer_status(), TuiAgentObserver, ThemeSurface, SlatePill, TransparentBorderless, apply_theme_preset(), BoxGlyphs, BUILTIN_THEME_PRESETS (+33 more)

### Community 14 - "config.rs"
Cohesion: 0.08
Nodes (43): handle_connect_cmd(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_dir(), configured_provider_keys() (+35 more)

### Community 15 - "provider.rs"
Cohesion: 0.09
Nodes (34): ALLOWED_MODELS, CustomModelEntry, find_model_by_id(), find_resolved_model(), list_all_models(), ModelSpec, ProviderKind, Anthropic (+26 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty_docked"
Cohesion: 0.15
Nodes (16): HistoryEntry, cap_ghost_suffix(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), ghost_suffix_is_capped_to_20_chars_and_bang_history_parses(), lookup_bang_history(), matching_history_suggestion(), parse_bang_history_num() (+8 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "memory.rs"
Cohesion: 0.11
Nodes (12): chunking_keeps_each_chunk_small_and_bounded(), compact_line(), EccPluginRow, EvalRunRow, insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND, MAX_MEMORY_CONTEXT_CHARS (+4 more)

### Community 21 - "tools.rs"
Cohesion: 0.15
Nodes (16): check_write_safety(), clean_path(), confirm_action(), glob_match_bytes(), glob_matcher_handles_recursive_and_single_wildcards(), glob_matches(), is_mutating_tool(), is_within_cwd() (+8 more)

### Community 22 - "read_prompt_tty_docked"
Cohesion: 0.14
Nodes (18): char_to_byte_idx(), decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab (+10 more)

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.27
Nodes (11): active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES, MAX_GRID_ROWS (+3 more)

### Community 25 - "session.rs"
Cohesion: 0.20
Nodes (23): append_message(), delete_session(), derive_title(), ensure_session_exists(), export_session_json(), ExportedSession, find_session(), fork_session() (+15 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 35 - "Palette"
Cohesion: 0.18
Nodes (9): handle_a11y_audit_cmd(), handle_editor_cmd(), handle_init_cmd(), print_help_multi(), run_build_fix_quick(), format_reply_blue(), logo_lines(), Palette (+1 more)

### Community 37 - "now_unix_secs"
Cohesion: 0.23
Nodes (7): build_fts_query(), compact_cwd(), fts_query_sanitizes_special_characters(), MemoryChunk, now_unix_secs(), recalls_week_old_episode_and_caps_total_context(), strip_ansi()

### Community 38 - "pick_stock_overlay"
Cohesion: 0.16
Nodes (17): consume_x10_mouse_tail(), decode_utf8_char(), GetNumberOfConsoleInputEvents(), pick_stock_overlay(), poll_raw_byte_timeout(), PollByte, Byte, Eof (+9 more)

### Community 39 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 40 - "snapshot.rs"
Cohesion: 0.35
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 41 - "agent.rs"
Cohesion: 0.11
Nodes (19): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+11 more)

### Community 42 - "TodoStatus"
Cohesion: 0.18
Nodes (9): TodoStatus, CommitToGithub, Done, Failed, GettingInfo, Listed, SecurityCheck, Skipped (+1 more)

### Community 44 - "AgentMode"
Cohesion: 0.22
Nodes (5): AgentMode, Build, Plan, SystemDesign, builtin_tool_specs()

### Community 45 - "UiMode"
Cohesion: 0.22
Nodes (6): UiMode, Custom, Minimal, OpenCode, Split, Terminos

### Community 46 - "rate_limit.rs"
Cohesion: 0.17
Nodes (11): RateLimitConfig, effective_rpm_cap(), enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation, reserve_slot() (+3 more)

### Community 47 - "alt_screen_enter_seq"
Cohesion: 0.40
Nodes (3): alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), AltScreenGuard

### Community 49 - "super"
Cohesion: 0.06
Nodes (48): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+40 more)

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `ToggleMode`, `CycleRecentModel`, `Exit`, `F2` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 245 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `Config` to `tui.rs`, `commands.rs`, `execute_builtin_tool`, `gemini.rs`, `pick_stock_overlay`, `agent.rs`, `security_audit.rs`, `AgentMode`, `theme.rs`, `config.rs`, `provider.rs`, `rate_limit.rs`, `UiMode`, `read_prompt_tty_docked`, `tools.rs`, `read_prompt_tty_docked`, `session.rs`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `ToggleMode`, `CycleRecentModel` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08858858858858859 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `Config` to `commands.rs`, `ecc_items_and_eval_runs_persist_cleanly`, `now_unix_secs`, `snapshot.rs`, `agent.rs`, `security_audit.rs`, `.open_in_memory`, `theme.rs`, `config.rs`, `rate_limit.rs`, `memory.rs`, `session.rs`?**
  _High betweenness centrality (0.067) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `Config` be split into smaller, more focused modules?**
  _Cohesion score 0.12408163265306123 - nodes in this community are weakly interconnected._