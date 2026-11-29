# Graph Report - terminos  (2026-11-29)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 232 nodes · 532 edges · 12 communities (10 shown, 2 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 37 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9ba1adc4`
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
3. `execute_task()` - 19 edges
4. `run_interactive()` - 15 edges
5. `assess_command()` - 15 edges
6. `Config` - 14 edges
7. `handle_status_cmd()` - 12 edges
8. `main()` - 11 edges
9. `find_model_by_id()` - 9 edges
10. `parse_interaction_response()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `execute_task()` --calls--> `load_api_key()`  [INFERRED]
  src/main.rs → src/config.rs
- `apply_model_selection()` --calls--> `resolve_model_choice()`  [INFERRED]
  src/main.rs → src/models.rs
- `handle_memory_cmd()` --calls--> `now_unix_secs()`  [INFERRED]
  src/main.rs → src/memory.rs
- `execute_task()` --calls--> `find_model_by_id()`  [INFERRED]
  src/main.rs → src/models.rs
- `confirm_if_high_risk()` --calls--> `assess_command()`  [INFERRED]
  src/main.rs → src/safety.rs

## Import Cycles
- None detected.

## Communities (12 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.13
Nodes (29): Config, config_dir(), config_path(), credentials_path(), data_dir(), DEFAULT_API_BASE_URL, default_config_has_only_three_models(), ensure_private_dir() (+21 more)

### Community 1 - "Community 1"
Cohesion: 0.11
Nodes (15): ExecResult, MAX_CAPTURE_BYTES, posix_shell(), read_and_forward(), run_command(), find_header_end(), make_interaction_resp(), MockGeminiServer (+7 more)

### Community 2 - "Community 2"
Cohesion: 0.11
Nodes (18): build_fts_query(), chunking_keeps_each_chunk_small_and_bounded(), compact_cwd(), compact_line(), fts_query_sanitizes_special_characters(), insert_chunks_for_kind(), MAX_CHUNK_CHARS, MAX_CHUNKS_PER_KIND (+10 more)

### Community 3 - "Community 3"
Cohesion: 0.14
Nodes (17): build_fix_input(), CommandPlanPayload, extract_model_text(), extract_total_tokens(), FIX_SYSTEM_INSTRUCTION, GeminiPlan, parse_interaction_response(), parses_interactions_steps_and_usage() (+9 more)

### Community 4 - "Community 4"
Cohesion: 0.14
Nodes (13): build_plan_input(), confirm_if_high_risk(), execute_task(), enforces_rpm_and_tpm_sliding_window(), estimate_tokens(), finalize_tokens(), now_unix_ms(), RateLimitError (+5 more)

### Community 5 - "Community 5"
Cohesion: 0.19
Nodes (16): assess_command(), check_redirections(), extract_redirect_target(), has_pipe_to_shell(), high_risk_commands_trigger_confirmation(), is_catastrophic_target(), is_env_assignment(), looks_like_path_arg() (+8 more)

### Community 6 - "Community 6"
Cohesion: 0.28
Nodes (18): build_terminos(), configure_credentials_and_shells(), deps_missing(), detect_distro_family(), ensure_rust_installed(), ensure_sudo_if_needed(), install_binaries(), install_system_deps() (+10 more)

### Community 7 - "Community 7"
Cohesion: 0.24
Nodes (3): colors_enabled(), Palette, print_command_line()

### Community 8 - "Community 8"
Cohesion: 0.42
Nodes (8): log_err(), log_info(), log_ok(), log_warn(), remove_marker_block(), run_priv(), uninstall.sh script, usage()

### Community 9 - "Community 9"
Cohesion: 0.32
Nodes (5): build_system_snapshot(), MAX_ENTRIES, MAX_SNAPSHOT_CHARS, read_distro_pretty_name(), snapshot_is_compact_and_contains_cwd()

## Knowledge Gaps
- **2 isolated node(s):** `terminos`, `Safe`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 36 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MemoryStore` connect `Community 2` to `Community 0`, `Community 4`?**
  _High betweenness centrality (0.102) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `execute_task()` (e.g. with `load_api_key()` and `find_model_by_id()`) actually correct?**
  _`execute_task()` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `terminos`, `Safe` to the rest of the system?**
  _2 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.13205128205128205 - nodes in this community are weakly interconnected._
- **Why does `execute_task()` connect `Community 4` to `Community 0`, `Community 1`, `Community 2`, `Community 3`, `Community 7`, `Community 9`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `run_interactive()` (e.g. with `find_model_by_id()` and `current_usage()`) actually correct?**
  _`run_interactive()` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.10960960960960961 - nodes in this community are weakly interconnected._