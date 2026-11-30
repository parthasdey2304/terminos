# Graph Report - terminos  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 492 nodes · 1050 edges · 22 communities (15 shown, 7 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 62 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `12da62b0`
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
1. `Palette` - 35 edges
2. `MemoryStore` - 27 edges
3. `Config` - 23 edges
4. `execute_task_capture()` - 21 edges
5. `run_interactive()` - 19 edges
6. `read_prompt_tty()` - 18 edges
7. `Program` - 16 edges
8. `main()` - 15 edges
9. `handle_status_cmd()` - 12 edges
10. `SetupForm` - 11 edges

## Surprising Connections (you probably didn't know these)
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `apply_access_selection()` --calls--> `resolve_access_choice()`  [INFERRED]
  src/main.rs → src/config.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs
- `execute_task_capture()` --calls--> `build_plan_input()`  [EXTRACTED]
  src/main.rs → src/gemini.rs

## Import Cycles
- 1-file cycle: `src/tui.rs -> src/tui.rs`

## Communities (22 total, 7 thin omitted)

### Community 0 - "main.rs"
Cohesion: 0.09
Nodes (48): Config, config_dir(), config_path(), credentials_path(), ensure_private_dir(), load_api_key(), load_config(), memory_db_path() (+40 more)

### Community 1 - "tui.rs"
Cohesion: 0.07
Nodes (46): cfmakeraw(), char_to_byte_idx(), clear_suggestions_and_draw_plain(), compute_prompt_layout(), ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT (+38 more)

### Community 2 - "Program"
Cohesion: 0.07
Nodes (3): TerminosSetup, Program, SetupForm

### Community 3 - "shell_detect.rs"
Cohesion: 0.08
Nodes (32): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, data_dir(), DEFAULT_API_BASE_URL, default_config_has_only_three_models(), home_dir() (+24 more)

### Community 4 - "with"
Cohesion: 0.10
Nodes (31): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+23 more)

### Community 5 - "memory.rs"
Cohesion: 0.07
Nodes (35): container, runs-on, steps, runs-on, steps, runs-on, steps, jobs (+27 more)

### Community 6 - "cli_integration.rs"
Cohesion: 0.09
Nodes (16): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+8 more)

### Community 7 - "gemini.rs"
Cohesion: 0.20
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 8 - "safety.rs"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 9 - "install.sh"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 10 - "executor.rs"
Cohesion: 0.19
Nodes (12): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+4 more)

### Community 11 - "Parthasdey.Terminos.installer.yaml"
Cohesion: 0.11
Nodes (17): Commands, Installers, Architecture, InstallerSha256, InstallerUrl, InstallerSwitches, InstallLocation, Silent (+9 more)

### Community 12 - "Parthasdey.Terminos.locale.en-US.yaml"
Cohesion: 0.15
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 13 - "rate_limit.rs"
Cohesion: 0.12
Nodes (16): Description, License, LicenseUrl, ManifestType, ManifestVersion, Moniker, PackageIdentifier, PackageLocale (+8 more)

### Community 14 - "uninstall.sh"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **5 isolated node(s):** `Exit`, `terminos`, `Ask`, `AutoPilot`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 135 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `main.rs` to `tui.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `execute_task_capture()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task_capture()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Exit`, `terminos`, `Ask` to the rest of the system?**
  _5 weakly-connected nodes found - possible missing edges._
- **Should `main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08530020703933748 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `main.rs` to `Parthasdey.Terminos.locale.en-US.yaml`, `cli_integration.rs`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Should `tui.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07049180327868852 - nodes in this community are weakly interconnected._
- **Why does `execute_task_capture()` connect `main.rs` to `shell_detect.rs`, `Parthasdey.Terminos.locale.en-US.yaml`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._