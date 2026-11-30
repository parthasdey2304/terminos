# Graph Report - terminos  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 324 nodes · 791 edges · 14 communities (12 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 53 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `736e3a78`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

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
- Community 13

## God Nodes (most connected - your core abstractions)
1. `Palette` - 34 edges
2. `MemoryStore` - 26 edges
3. `Config` - 23 edges
4. `execute_task_capture()` - 22 edges
5. `run_interactive()` - 21 edges
6. `main()` - 16 edges
7. `read_prompt_tty()` - 14 edges
8. `handle_status_cmd()` - 12 edges
9. `assess_tokens()` - 11 edges
10. `parse_interaction_response()` - 11 edges

## Surprising Connections (you probably didn't know these)
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `append_session_entry()` --calls--> `strip_ansi()`  [INFERRED]
  src/main.rs → src/memory.rs
- `apply_access_selection()` --calls--> `resolve_access_choice()`  [INFERRED]
  src/main.rs → src/config.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs

## Import Cycles
- None detected.

## Communities (14 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.09
Nodes (45): Config, config_dir(), config_path(), credentials_path(), ensure_private_dir(), load_api_key(), load_config(), memory_db_path() (+37 more)

### Community 1 - "Community 1"
Cohesion: 0.09
Nodes (17): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+9 more)

### Community 2 - "Community 2"
Cohesion: 0.20
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 3 - "Community 3"
Cohesion: 0.12
Nodes (24): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name() (+16 more)

### Community 4 - "Community 4"
Cohesion: 0.13
Nodes (14): char_to_byte_idx(), EXIT_ON_SIGINT, MAX_SCROLLBACK_LINES, PromptOutcome, Exit, Line, read_prompt_tty(), redraw_prompt_line() (+6 more)

### Community 5 - "Community 5"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 6 - "Community 6"
Cohesion: 0.12
Nodes (16): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, data_dir(), DEFAULT_API_BASE_URL, default_config_has_only_three_models(), home_dir() (+8 more)

### Community 7 - "Community 7"
Cohesion: 0.17
Nodes (16): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+8 more)

### Community 8 - "Community 8"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 9 - "Community 9"
Cohesion: 0.15
Nodes (10): enforces_rpm_and_tpm_sliding_window(), estimate_tokens(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS (+2 more)

### Community 10 - "Community 10"
Cohesion: 0.21
Nodes (10): append_bounded(), apply_color_env(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward(), run_command() (+2 more)

### Community 11 - "Community 11"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **5 isolated node(s):** `terminos`, `Exit`, `Safe`, `Ask`, `AutoPilot`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 48 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 0` to `Community 1`, `Community 9`?**
  _High betweenness centrality (0.077) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `execute_task_capture()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task_capture()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Exit`, `Safe` to the rest of the system?**
  _5 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.09230769230769231 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `Community 0` to `Community 4`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.08912655971479501 - nodes in this community are weakly interconnected._
- **Why does `execute_task_capture()` connect `Community 0` to `Community 9`, `Community 3`, `Community 7`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._