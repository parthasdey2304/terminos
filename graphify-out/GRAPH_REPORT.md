# Graph Report - terminos  (2026-12-01)

## Corpus Check
- Corpus is ~34,347 words - fits in a single context window. You may not need a graph.

## Summary
- 550 nodes · 1234 edges · 23 communities (15 shown, 8 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 79 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 17
- Community 18
- Community 19
- Community 22

## God Nodes (most connected - your core abstractions)
1. `Palette` - 42 edges
2. `MemoryStore` - 31 edges
3. `read_prompt_tty()` - 29 edges
4. `Config` - 27 edges
5. `run_interactive()` - 25 edges
6. `execute_task_capture()` - 23 edges
7. `main()` - 18 edges
8. `Program` - 16 edges
9. `redraw_prompt_with_suggestions()` - 14 edges
10. `is_terminal_statement()` - 13 edges

## Surprising Connections (you probably didn't know these)
- `complete_path_token()` --calls--> `home_dir()`  [INFERRED]
  src/path_complete.rs → src/config.rs
- `augmented_path()` --calls--> `extra_user_bin_dirs()`  [INFERRED]
  src/executor.rs → src/context.rs
- `execute_task_capture()` --calls--> `build_plan_input()`  [EXTRACTED]
  src/main.rs → src/gemini.rs
- `read_prompt_tty()` --calls--> `extract_token_at_col()`  [INFERRED]
  src/tui.rs → src/hover_docs.rs
- `read_prompt_tty()` --calls--> `render_tooltip_overlay()`  [INFERRED]
  src/tui.rs → src/hover_docs.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (23 total, 8 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.07
Nodes (64): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, Config, config_dir(), config_path(), credentials_path() (+56 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (55): HistoryEntry, active_token_range(), case_insensitive_completion_matches_learning_to_capital_learning(), complete_path_token(), format_fish_grid_lines(), grid_layout_formats_multiple_files_compactly(), longest_common_prefix(), MAX_DIR_ENTRIES (+47 more)

### Community 2 - "Community 2"
Cohesion: 0.08
Nodes (38): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+30 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 4 - "Community 4"
Cohesion: 0.06
Nodes (40): container, runs-on, steps, runs-on, steps, runs-on, steps, APT_GPG_PASSPHRASE (+32 more)

### Community 5 - "Community 5"
Cohesion: 0.08
Nodes (17): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+9 more)

### Community 6 - "Community 6"
Cohesion: 0.10
Nodes (29): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+21 more)

### Community 7 - "Community 7"
Cohesion: 0.14
Nodes (22): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+14 more)

### Community 8 - "Community 8"
Cohesion: 0.20
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 9 - "Community 9"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 10 - "Community 10"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 11 - "Community 11"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 12 - "Community 12"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 13 - "Community 13"
Cohesion: 0.17
Nodes (7): enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 14 - "Community 14"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **5 isolated node(s):** `terminos`, `Ask`, `AutoPilot`, `Safe`, `Exit`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 146 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `Community 0` to `Community 1`, `Community 2`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Ask`, `AutoPilot` to the rest of the system?**
  _5 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.06544566544566545 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `Community 0` to `Community 1`, `Community 13`, `Community 5`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05745814307458143 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Community 0` to `Community 1`, `Community 2`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._