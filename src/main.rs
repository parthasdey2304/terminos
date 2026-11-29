mod config;
mod context;
mod executor;
mod gemini;
mod memory;
mod models;
mod rate_limit;
mod safety;
mod ui;

use config::{
    config_path, credentials_path, load_api_key, load_config, mask_api_key, memory_db_path,
    save_config, Config,
};
use memory::{format_relative_age, now_unix_secs, MemoryStore};
use models::{find_model_by_id, resolve_model_choice, ALLOWED_MODELS, DEFAULT_MODEL_ID};
use rate_limit::{
    current_usage, estimate_tokens, finalize_tokens, reserve_slot, rollback_reservation,
};
use safety::{assess_command, RiskLevel};
use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use ui::{print_command_line, print_logo, Palette};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let palette = Palette::new();
    let mut cfg = load_config();
    let db_path = memory_db_path();
    let mut store = match MemoryStore::open_at(&db_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "{}",
                palette.crimson(&format!("[terminos] failed to open memory DB: {e}"))
            );
            return ExitCode::from(1);
        }
    };

    if args.is_empty() {
        return run_interactive(&palette, &mut cfg, &mut store, &db_path);
    }

    let first = args[0].as_str();
    match first {
        "--help" | "-h" | "/help" => {
            print_help(&palette);
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("terminos {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "/model" => {
            let rest = args[1..].join(" ");
            handle_model_cmd(&palette, &mut cfg, &rest, true)
        }
        "/status" => {
            handle_status_cmd(&palette, &cfg, &store, &db_path);
            ExitCode::SUCCESS
        }
        "/memory" => {
            let query = args[1..].join(" ");
            handle_memory_cmd(&palette, &store, &query);
            ExitCode::SUCCESS
        }
        "/clear" => {
            handle_clear_cmd(&palette, &mut store);
            ExitCode::SUCCESS
        }
        _ => {
            let prompt = args.join(" ");
            let code = execute_task(&palette, &cfg, &mut store, &prompt);
            if code == 0 {
                ExitCode::SUCCESS
            } else {
                let byte = (code & 0xff) as u8;
                ExitCode::from(if byte == 0 { 1 } else { byte })
            }
        }
    }
}

fn run_interactive(
    p: &Palette,
    cfg: &mut Config,
    store: &mut MemoryStore,
    db_path: &Path,
) -> ExitCode {
    let active = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
    let limits = cfg.limits_for(active.id);
    let (rpm_used, tpm_used) = current_usage(store.conn(), active.id);
    let stats = store.stats(Some(db_path)).ok();
    let chunks = stats.map(|s| s.chunk_count).unwrap_or(0);

    print_logo(
        p,
        active.display_name,
        rpm_used,
        limits.rpm,
        tpm_used,
        limits.tpm,
        chunks,
    );

    let stdin = io::stdin();
    loop {
        print!("{} ", p.steel_bold("terminos❯"));
        let _ = io::stdout().flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("{}", p.crimson(&format!("[terminos] input error: {e}")));
                return ExitCode::from(1);
            }
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with('/') {
            let mut parts = trimmed.splitn(2, char::is_whitespace);
            let cmd = parts.next().unwrap_or("");
            let arg = parts.next().unwrap_or("").trim();
            match cmd {
                "/exit" | "/quit" => break,
                "/help" => print_help(p),
                "/status" => handle_status_cmd(p, cfg, store, db_path),
                "/memory" => handle_memory_cmd(p, store, arg),
                "/clear" => handle_clear_cmd(p, store),
                "/model" => {
                    let _ = handle_model_cmd(p, cfg, arg, true);
                }
                _ => {
                    eprintln!(
                        "{}",
                        p.amber(&format!(
                            "[terminos] unknown slash command '{cmd}'. Type /help for options."
                        ))
                    );
                }
            }
            continue;
        }

        let _ = execute_task(p, cfg, store, trimmed);
    }

    ExitCode::SUCCESS
}

fn execute_task(p: &Palette, cfg: &Config, store: &mut MemoryStore, prompt: &str) -> i32 {
    let Some(api_key) = load_api_key() else {
        eprintln!(
            "{}",
            p.crimson("[terminos] Gemini API key not found. Run install.sh or set GEMINI_API_KEY.")
        );
        return 1;
    };

    let cwd = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let cwd_str = cwd.to_string_lossy().into_owned();
    let model = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
    let limits = cfg.limits_for(model.id);
    let base_url = cfg.effective_api_base_url();

    let snapshot = context::build_system_snapshot(&cwd);
    let memory_ctx = store.recall_for_prompt(prompt, &cwd_str);
    let input_text = gemini::build_plan_input(prompt, &snapshot, &memory_ctx);
    let est_tokens = estimate_tokens(&input_text);

    let reservation = match reserve_slot(store.conn_mut(), model.id, &limits, est_tokens, true) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{}", p.crimson(&format!("[terminos] {e}")));
            return 1;
        }
    };

    let plan = match gemini::request_commands(&base_url, &api_key, model, &input_text, false) {
        Ok(plan) => {
            if let Some(actual) = plan.total_tokens {
                finalize_tokens(store.conn(), reservation.event_id, actual);
            }
            plan
        }
        Err(err) => {
            if err.starts_with("TRANSPORT:") {
                rollback_reservation(store.conn(), reservation.event_id);
            }
            let msg = err.strip_prefix("TRANSPORT:").unwrap_or(&err);
            eprintln!("{}", p.crimson(&format!("[terminos] {msg}")));
            return 1;
        }
    };

    if plan.commands.is_empty() {
        eprintln!("{}", p.amber("[terminos] no executable commands returned."));
        return 1;
    }

    let mut agg_stdout = String::new();
    let mut agg_stderr = String::new();
    let mut failed_info: Option<(String, i32, String, String)> = None;

    for cmd in &plan.commands {
        print_command_line(p, cmd);
        if !confirm_if_high_risk(p, cmd, &cwd) {
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &plan.commands,
                130,
                "aborted",
                &agg_stdout,
                "user declined high-risk command",
                &[],
                None,
            );
            return 130;
        }

        match executor::run_command(cmd, &cwd) {
            Ok(res) => {
                if !res.stdout.is_empty() {
                    agg_stdout.push_str(&res.stdout);
                }
                if !res.stderr.is_empty() {
                    agg_stderr.push_str(&res.stderr);
                }
                if res.exit_code != 0 {
                    failed_info = Some((cmd.clone(), res.exit_code, res.stdout, res.stderr));
                    break;
                }
            }
            Err(e) => {
                let err_s = format!("spawn failed: {e}");
                agg_stderr.push_str(&err_s);
                failed_info = Some((cmd.clone(), 127, String::new(), err_s));
                break;
            }
        }
    }

    let Some((failed_cmd, exit_code, fail_out, fail_err)) = failed_info else {
        let _ = store.record_episode(
            &cwd_str,
            prompt,
            &plan.commands,
            0,
            "success",
            &agg_stdout,
            &agg_stderr,
            &[],
            None,
        );
        return 0;
    };

    // Auto-retry once with AI-generated fix (gated by safety + RPM/TPM)
    eprintln!(
        "{}",
        p.amber(&format!(
            "[terminos] command exited {exit_code}; attempting 1 auto-fix..."
        ))
    );

    let fix_input = gemini::build_fix_input(
        prompt,
        &failed_cmd,
        exit_code,
        &fail_out,
        &fail_err,
        &snapshot,
        &memory_ctx,
    );
    let fix_est = estimate_tokens(&fix_input);

    let fix_res = match reserve_slot(store.conn_mut(), model.id, &limits, fix_est, true) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] auto-fix skipped: {e}"))
            );
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &plan.commands,
                exit_code,
                "failed",
                &agg_stdout,
                &agg_stderr,
                &[],
                None,
            );
            return exit_code;
        }
    };

    let fix_plan = match gemini::request_commands(&base_url, &api_key, model, &fix_input, true) {
        Ok(fp) => {
            if let Some(actual) = fp.total_tokens {
                finalize_tokens(store.conn(), fix_res.event_id, actual);
            }
            fp
        }
        Err(err) => {
            if err.starts_with("TRANSPORT:") {
                rollback_reservation(store.conn(), fix_res.event_id);
            }
            let msg = err.strip_prefix("TRANSPORT:").unwrap_or(&err);
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] auto-fix error: {msg}"))
            );
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &plan.commands,
                exit_code,
                "failed",
                &agg_stdout,
                &agg_stderr,
                &[],
                None,
            );
            return exit_code;
        }
    };

    if fix_plan.commands.is_empty() {
        let _ = store.record_episode(
            &cwd_str,
            prompt,
            &plan.commands,
            exit_code,
            "failed",
            &agg_stdout,
            &agg_stderr,
            &[],
            None,
        );
        return exit_code;
    }

    let mut fix_exit = 0;
    for fcmd in &fix_plan.commands {
        print_command_line(p, fcmd);
        if !confirm_if_high_risk(p, fcmd, &cwd) {
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &plan.commands,
                exit_code,
                "aborted",
                &agg_stdout,
                &agg_stderr,
                &fix_plan.commands,
                Some(130),
            );
            return 130;
        }
        match executor::run_command(fcmd, &cwd) {
            Ok(res) => {
                if !res.stdout.is_empty() {
                    agg_stdout.push_str(&res.stdout);
                }
                if !res.stderr.is_empty() {
                    agg_stderr.push_str(&res.stderr);
                }
                fix_exit = res.exit_code;
                if fix_exit != 0 {
                    break;
                }
            }
            Err(e) => {
                agg_stderr.push_str(&format!("fix spawn failed: {e}"));
                fix_exit = 127;
                break;
            }
        }
    }

    let outcome = if fix_exit == 0 { "fixed" } else { "failed" };
    let _ = store.record_episode(
        &cwd_str,
        prompt,
        &plan.commands,
        exit_code,
        outcome,
        &agg_stdout,
        &agg_stderr,
        &fix_plan.commands,
        Some(fix_exit),
    );
    fix_exit
}

fn confirm_if_high_risk(p: &Palette, cmd: &str, cwd: &Path) -> bool {
    match assess_command(cmd, cwd) {
        RiskLevel::Safe => true,
        RiskLevel::HighRisk(reasons) => {
            eprint!(
                "{}",
                p.amber(&format!(
                    "[safety] high-risk ({}) — execute? [y/N]: ",
                    reasons.join(", ")
                ))
            );
            let _ = io::stderr().flush();
            let mut ans = String::new();
            if io::stdin().lock().read_line(&mut ans).is_err() {
                return false;
            }
            let norm = ans.trim().to_ascii_lowercase();
            norm == "y" || norm == "yes"
        }
    }
}

fn handle_model_cmd(p: &Palette, cfg: &mut Config, arg: &str, allow_prompt: bool) -> ExitCode {
    if !arg.trim().is_empty() {
        return apply_model_selection(p, cfg, arg);
    }

    println!("{}", p.steel_bold("Available Terminos Models:"));
    for (i, m) in ALLOWED_MODELS.iter().enumerate() {
        let lim = cfg.limits_for(m.id);
        let is_active = cfg.active_model.eq_ignore_ascii_case(m.id);
        let marker = if is_active {
            p.emerald("* active")
        } else {
            p.slate(" ")
        };
        let default_tag = if m.id == DEFAULT_MODEL_ID {
            p.slate(" [default]")
        } else {
            String::new()
        };
        println!(
            "  {} {}) {} ({}) — {} RPM / {} TPM {}",
            marker,
            i + 1,
            p.cyan_cmd(m.display_name),
            p.slate(m.id),
            lim.rpm,
            lim.tpm,
            default_tag
        );
    }

    if !allow_prompt {
        return ExitCode::SUCCESS;
    }

    let stdin_is_tty = io::stdin().is_terminal();
    print!(
        "{}",
        p.silver("Select model [1-3] (Enter to keep current): ")
    );
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().lock().read_line(&mut input) {
        Ok(0) => {
            if !stdin_is_tty {
                // Non-interactive pipe with empty EOF: keep listing clean
                println!();
            }
            ExitCode::SUCCESS
        }
        Ok(_) => {
            let trimmed = input.trim();
            if trimmed.is_empty() {
                ExitCode::SUCCESS
            } else {
                apply_model_selection(p, cfg, trimmed)
            }
        }
        Err(_) => ExitCode::SUCCESS,
    }
}

fn apply_model_selection(p: &Palette, cfg: &mut Config, choice: &str) -> ExitCode {
    if let Some(spec) = resolve_model_choice(choice) {
        cfg.active_model = spec.id.to_string();
        if let Err(e) = save_config(cfg) {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed to save config: {e}"))
            );
            return ExitCode::from(1);
        }
        let lim = cfg.limits_for(spec.id);
        println!(
            "{} {} ({}) — {} RPM / {} TPM",
            p.emerald("✓ Active model:"),
            p.cyan_cmd(spec.display_name),
            spec.id,
            lim.rpm,
            lim.tpm
        );
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "{}",
            p.crimson(
                "[terminos] invalid model. Choose 1 (Gemini 3.5 Flash lite), 2 (Gemini 3.8 Flash), or 3 (Gemini 4 Hydrogen)."
            )
        );
        ExitCode::from(1)
    }
}

fn handle_status_cmd(p: &Palette, cfg: &Config, store: &MemoryStore, db_path: &Path) {
    let active = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
    let lim = cfg.limits_for(active.id);
    let (rpm_used, tpm_used) = current_usage(store.conn(), active.id);
    let masked_key = load_api_key()
        .map(|k| mask_api_key(&k))
        .unwrap_or_else(|| "(not set)".to_string());
    let stats = store.stats(Some(db_path)).ok();

    println!("{}", p.steel_bold("Terminos Status"));
    println!(
        "  model      : {} ({})",
        p.cyan_cmd(active.display_name),
        active.id
    );
    println!("  thinking   : {}", active.thinking_level);
    println!(
        "  rate limit : {}/{} RPM · {}/{} TPM (60s window)",
        rpm_used, lim.rpm, tpm_used, lim.tpm
    );
    println!("  api key    : {}", masked_key);
    println!("  config     : {}", config_path().display());
    println!("  credentials: {}", credentials_path().display());
    if let Some(s) = stats {
        println!(
            "  memory     : {} episodes, {} tiny chunks ({} bytes) at {}",
            s.episode_count,
            s.chunk_count,
            s.db_bytes,
            db_path.display()
        );
    }
}

fn handle_memory_cmd(p: &Palette, store: &MemoryStore, query: &str) {
    let cwd = env::current_dir()
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_string());
    let now = now_unix_secs();

    let chunks = if query.trim().is_empty() {
        store.list_recent_chunks(10).unwrap_or_default()
    } else {
        store.recall_chunks(query, &cwd, 10).unwrap_or_default()
    };

    if chunks.is_empty() {
        println!("{}", p.slate("(no memory chunks recorded yet)"));
        return;
    }

    println!("{}", p.steel_bold("Terminos Chunked Memory:"));
    for c in chunks {
        let age = format_relative_age(now - c.created_at);
        println!(
            "  {} {}",
            p.slate(&format!("[{}|{}|{}]", age, c.chunk_kind, c.cwd)),
            p.silver(&c.content)
        );
    }
}

fn handle_clear_cmd(p: &Palette, store: &mut MemoryStore) {
    match store.clear_memories() {
        Ok(()) => println!("{}", p.emerald("✓ Memory chunks cleared.")),
        Err(e) => eprintln!(
            "{}",
            p.crimson(&format!("[terminos] failed to clear memory: {e}"))
        ),
    }
}

fn print_help(p: &Palette) {
    println!(
        "{}",
        p.steel_bold("Terminos — Secure Low-RAM Linux Terminal Agent")
    );
    println!("Usage:");
    println!("  terminos                    Launch interactive mode with logo");
    println!("  terminos <task>             Generate & run shell command(s) directly");
    println!("  terminos /model [1|2|3]     List or switch between the 3 Gemini models");
    println!("  terminos /status            Show active model, rate limits, key & DB stats");
    println!("  terminos /memory [query]    Inspect or search chunked memory");
    println!("  terminos /clear             Clear stored memory chunks");
    println!("  terminos /help              Show this help");
}
