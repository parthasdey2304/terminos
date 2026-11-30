# Graph Report - terminos  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 526 nodes · 1158 edges · 22 communities (15 shown, 7 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 69 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `6dd468f2`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- main.rs
- tui.rs
- Program
- shell_detect.rs
- with
- memory.rs
- cli_integration.rs
- gemini.rs
- safety.rs
- install.sh
- executor.rs
- Parthasdey.Terminos.installer.yaml
- Parthasdey.Terminos.locale.en-US.yaml
- rate_limit.rs
- uninstall.sh
- apt/add-repo.sh
- build-deb.sh
- pacman/add-repo.sh
- terminos

## God Nodes (most connected - your core abstractions)
1. `Palette` - 39 edges
2. `MemoryStore` - 31 edges
3. `Config` - 27 edges
4. `read_prompt_tty()` - 25 edges
5. `execute_task_capture()` - 21 edges
6. `run_interactive()` - 21 edges
7. `Program` - 16 edges
8. `main()` - 16 edges
9. `handle_status_cmd()` - 12 edges
10. `SetupForm` - 11 edges

## Surprising Connections (you probably didn't know these)
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs
- `execute_task_capture()` --calls--> `build_plan_input()`  [EXTRACTED]
  src/main.rs → src/gemini.rs
- `execute_task_capture()` --calls--> `reserve_slot()`  [INFERRED]
  src/main.rs → src/rate_limit.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (22 total, 7 thin omitted)

### Community 0 - "main.rs"
Cohesion: 0.07
Nodes (60): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, Config, config_dir(), config_path(), credentials_path() (+52 more)

### Community 1 - "tui.rs"
Cohesion: 0.06
Nodes (53): HistoryEntry, cap_ghost_suffix(), cfmakeraw(), char_to_byte_idx(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT (+45 more)

### Community 2 - "Program"
Cohesion: 0.08
Nodes (38): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), fetch_command_hover_doc(), FIX_SYSTEM_INSTRUCTION, FixContext (+30 more)

### Community 3 - "shell_detect.rs"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 4 - "with"
Cohesion: 0.09
Nodes (18): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+10 more)

### Community 5 - "memory.rs"
Cohesion: 0.07
Nodes (35): container, runs-on, steps, runs-on, steps, runs-on, steps, jobs (+27 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.10
Nodes (31): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+23 more)

### Community 7 - "gemini.rs"
Cohesion: 0.21
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 8 - "safety.rs"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 9 - "install.sh"
Cohesion: 0.18
Nodes (12): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+4 more)

### Community 10 - "executor.rs"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 13 - "rate_limit.rs"
Cohesion: 0.17
Nodes (7): enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 14 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **5 isolated node(s):** `Ask`, `AutoPilot`, `Exit`, `terminos`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 140 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `main.rs` to `tui.rs`, `Program`?**
  _High betweenness centrality (0.047) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `read_prompt_tty()` (e.g. with `extract_token_at_col()` and `render_tooltip_overlay()`) actually correct?**
  _`read_prompt_tty()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ask`, `AutoPilot`, `Exit` to the rest of the system?**
  _5 weakly-connected nodes found - possible missing edges._
- **Should `main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06827309236947791 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `with` to `main.rs`, `rate_limit.rs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `execute_task_capture()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task_capture()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0639386189258312 - nodes in this community are weakly interconnected._