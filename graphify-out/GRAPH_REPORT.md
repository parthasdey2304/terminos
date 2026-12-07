# Graph Report - terminos  (2026-12-07)

## Corpus Check
- 47 files · ~76,210 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 1074 nodes · 2919 edges · 42 communities (32 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 199 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5ccd229d`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- snapshot.rs
- super
- shell_detect.rs
- executor.rs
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
- read_prompt_tty
- pacman/add-repo.sh
- install.ps1
- poll_raw_byte_timeout
- decode_wheel_direction
- uninstall.sh
- super
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- markdown.rs
- read_prompt_tty_docked
- agent.rs
- commands.rs
- rate_limit.rs
- context.rs
- shell_detect.rs
- pathbuf

## God Nodes (most connected - your core abstractions)
1. `Palette` - 98 edges
2. `Config` - 86 edges
3. `MemoryStore` - 79 edges
4. `read_prompt_tty_docked()` - 37 edges
5. `read_prompt_tty()` - 35 edges
6. `run_interactive()` - 31 edges
7. `run_agent_prompt()` - 31 edges
8. `Scrollback` - 25 edges
9. `redraw_stock_dock_screen_with_overlay()` - 23 edges
10. `execute_builtin_tool()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `load_config()`  [INFERRED]
  src/main.rs → src/config.rs
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `build_stock_dock_context()` --references--> `StockDockContext`  [INFERRED]
  src/main.rs → src/tui.rs
- `pick_model_in_stock_ui()` --calls--> `load_provider_api_key()`  [INFERRED]
  src/main.rs → src/config.rs
- `pick_model_in_stock_ui()` --references--> `Scrollback`  [INFERRED]
  src/main.rs → src/tui.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (42 total, 10 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.08
Nodes (36): stock_composer_bg_seq(), clear_suggestions_and_draw_plain(), ComposerLayout, compute_composer_lines(), compute_dock_geometry(), compute_prompt_layout(), compute_upward_overlay_rows(), consume_x10_mouse_tail() (+28 more)

### Community 1 - "snapshot.rs"
Cohesion: 0.31
Nodes (10): build_workspace_diff(), commit_after_edit(), MAX_SNAPSHOT_BYTES, next_turn_seq(), PendingSnapshot, prepare_before_edit(), redo_next_turn(), resolve_target_path() (+2 more)

### Community 2 - "super"
Cohesion: 0.25
Nodes (4): centered_hero_centers_terminos_without_black_background(), colors_enabled(), TERMINOS_ART, TERMINOS_GRADIENT

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (22): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+14 more)

### Community 4 - "executor.rs"
Cohesion: 0.18
Nodes (11): append_bounded(), apply_color_env(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward(), run_command() (+3 more)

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
Cohesion: 0.10
Nodes (31): handle_a11y_audit_cmd(), contains_real_secret_literal(), describe_hooks(), HookCommandEntry, HookDecision, Allow, Deny, Note (+23 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "theme.rs"
Cohesion: 0.06
Nodes (45): TuiAgentObserver, TuiAgentObserver<'a>, ThemeSurface, SlatePill, TransparentBorderless, UiMode, Custom, Minimal (+37 more)

### Community 14 - "config.rs"
Cohesion: 0.08
Nodes (47): handle_connect_cmd(), handle_plugin_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), canonical_cred_key(), config_dir(), config_path(), configured_provider_keys() (+39 more)

### Community 15 - "session.rs"
Cohesion: 0.06
Nodes (44): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+36 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty"
Cohesion: 0.20
Nodes (14): char_to_byte_idx(), matching_palette_commands(), pick_stock_overlay(), prompt_stock_inline_input(), read_escape_sequence(), read_prompt_tty(), read_raw_byte_timeout(), redraw_stock_dock_screen() (+6 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "poll_raw_byte_timeout"
Cohesion: 0.33
Nodes (7): GetNumberOfConsoleInputEvents(), poll_raw_byte_timeout(), PollByte, Byte, Eof, Timeout, Sleep()

### Community 21 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "super"
Cohesion: 0.16
Nodes (19): data_dir(), home_dir(), HistoryEntry, active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly() (+11 more)

### Community 34 - "markdown.rs"
Cohesion: 0.16
Nodes (27): AnsiToken, Space, Word, find_closing_single_marker(), highlight_code_line(), highlights_triple_tilde_javascript_and_java_public_static_void(), is_fence_close(), is_horizontal_rule() (+19 more)

### Community 41 - "read_prompt_tty_docked"
Cohesion: 0.12
Nodes (20): replace_token_in_buf(), decode_leader_key(), decode_special_escape(), EscapeAction, F2, ShiftEnter, ShiftF2, ShiftTab (+12 more)

### Community 44 - "agent.rs"
Cohesion: 0.06
Nodes (44): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+36 more)

### Community 45 - "commands.rs"
Cohesion: 0.06
Nodes (82): apply_multi_model_selection(), base64_encode(), build_footer_status(), cycle_recent_model(), handle_btw_cmd(), handle_copy_cmd(), handle_diff_cmd(), handle_ecc_item_cmd() (+74 more)

### Community 49 - "rate_limit.rs"
Cohesion: 0.09
Nodes (20): handle_eval_cmd(), RateLimitConfig, eval_harness_computes_pass_at_k_and_pass_pow_k_and_persists(), EvalJudge, Command, FileExists, Grep, EvalReport (+12 more)

### Community 50 - "context.rs"
Cohesion: 0.20
Nodes (12): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+4 more)

### Community 51 - "shell_detect.rs"
Cohesion: 0.29
Nodes (11): BARE_AMBIGUOUS_WORDS, binary_exists_in_system(), BUILTIN_COMMANDS, detects_usr_bin_commands_and_builtins(), has_shell_operator(), is_env_assignment(), is_executable_file(), is_terminal_statement() (+3 more)

### Community 53 - "pathbuf"
Cohesion: 0.42
Nodes (8): is_valid_env_name(), is_windows_native_command(), leaves_natural_language_for_gemini(), ps_quote(), split_shell_words(), translate_linux_to_windows(), translate_single_segment(), translates_common_linux_commands_to_powershell()

## Knowledge Gaps
- **53 isolated node(s):** `terminos`, `ToggleMode`, `CycleRecentModel`, `Exit`, `F2` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 246 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `commands.rs` to `tui.rs`, `memory.rs`, `cli_integration.rs`, `read_prompt_tty_docked`, `security_audit.rs`, `agent.rs`, `theme.rs`, `config.rs`, `session.rs`, `rate_limit.rs`, `read_prompt_tty`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `read_prompt_tty_docked()` (e.g. with `complete_path_token()` and `replace_token_in_buf()`) actually correct?**
  _`read_prompt_tty_docked()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `ToggleMode`, `CycleRecentModel` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0782051282051282 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `commands.rs` to `tui.rs`, `markdown.rs`, `super`, `cli_integration.rs`, `install.sh`, `read_prompt_tty_docked`, `security_audit.rs`, `theme.rs`, `config.rs`, `rate_limit.rs`, `read_prompt_tty`, `super`?**
  _High betweenness centrality (0.073) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `shell_detect.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10195035460992907 - nodes in this community are weakly interconnected._