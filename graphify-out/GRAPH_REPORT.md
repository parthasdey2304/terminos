# Graph Report - terminos  (2026-11-29)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 266 nodes · 631 edges · 16 communities (14 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 42 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `468b0f39`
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
- Community 12
- Community 13
- Community 15

## God Nodes (most connected - your core abstractions)
1. `Palette` - 24 edges
2. `MemoryStore` - 21 edges
3. `execute_task()` - 20 edges
4. `Config` - 18 edges
5. `run_interactive()` - 16 edges
6. `main()` - 12 edges
7. `handle_status_cmd()` - 12 edges
8. `assess_tokens()` - 11 edges
9. `parse_interaction_response()` - 10 edges
10. `make_interaction_resp()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `handle_memory_cmd()` --calls--> `now_unix_secs()`  [INFERRED]
  src/main.rs → src/memory.rs
- `augmented_path()` --calls--> `extra_user_bin_dirs()`  [INFERRED]
  src/executor.rs → src/context.rs
- `execute_task()` --calls--> `find_model_by_id()`  [INFERRED]
  src/main.rs → src/models.rs
- `handle_status_cmd()` --calls--> `find_model_by_id()`  [INFERRED]
  src/main.rs → src/models.rs
- `run_interactive()` --calls--> `find_model_by_id()`  [INFERRED]
  src/main.rs → src/models.rs

## Import Cycles
- None detected.

## Communities (16 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.10
Nodes (18): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+10 more)

### Community 1 - "Community 1"
Cohesion: 0.19
Nodes (12): find_header_end(), make_interaction_resp(), MockGeminiServer, read_http_body(), TempWorkspace, test_access_command_and_autopilot_mode(), test_failure_auto_retry_and_chunked_memory_recall(), test_high_risk_command_prompts_and_respects_yn() (+4 more)

### Community 2 - "Community 2"
Cohesion: 0.14
Nodes (20): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, FixContext, GeminiPlan (+12 more)

### Community 3 - "Community 3"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 4 - "Community 4"
Cohesion: 0.25
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 5 - "Community 5"
Cohesion: 0.24
Nodes (15): apply_model_selection(), execute_task(), handle_access_cmd(), handle_clear_cmd(), handle_memory_cmd(), handle_model_cmd(), main(), print_help() (+7 more)

### Community 6 - "Community 6"
Cohesion: 0.20
Nodes (11): append_bounded(), apply_color_env(), augmented_path(), ExecResult, MAX_CAPTURE_BYTES, posix_shell(), prepare_shell_command(), read_and_forward() (+3 more)

### Community 7 - "Community 7"
Cohesion: 0.22
Nodes (14): config_dir(), config_path(), credentials_path(), data_dir(), DEFAULT_API_BASE_URL, ensure_private_dir(), home_dir(), load_api_key() (+6 more)

### Community 8 - "Community 8"
Cohesion: 0.15
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 9 - "Community 9"
Cohesion: 0.22
Nodes (5): colors_enabled(), LogoInfo, Palette, print_command_line(), print_logo()

### Community 10 - "Community 10"
Cohesion: 0.27
Nodes (8): build_system_snapshot(), detect_available_tools(), extra_user_bin_dirs(), find_git_info(), MAX_ENTRIES, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), snapshot_is_compact_and_contains_cwd()

### Community 11 - "Community 11"
Cohesion: 0.31
Nodes (5): Config, default_config_has_only_three_models(), load_config(), confirm_if_high_risk(), find_model_by_id()

### Community 12 - "Community 12"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 13 - "Community 13"
Cohesion: 0.29
Nodes (6): access_mode_resolution_and_backward_compat(), AccessMode, Ask, AutoPilot, resolve_access_choice(), apply_access_selection()

## Knowledge Gaps
- **4 isolated node(s):** `Ask`, `AutoPilot`, `terminos`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 39 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 0` to `Community 8`, `Community 5`, `Community 7`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `execute_task()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ask`, `AutoPilot`, `terminos` to the rest of the system?**
  _4 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.10158730158730159 - nodes in this community are weakly interconnected._
- **Why does `execute_task()` connect `Community 5` to `Community 0`, `Community 2`, `Community 6`, `Community 7`, `Community 8`, `Community 9`, `Community 10`, `Community 11`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `run_interactive()` (e.g. with `find_model_by_id()` and `current_usage()`) actually correct?**
  _`run_interactive()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.13846153846153847 - nodes in this community are weakly interconnected._