# Graph Report - terminos  (2026-11-29)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 242 nodes · 552 edges · 12 communities (10 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 36 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `679cf93a`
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
- Community 11

## God Nodes (most connected - your core abstractions)
1. `Palette` - 22 edges
2. `MemoryStore` - 21 edges
3. `execute_task()` - 17 edges
4. `run_interactive()` - 15 edges
5. `Config` - 14 edges
6. `handle_status_cmd()` - 12 edges
7. `main()` - 11 edges
8. `assess_tokens()` - 11 edges
9. `parse_interaction_response()` - 10 edges
10. `find_model_by_id()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `apply_model_selection()` --calls--> `save_config()`  [INFERRED]
  src/main.rs → src/config.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs
- `execute_task()` --calls--> `build_plan_input()`  [EXTRACTED]
  src/main.rs → src/gemini.rs
- `execute_task()` --calls--> `reserve_slot()`  [INFERRED]
  src/main.rs → src/rate_limit.rs

## Import Cycles
- None detected.

## Communities (12 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.12
Nodes (25): Config, credentials_path(), load_api_key(), load_config(), memory_db_path(), apply_model_selection(), confirm_if_high_risk(), execute_task() (+17 more)

### Community 1 - "Community 1"
Cohesion: 0.11
Nodes (15): ExecResult, MAX_CAPTURE_BYTES, posix_shell(), read_and_forward(), run_command(), find_header_end(), make_interaction_resp(), MockGeminiServer (+7 more)

### Community 2 - "Community 2"
Cohesion: 0.11
Nodes (18): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+10 more)

### Community 3 - "Community 3"
Cohesion: 0.13
Nodes (19): build_fix_input(), build_plan_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, GeminiPlan, parse_interaction_response() (+11 more)

### Community 4 - "Community 4"
Cohesion: 0.16
Nodes (23): assess_command(), assess_into(), assess_tokens(), check_redirections(), extract_redirect_target(), extract_shell_c_arg(), extract_target_dir_flag(), has_pipe_to_shell() (+15 more)

### Community 5 - "Community 5"
Cohesion: 0.25
Nodes (20): build_terminos(), chown_target_user(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries() (+12 more)

### Community 6 - "Community 6"
Cohesion: 0.17
Nodes (8): RateLimitConfig, enforces_rpm_and_tpm_sliding_window(), now_unix_ms(), RateLimitError, Reservation, reserve_slot(), RETENTION_MS, WINDOW_MS

### Community 7 - "Community 7"
Cohesion: 0.22
Nodes (11): config_dir(), config_path(), data_dir(), DEFAULT_API_BASE_URL, default_config_has_only_three_models(), ensure_private_dir(), home_dir(), mask_api_key() (+3 more)

### Community 8 - "Community 8"
Cohesion: 0.28
Nodes (5): build_system_snapshot(), MAX_ENTRIES, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), snapshot_is_compact_and_contains_cwd()

### Community 9 - "Community 9"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

## Knowledge Gaps
- **2 isolated node(s):** `terminos`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 36 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 2` to `Community 0`, `Community 6`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `execute_task()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Safe` to the rest of the system?**
  _2 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.11839323467230443 - nodes in this community are weakly interconnected._
- **Why does `execute_task()` connect `Community 0` to `Community 2`, `Community 3`, `Community 6`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `run_interactive()` (e.g. with `find_model_by_id()` and `current_usage()`) actually correct?**
  _`run_interactive()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.1126984126984127 - nodes in this community are weakly interconnected._