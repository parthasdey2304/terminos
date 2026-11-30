# Graph Report - terminos  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 329 nodes · 803 edges · 13 communities (11 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 53 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f99534bb`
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
- Community 12

## God Nodes (most connected - your core abstractions)
1. `Palette` - 35 edges
2. `MemoryStore` - 26 edges
3. `Config` - 23 edges
4. `execute_task_capture()` - 22 edges
5. `run_interactive()` - 21 edges
6. `main()` - 16 edges
7. `read_prompt_tty()` - 16 edges
8. `handle_status_cmd()` - 12 edges
9. `parse_interaction_response()` - 11 edges
10. `assess_tokens()` - 11 edges

## Surprising Connections (you probably didn't know these)
- `append_session_entry()` --calls--> `redact_secrets()`  [INFERRED]
  src/main.rs → src/context.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs
- `current_logo_lines()` --calls--> `current_usage()`  [INFERRED]
  src/main.rs → src/rate_limit.rs
- `execute_task_capture()` --calls--> `build_plan_input()`  [EXTRACTED]
  src/main.rs → src/gemini.rs

## Import Cycles
- None detected.

## Communities (13 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.07
Nodes (55): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, Config, config_dir(), config_path(), credentials_path() (+47 more)

### Community 1 - "Community 1"
Cohesion: 0.10
Nodes (17): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+9 more)

### Community 2 - "Community 2"
Cohesion: 0.11
Nodes (19): char_to_byte_idx(), clear_suggestions_and_draw_plain(), EXIT_ON_SIGINT, matching_slash_commands(), MAX_SCROLLBACK_LINES, MAX_SUGGESTIONS_SHOWN, PromptOutcome, Exit (+11 more)

### Community 3 - "Community 3"
Cohesion: 0.12
Nodes (21): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+13 more)

### Community 4 - "Community 4"
Cohesion: 0.20
Nodes (14): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_direct_shell_skips_gemini_and_reply_prints_in_blue(), test_failure_auto_retry_and_chunked_memory_recall() (+6 more)

### Community 5 - "Community 5"
Cohesion: 0.12
Nodes (21): build_system_snapshot(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), read_terminal_session_context(), redact_secrets() (+13 more)

### Community 6 - "Community 6"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 7 - "Community 7"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 8 - "Community 8"
Cohesion: 0.18
Nodes (13): detect_available_tools(), extra_user_bin_dirs(), append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell() (+5 more)

### Community 9 - "Community 9"
Cohesion: 0.21
Nodes (11): RateLimitConfig, current_usage(), enforces_rpm_and_tpm_sliding_window(), finalize_tokens(), now_unix_ms(), RateLimitError, Reservation, reserve_slot() (+3 more)

### Community 10 - "Community 10"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **5 isolated node(s):** `Ask`, `AutoPilot`, `terminos`, `Exit`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 50 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Palette` connect `Community 0` to `Community 2`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `execute_task_capture()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task_capture()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ask`, `AutoPilot`, `terminos` to the rest of the system?**
  _5 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.0727036676403765 - nodes in this community are weakly interconnected._
- **Why does `MemoryStore` connect `Community 1` to `Community 0`, `Community 9`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.1 - nodes in this community are weakly interconnected._
- **Why does `execute_task_capture()` connect `Community 0` to `Community 1`, `Community 3`, `Community 5`, `Community 9`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._