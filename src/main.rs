mod config;
mod context;
mod executor;
mod gemini;
mod hover_docs;
mod memory;
mod models;
mod path_complete;
mod rate_limit;
mod safety;
mod shell_detect;
mod tui;
mod ui;
mod win_translate;

use config::{
    config_path, credentials_path, load_api_key, load_config, mask_api_key, memory_db_path,
    resolve_access_choice, save_api_key, save_config, AccessMode, Config,
};
use context::redact_secrets;
use memory::{format_relative_age, now_unix_secs, strip_ansi, MemoryStore};
use models::{find_model_by_id, resolve_model_choice, ALLOWED_MODELS, DEFAULT_MODEL_ID};
use rate_limit::{
    current_usage, estimate_tokens, finalize_tokens, reserve_slot, rollback_reservation,
};
use safety::{assess_command, RiskLevel};
use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use ui::{format_reply_blue, logo_lines, print_command_line, print_reply_blue, LogoInfo, Palette};

const MAX_SESSION_BUF_CHARS: usize = 950;

fn main() -> ExitCode {
    ui::enable_windows_vt();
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

    // Handle single-argument slash commands passed quoted by a shell wrapper (e.g. `terminos "/access 2"`)
    let (first, rest) = if args.len() == 1 && args[0].trim_start().starts_with('/') {
        let trimmed = args[0].trim();
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        (
            parts.next().unwrap_or("").to_string(),
            parts.next().unwrap_or("").trim().to_string(),
        )
    } else {
        (args[0].clone(), args[1..].join(" "))
    };

    match first.as_str() {
        "--help" | "-h" | "/help" => {
            print_help(&palette);
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("terminos {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "/model" => handle_model_cmd(&palette, &mut cfg, &rest, true),
        "/access" => handle_access_cmd(&palette, &mut cfg, &rest, true),
        "/status" => {
            handle_status_cmd(&palette, &cfg, &store, &db_path);
            ExitCode::SUCCESS
        }
        "/memory" => {
            handle_memory_cmd(&palette, &store, &rest);
            ExitCode::SUCCESS
        }
        "/history" => {
            let _ = handle_history_cmd(&palette, &store);
            ExitCode::SUCCESS
        }
        "/clear" => {
            handle_clear_screen_cmd(&palette, &cfg, &store, &db_path);
            ExitCode::SUCCESS
        }
        "/clear-memory" => {
            handle_clear_cmd(&palette, &mut store);
            ExitCode::SUCCESS
        }
        _ => {
            let prompt = args.join(" ");
            let mut cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let mut session_log = context::read_terminal_session_context();
            let code = if shell_detect::is_terminal_statement(&prompt, &cwd) {
                run_direct_command(
                    &palette,
                    &cfg,
                    &mut store,
                    &prompt,
                    &mut cwd,
                    &mut session_log,
                    true,
                )
            } else {
                execute_task(
                    &palette,
                    &cfg,
                    &mut store,
                    &prompt,
                    &mut cwd,
                    &mut session_log,
                )
            };
            if code == 0 {
                ExitCode::SUCCESS
            } else {
                let byte = (code & 0xff) as u8;
                ExitCode::from(if byte == 0 { 1 } else { byte })
            }
        }
    }
}

struct AltScreenGuard {
    active: bool,
}

impl AltScreenGuard {
    fn enter_if_tty(is_tty: bool) -> Self {
        if is_tty {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?1049h\x1b[2J\x1b[H");
            let _ = out.flush();
        }
        Self { active: is_tty }
    }
}

impl Drop for AltScreenGuard {
    fn drop(&mut self) {
        if self.active {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?1006l\x1b[?1003l\x1b[?1000l\x1b[?1049l\x1b[?25h");
            let _ = out.flush();
        }
    }
}

#[cfg(unix)]
fn install_prompt_sigint_handler() {
    extern "C" fn on_sigint(_sig: std::os::raw::c_int) {
        tui::EXIT_ON_SIGINT.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    extern "C" {
        fn signal(sig: std::os::raw::c_int, handler: usize) -> usize;
        fn siginterrupt(sig: std::os::raw::c_int, flag: std::os::raw::c_int)
            -> std::os::raw::c_int;
    }
    const SIGINT: std::os::raw::c_int = 2;
    tui::EXIT_ON_SIGINT.store(false, std::sync::atomic::Ordering::SeqCst);
    unsafe {
        signal(SIGINT, on_sigint as *const () as usize);
        siginterrupt(SIGINT, 1);
    }
}

#[cfg(unix)]
fn ignore_sigint_during_child() {
    extern "C" {
        fn signal(sig: std::os::raw::c_int, handler: usize) -> usize;
    }
    const SIGINT: std::os::raw::c_int = 2;
    const SIG_IGN: usize = 1;
    unsafe {
        signal(SIGINT, SIG_IGN);
    }
}

#[cfg(not(unix))]
fn install_prompt_sigint_handler() {}

#[cfg(not(unix))]
fn ignore_sigint_during_child() {}

fn append_session_entry(session_log: &mut String, cmd: &str, out: &str, err: &str) {
    let clean_out = strip_ansi(out);
    let clean_err = strip_ansi(err);
    let mut entry = format!("$ {cmd}\n");
    if !clean_out.trim().is_empty() {
        entry.push_str(clean_out.trim());
        entry.push('\n');
    }
    if !clean_err.trim().is_empty() {
        entry.push_str(clean_err.trim());
        entry.push('\n');
    }
    let redacted = redact_secrets(&entry);
    session_log.push_str(&redacted);
    let chars: Vec<char> = session_log.chars().collect();
    if chars.len() > MAX_SESSION_BUF_CHARS {
        *session_log = chars[chars.len() - MAX_SESSION_BUF_CHARS..]
            .iter()
            .collect();
    }
}

fn current_logo_lines(
    p: &Palette,
    cfg: &Config,
    store: &MemoryStore,
    db_path: &Path,
) -> Vec<String> {
    let active = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
    let limits = cfg.limits_for(active.id);
    let (rpm_used, tpm_used) = current_usage(store.conn(), active.id);
    let stats = store.stats(Some(db_path)).ok();
    let chunks = stats.map(|s| s.chunk_count).unwrap_or(0);
    logo_lines(
        p,
        &LogoInfo {
            active_model: active.display_name,
            access_mode: cfg.access_mode.display_name(),
            rpm_used,
            rpm_limit: limits.rpm,
            tpm_used,
            tpm_limit: limits.tpm,
            chunk_count: chunks,
        },
    )
}

fn run_interactive(
    p: &Palette,
    cfg: &mut Config,
    store: &mut MemoryStore,
    db_path: &Path,
) -> ExitCode {
    let is_tty = io::stdin().is_terminal() && io::stdout().is_terminal();
    let _alt_guard = AltScreenGuard::enter_if_tty(is_tty);

    let initial_logo = current_logo_lines(p, cfg, store, db_path);
    for line in &initial_logo {
        println!("{line}");
    }

    let mut scrollback = tui::Scrollback::new(initial_logo);
    if is_tty && load_api_key().is_none() {
        let _ = ensure_api_key_interactive(p);
    }
    let mut history: Vec<String> = store.recent_prompts(80);
    let mut numbered_history: Vec<memory::HistoryEntry> = store.list_prompt_history(200);
    let mut session_cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut session_log = context::read_terminal_session_context();
    let prompt_prefix = p.steel_bold("terminos❯");

    if is_tty {
        install_prompt_sigint_handler();
    }

    loop {
        if tui::EXIT_ON_SIGINT.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        let raw_line = if is_tty {
            match tui::read_prompt_tty(
                p,
                &mut scrollback,
                &history,
                &numbered_history,
                &prompt_prefix,
                &session_cwd,
                cfg,
            ) {
                tui::PromptOutcome::Line(l) => l,
                tui::PromptOutcome::Exit => break,
            }
        } else {
            print!("{prompt_prefix} ");
            let _ = io::stdout().flush();
            let mut l = String::new();
            match io::stdin().lock().read_line(&mut l) {
                Ok(0) => {
                    println!();
                    break;
                }
                Ok(_) => l,
                Err(e) => {
                    eprintln!("{}", p.crimson(&format!("[terminos] input error: {e}")));
                    return ExitCode::from(1);
                }
            }
        };

        let mut effective_line = raw_line.trim().to_string();
        if effective_line.is_empty() {
            continue;
        }

        // `!N` history recall (e.g. `!34`) -> print the Nth message in green/blue & run it
        if let Some(num) = tui::parse_bang_history_num(&effective_line) {
            if let Some(entry) = store.get_prompt_history_by_num(num) {
                let colored = if entry.is_code {
                    p.emerald(&entry.prompt)
                } else {
                    p.steel_bold(&entry.prompt)
                };
                let recalled_line = format!("  {}  {}", p.slate(&format!("[!{num}]")), colored);
                println!("{recalled_line}");
                scrollback.push_line(recalled_line);
                effective_line = entry.prompt;
            } else {
                let msg = p.amber(&format!("[terminos] history entry !{num} not found."));
                eprintln!("{msg}");
                scrollback.push_line(msg);
                continue;
            }
        }

        let trimmed = effective_line.trim();
        if trimmed == "history" {
            for l in handle_history_cmd(p, store) {
                scrollback.push_line(l);
            }
            continue;
        }

        if history.last().map(|s| s.as_str()) != Some(trimmed) {
            history.push(trimmed.to_string());
        }
        scrollback.push_line(format!("{prompt_prefix} {trimmed}"));

        if trimmed.starts_with('/') && !shell_detect::is_terminal_statement(trimmed, &session_cwd) {
            let mut parts = trimmed.splitn(2, char::is_whitespace);
            let cmd = parts.next().unwrap_or("");
            let arg = parts.next().unwrap_or("").trim();
            match cmd {
                "/exit" | "/quit" => break,
                "/help" => print_help(p),
                "/status" => handle_status_cmd(p, cfg, store, db_path),
                "/memory" => handle_memory_cmd(p, store, arg),
                "/history" => {
                    for l in handle_history_cmd(p, store) {
                        scrollback.push_line(l);
                    }
                }
                "/clear" => {
                    let fresh = current_logo_lines(p, cfg, store, db_path);
                    if is_tty {
                        let mut out = io::stdout().lock();
                        let _ = out.write_all(b"\x1b[H\x1b[J");
                        let _ = out.flush();
                    }
                    for l in &fresh {
                        println!("{l}");
                    }
                    scrollback.clear_with(fresh);
                }
                "/clear-memory" => handle_clear_cmd(p, store),
                "/model" => {
                    let _ = handle_model_cmd(p, cfg, arg, true);
                }
                "/access" => {
                    let _ = handle_access_cmd(p, cfg, arg, true);
                }
                _ => {
                    let msg = p.amber(&format!(
                        "[terminos] unknown slash command '{cmd}'. Type /help for options."
                    ));
                    eprintln!("{msg}");
                    scrollback.push_line(msg);
                }
            }
            continue;
        }

        if is_tty && trimmed == "clear" {
            let fresh = current_logo_lines(p, cfg, store, db_path);
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[H\x1b[J");
            let _ = out.flush();
            for l in &fresh {
                println!("{l}");
            }
            scrollback.clear_with(fresh);
            continue;
        }

        let is_code = shell_detect::is_terminal_statement(trimmed, &session_cwd);
        store.record_prompt_history(trimmed, is_code);
        numbered_history = store.list_prompt_history(200);

        if is_tty {
            ignore_sigint_during_child();
        }

        if is_code {
            let (_, captured) = run_direct_command_capture(
                p,
                cfg,
                store,
                trimmed,
                &mut session_cwd,
                &mut session_log,
                false,
            );
            scrollback.push_captured(&captured);
        } else {
            let (_, captured) =
                execute_task_capture(p, cfg, store, trimmed, &mut session_cwd, &mut session_log);
            scrollback.push_captured(&captured);
        }

        if is_tty {
            install_prompt_sigint_handler();
        }
    }

    ExitCode::SUCCESS
}

fn run_direct_command(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cmd: &str,
    cwd: &mut PathBuf,
    session_log: &mut String,
    echo_cmd: bool,
) -> i32 {
    run_direct_command_capture(p, cfg, store, cmd, cwd, session_log, echo_cmd).0
}

fn run_direct_command_capture(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    cmd: &str,
    cwd: &mut PathBuf,
    session_log: &mut String,
    echo_cmd: bool,
) -> (i32, String) {
    #[cfg(windows)]
    let translated_owned = win_translate::translate_linux_to_windows(cmd);
    #[cfg(windows)]
    let effective_cmd: &str = translated_owned.as_deref().unwrap_or(cmd);
    #[cfg(not(windows))]
    let effective_cmd: &str = cmd;

    #[cfg(windows)]
    let should_echo = echo_cmd || translated_owned.is_some();
    #[cfg(not(windows))]
    let should_echo = echo_cmd;

    if should_echo {
        print_command_line(p, effective_cmd);
    }
    if !confirm_if_high_risk(p, cfg, cmd, cwd)
        || (effective_cmd != cmd && !confirm_if_high_risk(p, cfg, effective_cmd, cwd))
    {
        return (130, String::new());
    }

    if let Some(new_dir) = try_standalone_cd(cmd, cwd) {
        if new_dir.is_dir() {
            *cwd = new_dir;
            append_session_entry(session_log, cmd, "", "");
            return (0, String::new());
        }
        let err_s = format!("cd: {}: No such file or directory", new_dir.display());
        eprintln!("{}", p.crimson(&err_s));
        append_session_entry(session_log, cmd, "", &err_s);
        return (1, format!("{err_s}\n"));
    }

    match executor::run_command(effective_cmd, cwd) {
        Ok(res) => {
            append_session_entry(session_log, cmd, &res.stdout, &res.stderr);
            if res.exit_code != 0 {
                let cwd_str = cwd.to_string_lossy().into_owned();
                let _ = store.record_episode(
                    &cwd_str,
                    cmd,
                    &[cmd.to_string()],
                    res.exit_code,
                    "failed",
                    &res.stdout,
                    &res.stderr,
                    &[],
                    None,
                );
            }
            let combined = format!("{}{}", res.stdout, res.stderr);
            (res.exit_code, combined)
        }
        Err(e) => {
            let err_s = format!("spawn failed: {e}");
            eprintln!("{}", p.crimson(&err_s));
            append_session_entry(session_log, cmd, "", &err_s);
            (127, format!("{err_s}\n"))
        }
    }
}

fn execute_task(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    prompt: &str,
    cwd: &mut PathBuf,
    session_log: &mut String,
) -> i32 {
    execute_task_capture(p, cfg, store, prompt, cwd, session_log).0
}

fn ensure_api_key_interactive(p: &Palette) -> Option<String> {
    if let Some(existing) = load_api_key() {
        return Some(existing);
    }
    if !io::stdin().is_terminal() {
        return None;
    }
    eprint!(
        "{} ",
        p.cyan_cmd(
            "? Gemini API key not found. Paste your Gemini API key (or press Enter to skip):"
        )
    );
    let _ = io::stderr().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return None;
    }
    let key = input.trim();
    if key.is_empty() {
        return None;
    }
    match save_api_key(key) {
        Ok(()) => {
            eprintln!(
                "{}",
                p.emerald(&format!(
                    "✓ Saved Gemini API key securely to {} (chmod 600).",
                    credentials_path().display()
                ))
            );
            Some(key.to_string())
        }
        Err(e) => {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed to save API key: {e}"))
            );
            None
        }
    }
}

fn execute_task_capture(
    p: &Palette,
    cfg: &Config,
    store: &mut MemoryStore,
    prompt: &str,
    cwd: &mut PathBuf,
    session_log: &mut String,
) -> (i32, String) {
    let Some(api_key) = ensure_api_key_interactive(p) else {
        let msg = "[terminos] Gemini API key not found. Run install.sh or set GEMINI_API_KEY.";
        eprintln!("{}", p.crimson(msg));
        return (1, format!("{}\n", p.crimson(msg)));
    };

    let cwd_str = cwd.to_string_lossy().into_owned();
    let model = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
    let limits = cfg.limits_for(model.id);
    let base_url = cfg.effective_api_base_url();

    let snapshot = context::build_system_snapshot(cwd);
    let memory_ctx = store.recall_for_prompt(prompt, &cwd_str);
    let input_text = gemini::build_plan_input(prompt, &snapshot, &memory_ctx, session_log);
    let est_tokens = estimate_tokens(&input_text);

    let reservation = match reserve_slot(store.conn_mut(), model.id, &limits, est_tokens, true) {
        Ok(r) => r,
        Err(e) => {
            let msg = p.crimson(&format!("[terminos] {e}"));
            eprintln!("{msg}");
            return (1, format!("{msg}\n"));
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
            let styled = p.crimson(&format!("[terminos] {msg}"));
            eprintln!("{styled}");
            return (1, format!("{styled}\n"));
        }
    };

    let mut scroll_buf = String::new();
    if !plan.reply.is_empty() {
        print_reply_blue(p, &plan.reply);
        scroll_buf.push_str(&format_reply_blue(p, &plan.reply));
        scroll_buf.push('\n');
    }

    if plan.commands.is_empty() {
        if !plan.reply.is_empty() {
            append_session_entry(session_log, prompt, &plan.reply, "");
            let _ = store.record_episode(
                &cwd_str,
                prompt,
                &[],
                0,
                "reply",
                &plan.reply,
                "",
                &[],
                None,
            );
            return (0, scroll_buf);
        }
        let msg = p.amber("[terminos] no executable commands returned.");
        eprintln!("{msg}");
        return (1, format!("{msg}\n"));
    }

    let mut agg_stdout = String::new();
    let mut agg_stderr = String::new();
    let mut effective_cwd = cwd.clone();
    let mut failed_info: Option<(usize, String, i32, String, String)> = None;

    for (idx, cmd) in plan.commands.iter().enumerate() {
        print_command_line(p, cmd);
        scroll_buf.push_str(&p.cyan_cmd(cmd));
        scroll_buf.push('\n');
        if !confirm_if_high_risk(p, cfg, cmd, &effective_cwd) {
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
            return (130, scroll_buf);
        }

        if let Some(new_dir) = try_standalone_cd(cmd, &effective_cwd) {
            if new_dir.is_dir() {
                effective_cwd = new_dir;
                append_session_entry(session_log, cmd, "", "");
                continue;
            }
            let err_s = format!("cd: {}: No such file or directory", new_dir.display());
            eprintln!("{}", p.crimson(&err_s));
            scroll_buf.push_str(&p.crimson(&err_s));
            scroll_buf.push('\n');
            agg_stderr.push_str(&err_s);
            append_session_entry(session_log, cmd, "", &err_s);
            failed_info = Some((idx, cmd.clone(), 1, String::new(), err_s));
            break;
        }

        match executor::run_command(cmd, &effective_cwd) {
            Ok(res) => {
                append_session_entry(session_log, cmd, &res.stdout, &res.stderr);
                scroll_buf.push_str(&res.stdout);
                scroll_buf.push_str(&res.stderr);
                if !res.stdout.is_empty() {
                    agg_stdout.push_str(&res.stdout);
                }
                if !res.stderr.is_empty() {
                    agg_stderr.push_str(&res.stderr);
                }
                if res.exit_code != 0 {
                    failed_info = Some((idx, cmd.clone(), res.exit_code, res.stdout, res.stderr));
                    break;
                }
            }
            Err(e) => {
                let err_s = format!("spawn failed: {e}");
                agg_stderr.push_str(&err_s);
                scroll_buf.push_str(&err_s);
                scroll_buf.push('\n');
                append_session_entry(session_log, cmd, "", &err_s);
                failed_info = Some((idx, cmd.clone(), 127, String::new(), err_s));
                break;
            }
        }
    }

    let Some((failed_idx, failed_cmd, exit_code, fail_out, fail_err)) = failed_info else {
        *cwd = effective_cwd;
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
        return (0, scroll_buf);
    };

    // Auto-retry once with AI-generated fix (gated by safety + RPM/TPM)
    let retry_msg = p.amber(&format!(
        "[terminos] command exited {exit_code}; attempting 1 auto-fix..."
    ));
    eprintln!("{retry_msg}");
    scroll_buf.push_str(&retry_msg);
    scroll_buf.push('\n');

    let remaining_cmds = &plan.commands[failed_idx + 1..];
    let fix_snapshot = if &effective_cwd == cwd {
        snapshot.clone()
    } else {
        context::build_system_snapshot(&effective_cwd)
    };
    let fix_input = gemini::build_fix_input(&gemini::FixContext {
        original_prompt: prompt,
        failed_cmd: &failed_cmd,
        exit_code,
        stdout_snippet: &fail_out,
        stderr_snippet: &fail_err,
        remaining_commands: remaining_cmds,
        system_snapshot: &fix_snapshot,
        memory_chunks: &memory_ctx,
        terminal_session: session_log,
    });
    let fix_est = estimate_tokens(&fix_input);

    let fix_res = match reserve_slot(store.conn_mut(), model.id, &limits, fix_est, true) {
        Ok(r) => r,
        Err(e) => {
            let msg = p.crimson(&format!("[terminos] auto-fix skipped: {e}"));
            eprintln!("{msg}");
            scroll_buf.push_str(&msg);
            scroll_buf.push('\n');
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
            return (exit_code, scroll_buf);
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
            let styled = p.crimson(&format!("[terminos] auto-fix error: {msg}"));
            eprintln!("{styled}");
            scroll_buf.push_str(&styled);
            scroll_buf.push('\n');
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
            return (exit_code, scroll_buf);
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
        return (exit_code, scroll_buf);
    }

    let mut fix_exit = 0;
    for fcmd in &fix_plan.commands {
        print_command_line(p, fcmd);
        scroll_buf.push_str(&p.cyan_cmd(fcmd));
        scroll_buf.push('\n');
        if !confirm_if_high_risk(p, cfg, fcmd, &effective_cwd) {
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
            return (130, scroll_buf);
        }
        if let Some(new_dir) = try_standalone_cd(fcmd, &effective_cwd) {
            if new_dir.is_dir() {
                effective_cwd = new_dir;
                append_session_entry(session_log, fcmd, "", "");
                fix_exit = 0;
                continue;
            }
            let err_s = format!("cd: {}: No such file or directory", new_dir.display());
            eprintln!("{}", p.crimson(&err_s));
            scroll_buf.push_str(&p.crimson(&err_s));
            scroll_buf.push('\n');
            agg_stderr.push_str(&err_s);
            append_session_entry(session_log, fcmd, "", &err_s);
            fix_exit = 1;
            break;
        }
        match executor::run_command(fcmd, &effective_cwd) {
            Ok(res) => {
                append_session_entry(session_log, fcmd, &res.stdout, &res.stderr);
                scroll_buf.push_str(&res.stdout);
                scroll_buf.push_str(&res.stderr);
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
                let err_s = format!("fix spawn failed: {e}");
                agg_stderr.push_str(&err_s);
                scroll_buf.push_str(&err_s);
                scroll_buf.push('\n');
                append_session_entry(session_log, fcmd, "", &err_s);
                fix_exit = 127;
                break;
            }
        }
    }

    if fix_exit == 0 {
        *cwd = effective_cwd;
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
    (fix_exit, scroll_buf)
}

fn try_standalone_cd(cmd: &str, cwd: &Path) -> Option<PathBuf> {
    let trimmed = cmd.trim();
    if trimmed.contains("&&")
        || trimmed.contains("||")
        || trimmed.contains(';')
        || trimmed.contains('|')
        || trimmed.contains('\n')
    {
        return None;
    }
    let rest = if trimmed == "cd" {
        "~"
    } else {
        trimmed.strip_prefix("cd ")?.trim()
    };
    let unquoted = rest.trim_matches('"').trim_matches('\'').trim();
    if unquoted.is_empty() || unquoted == "~" {
        return Some(config::home_dir());
    }
    if let Some(sub) = unquoted.strip_prefix("~/") {
        return Some(config::home_dir().join(sub));
    }
    let p = Path::new(unquoted);
    if p.is_absolute() {
        Some(p.to_path_buf())
    } else {
        Some(cwd.join(p))
    }
}

fn confirm_if_high_risk(p: &Palette, cfg: &Config, cmd: &str, cwd: &Path) -> bool {
    if cfg.access_mode == AccessMode::AutoPilot {
        return true;
    }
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

    println!("{}", p.steel_bold("Available terminOS Models:"));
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

fn handle_access_cmd(p: &Palette, cfg: &mut Config, arg: &str, allow_prompt: bool) -> ExitCode {
    if !arg.trim().is_empty() {
        return apply_access_selection(p, cfg, arg);
    }

    println!("{}", p.steel_bold("terminOS Execution Access Mode:"));
    let ask_active = cfg.access_mode == AccessMode::Ask;
    let auto_active = cfg.access_mode == AccessMode::AutoPilot;
    println!(
        "  {} 1) {} — prompt [y/N] before high-risk/privileged commands {}",
        if ask_active {
            p.emerald("* active")
        } else {
            p.slate(" ")
        },
        p.cyan_cmd("Ask (Y/N)"),
        p.slate("[default]")
    );
    println!(
        "  {} 2) {} — execute all commands automatically without [y/N] prompts",
        if auto_active {
            p.emerald("* active")
        } else {
            p.slate(" ")
        },
        p.amber("Auto Pilot")
    );

    if !allow_prompt {
        return ExitCode::SUCCESS;
    }

    let stdin_is_tty = io::stdin().is_terminal();
    print!(
        "{}",
        p.silver("Select access mode [1-2] (Enter to keep current): ")
    );
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().lock().read_line(&mut input) {
        Ok(0) => {
            if !stdin_is_tty {
                println!();
            }
            ExitCode::SUCCESS
        }
        Ok(_) => {
            let trimmed = input.trim();
            if trimmed.is_empty() {
                ExitCode::SUCCESS
            } else {
                apply_access_selection(p, cfg, trimmed)
            }
        }
        Err(_) => ExitCode::SUCCESS,
    }
}

fn apply_access_selection(p: &Palette, cfg: &mut Config, choice: &str) -> ExitCode {
    if let Some(mode) = resolve_access_choice(choice) {
        cfg.access_mode = mode;
        if let Err(e) = save_config(cfg) {
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed to save config: {e}"))
            );
            return ExitCode::from(1);
        }
        let colored_mode = match mode {
            AccessMode::Ask => p.cyan_cmd(mode.display_name()),
            AccessMode::AutoPilot => p.amber(mode.display_name()),
        };
        println!("{} {}", p.emerald("✓ Active access mode:"), colored_mode);
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "{}",
            p.crimson("[terminos] invalid access option. Choose 1 (Ask Y/N) or 2 (Auto Pilot).")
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

    println!("{}", p.steel_bold("terminOS Status"));
    println!(
        "  model      : {} ({})",
        p.cyan_cmd(active.display_name),
        active.id
    );
    println!("  access     : {}", p.amber(cfg.access_mode.display_name()));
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

    println!("{}", p.steel_bold("terminOS Chunked Memory:"));
    for c in chunks {
        let age = format_relative_age(now - c.created_at);
        println!(
            "  {} {}",
            p.slate(&format!("[{}|{}|{}]", age, c.chunk_kind, c.cwd)),
            p.silver(&c.content)
        );
    }
}

fn handle_history_cmd(p: &Palette, store: &MemoryStore) -> Vec<String> {
    let entries = store.list_prompt_history(100);
    let mut rendered = Vec::new();
    if entries.is_empty() {
        let msg = p.slate("(no history recorded yet)");
        println!("{msg}");
        rendered.push(msg);
        return rendered;
    }

    let hdr = format!(
        "{}  ({}, {})",
        p.steel_bold("terminOS History:"),
        p.emerald("code/command"),
        p.steel_bold("Gemini prompt")
    );
    println!("{hdr}");
    rendered.push(hdr);

    for e in entries {
        let text = if e.is_code {
            p.emerald(&e.prompt)
        } else {
            p.steel_bold(&e.prompt)
        };
        let line = format!("{}  {}", p.slate(&format!("{:>4}", e.num)), text);
        println!("{line}");
        rendered.push(line);
    }
    let tip = p.slate("  Use !N (e.g. !34) to recall and run a history entry.");
    println!("{tip}");
    rendered.push(tip);
    rendered
}

fn handle_clear_screen_cmd(p: &Palette, cfg: &Config, store: &MemoryStore, db_path: &Path) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(b"\x1b[H\x1b[J");
    let _ = out.flush();
    for l in current_logo_lines(p, cfg, store, db_path) {
        println!("{l}");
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
    let title = if cfg!(windows) {
        "terminOS — Secure Low-RAM Windows Terminal Agent"
    } else {
        "terminOS — Secure Low-RAM Linux Terminal Agent"
    };
    println!("{}", p.steel_bold(title));
    println!("Usage:");
    println!("  terminos                    Launch interactive mode with logo");
    println!("  terminos <task>             Generate & run shell command(s) directly");
    println!("  terminos /model [1|2|3]     List or switch between the 3 Gemini models");
    println!("  terminos /access [1|2]      Switch between Ask (Y/N) and Auto Pilot");
    println!("  terminos /status            Show active model, access, rate limits & DB stats");
    println!("  terminos /memory [query]    Inspect or search chunked memory");
    println!("  terminos /history           Show numbered history (!N to recall)");
    println!("  terminos /clear             Clear the terminal screen");
    println!("  terminos /clear-memory      Clear stored memory chunks");
    println!("  terminos /help              Show this help");
}
