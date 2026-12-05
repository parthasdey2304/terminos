# Graph Report - terminos  (2026-12-05)

## Corpus Check
- 43 files · ~57,423 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 13)

## Summary
- 922 nodes · 2424 edges · 38 communities (28 shown, 10 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 167 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `45869ca1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- tui.rs
- tui.rs
- Palette
- shell_detect.rs
- with
- memory.rs
- cli_integration.rs
- gemini.rs
- safety.rs
- install.sh
- enter_raw_mode
- Parthasdey.Terminos.installer.yaml
- Parthasdey.Terminos.locale.en-US.yaml
- rate_limit.rs
- uninstall.sh
- ecc.rs
- apt/add-repo.sh
- read_prompt_tty
- pacman/add-repo.sh
- install.ps1
- security_audit.rs
- commands.rs
- MemoryStore
- uninstall.sh
- path_complete.rs
- UiMode
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos
- read_line_from_bytes
- decode_wheel_direction

## God Nodes (most connected - your core abstractions)
1. `MemoryStore` - 65 edges
2. `Palette` - 65 edges
3. `Config` - 59 edges
4. `run_interactive()` - 44 edges
5. `main()` - 34 edges
6. `read_prompt_tty()` - 31 edges
7. `run_agent_prompt()` - 27 edges
8. `run_harness_agent()` - 24 edges
9. `execute_builtin_tool()` - 23 edges
10. `AgentProgress` - 21 edges

## Surprising Connections (you probably didn't know these)
- `run_agent_prompt()` --calls--> `load_provider_api_key()`  [INFERRED]
  src/agent.rs → src/config.rs
- `run_agent_prompt()` --calls--> `build_system_snapshot()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `redact_secrets()`  [INFERRED]
  src/agent.rs → src/context.rs
- `run_agent_prompt()` --calls--> `execute_builtin_tool()`  [INFERRED]
  src/agent.rs → src/tools.rs
- `run_harness_agent()` --calls--> `run_agent_prompt()`  [INFERRED]
  src/commands.rs → src/agent.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (38 total, 10 thin omitted)

### Community 0 - "tui.rs"
Cohesion: 0.11
Nodes (28): HistoryEntry, cap_ghost_suffix(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT (+20 more)

### Community 1 - "tui.rs"
Cohesion: 0.06
Nodes (21): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), ecc_items_and_eval_runs_persist_cleanly(), EccItemRow, EccPluginRow, EvalRunRow (+13 more)

### Community 2 - "Palette"
Cohesion: 0.11
Nodes (25): memory_db_path(), alt_screen_disables_and_restores_alternate_scroll_mode(), alt_screen_enter_seq(), ALT_SCREEN_EXIT_SEQ, AltScreenGuard, append_session_entry(), confirm_if_high_risk(), execute_task() (+17 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.10
Nodes (21): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+13 more)

### Community 4 - "with"
Cohesion: 0.05
Nodes (54): AgentEvent, AssistantReply, Phase, Todos, ToolEnd, ToolStart, Warning, AgentObserver (+46 more)

### Community 5 - "memory.rs"
Cohesion: 0.11
Nodes (43): redact_secrets(), AgentProgress, check_write_safety(), clean_path(), compact_diff_lines(), confirm_action(), exec_edit_file(), exec_glob() (+35 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.06
Nodes (47): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+39 more)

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
Cohesion: 0.18
Nodes (17): cfmakeraw(), enter_raw(), enter_raw_mode(), GetConsoleMode(), GetStdHandle(), RawGuard, read(), read_line_tty_inner() (+9 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.06
Nodes (50): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+42 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 13 - "rate_limit.rs"
Cohesion: 0.10
Nodes (29): TuiAgentObserver, BoxGlyphs, def_accent(), def_assistant(), def_diff_add(), def_diff_del(), def_err(), def_muted() (+21 more)

### Community 14 - "uninstall.sh"
Cohesion: 0.12
Nodes (28): handle_connect_cmd(), handle_status_multi(), access_and_ui_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, canonical_cred_key(), config_path() (+20 more)

### Community 15 - "ecc.rs"
Cohesion: 0.10
Nodes (34): config_dir(), ensure_private_dir(), add_custom_item(), add_plugin_from_source(), copy_dir_recursive(), file_mtime_secs(), FrontmatterMeta, index_kind_dir() (+26 more)

### Community 16 - "apt/add-repo.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 17 - "read_prompt_tty"
Cohesion: 0.16
Nodes (11): replace_token_in_buf(), char_to_byte_idx(), PromptOutcome, Exit, Line, ToggleMode, read_prompt_tty(), Scrollback (+3 more)

### Community 18 - "pacman/add-repo.sh"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 19 - "install.ps1"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 20 - "security_audit.rs"
Cohesion: 0.18
Nodes (14): contains_real_secret_literal(), a11y_audit_flags_div_onclick_and_missing_alt(), AuditFinding, AuditReport, collect_audit_files(), is_source_ext(), run_accessibility_audit(), run_zero_skip_security_scan() (+6 more)

### Community 21 - "commands.rs"
Cohesion: 0.18
Nodes (33): apply_multi_model_selection(), handle_a11y_audit_cmd(), handle_ecc_item_cmd(), handle_eval_cmd(), handle_hooks_cmd(), handle_mcp_cmd(), handle_model_cmd_multi(), handle_plugin_cmd() (+25 more)

### Community 22 - "MemoryStore"
Cohesion: 0.22
Nodes (6): build_footer_status(), current_logo_lines(), handle_clear_screen_cmd(), load_all_mcp_servers(), MemoryStore, current_usage()

### Community 23 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 24 - "path_complete.rs"
Cohesion: 0.26
Nodes (12): data_dir(), home_dir(), active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix() (+4 more)

### Community 25 - "UiMode"
Cohesion: 0.25
Nodes (5): UiMode, Custom, Minimal, OpenCode, Split

### Community 34 - "read_line_from_bytes"
Cohesion: 0.36
Nodes (6): consume_x10_mouse_tail(), decode_utf8_char(), read_escape_sequence(), read_line_from_bytes(), read_line_ignores_trackpad_and_mouse_scroll_escapes(), utf8_width()

### Community 35 - "decode_wheel_direction"
Cohesion: 0.40
Nodes (5): decode_wheel_direction(), wheel_decoder_handles_plain_and_modified_scroll(), WheelDirection, Down, Up

## Knowledge Gaps
- **43 isolated node(s):** `terminos`, `Phase`, `ToolStart`, `ToolEnd`, `AssistantReply` (+38 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 232 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `MemoryStore` to `tui.rs`, `tui.rs`, `Palette`, `with`, `Parthasdey.Terminos.installer.yaml`, `uninstall.sh`, `ecc.rs`, `commands.rs`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `run_interactive()` (e.g. with `load_api_key()` and `save_config()`) actually correct?**
  _`run_interactive()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Phase`, `ToolStart` to the rest of the system?**
  _43 weakly-connected nodes found - possible missing edges._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10685483870967742 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `commands.rs` to `tui.rs`, `Palette`, `with`, `memory.rs`, `cli_integration.rs`, `rate_limit.rs`, `uninstall.sh`, `ecc.rs`, `read_prompt_tty`, `MemoryStore`, `UiMode`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `main()` (e.g. with `load_config()` and `memory_db_path()`) actually correct?**
  _`main()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0647342995169082 - nodes in this community are weakly interconnected._