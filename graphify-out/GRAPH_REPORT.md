# Graph Report - terminos  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 275 nodes · 658 edges · 13 communities (11 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 43 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1537e874`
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
1. `Palette` - 25 edges
2. `MemoryStore` - 22 edges
3. `execute_task()` - 20 edges
4. `Config` - 18 edges
5. `run_interactive()` - 16 edges
6. `main()` - 14 edges
7. `handle_status_cmd()` - 12 edges
8. `assess_tokens()` - 11 edges
9. `find_model_by_id()` - 10 edges
10. `make_interaction_resp()` - 10 edges

## Surprising Connections (you probably didn't know these)
- `execute_task()` --calls--> `find_model_by_id()`  [INFERRED]
  src/main.rs → src/models.rs
- `execute_task()` --calls--> `load_api_key()`  [INFERRED]
  src/main.rs → src/config.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs
- `handle_memory_cmd()` --calls--> `now_unix_secs()`  [INFERRED]
  src/main.rs → src/memory.rs
- `run_interactive()` --calls--> `print_logo()`  [INFERRED]
  src/main.rs → src/ui.rs

## Import Cycles
- None detected.

## Communities (13 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.09
Nodes (42): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, Config, config_dir(), config_path(), credentials_path() (+34 more)

### Community 1 - "Community 1"
Cohesion: 0.09
Nodes (19): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+11 more)

### Community 2 - "Community 2"
Cohesion: 0.19
Nodes (13): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_failure_auto_retry_and_chunked_memory_recall(), test_high_risk_command_prompts_and_respects_yn() (+5 more)

### Community 3 - "Community 3"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 4 - "Community 4"
Cohesion: 0.16
Nodes (13): detect_available_tools(), extra_user_bin_dirs(), append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell() (+5 more)

### Community 5 - "Community 5"
Cohesion: 0.14
Nodes (13): build_plan_input(), execute_task(), try_standalone_cd(), enforces_rpm_and_tpm_sliding_window(), estimate_tokens(), finalize_tokens(), now_unix_ms(), RateLimitError (+5 more)

### Community 6 - "Community 6"
Cohesion: 0.26
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 7 - "Community 7"
Cohesion: 0.23
Nodes (14): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan, parse_interaction_response() (+6 more)

### Community 8 - "Community 8"
Cohesion: 0.22
Nodes (5): colors_enabled(), LogoInfo, Palette, print_command_line(), print_logo()

### Community 9 - "Community 9"
Cohesion: 0.20
Nodes (10): build_system_snapshot(), find_git_info(), MAX_ENTRIES, MAX_SESSION_CONTEXT_CHARS, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), read_terminal_session_context(), redact_secrets() (+2 more)

### Community 10 - "Community 10"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **4 isolated node(s):** `Ask`, `AutoPilot`, `terminos`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 40 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 1` to `Community 0`, `Community 5`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `execute_task()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ask`, `AutoPilot`, `terminos` to the rest of the system?**
  _4 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.09350649350649351 - nodes in this community are weakly interconnected._
- **Why does `Palette` connect `Community 8` to `Community 0`, `Community 1`, `Community 5`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `run_interactive()` (e.g. with `find_model_by_id()` and `current_usage()`) actually correct?**
  _`run_interactive()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.09102564102564102 - nodes in this community are weakly interconnected._