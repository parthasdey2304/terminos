use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

struct TempWorkspace {
    root: PathBuf,
    home: PathBuf,
    config: PathBuf,
    data: PathBuf,
    cwd: PathBuf,
}

impl TempWorkspace {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("terminos_test_{name}_{nanos}"));
        let home = root.join("home");
        let config = root.join("config");
        let data = root.join("data");
        let cwd = root.join("cwd");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&config).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&cwd).unwrap();
        Self {
            root,
            home,
            config,
            data,
            cwd,
        }
    }

    fn cmd(&self, base_url: &str) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_terminos-core"));
        c.current_dir(&self.cwd)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_DATA_HOME", &self.data)
            .env("NO_COLOR", "1")
            .env("TERMINOS_GEMINI_API_KEY", "test-key-12345678")
            .env("TERMINOS_API_BASE_URL", base_url)
            .env("TERMINOS_NO_RATE_WAIT", "1");
        c
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct MockGeminiServer {
    base_url: String,
    received_bodies: Arc<Mutex<Vec<Value>>>,
    stop_flag: Arc<Mutex<bool>>,
}

impl MockGeminiServer {
    fn start(responses: Vec<Value>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();

        let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
        let received = Arc::new(Mutex::new(Vec::new()));
        let stop_flag = Arc::new(Mutex::new(false));

        let q_clone = Arc::clone(&queue);
        let r_clone = Arc::clone(&received);
        let s_clone = Arc::clone(&stop_flag);

        thread::spawn(move || {
            while !*s_clone.lock().unwrap() {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let req_body = read_http_body(&mut stream);
                        if let Ok(json_body) = serde_json::from_str::<Value>(&req_body) {
                            r_clone.lock().unwrap().push(json_body);
                        }
                        let resp_val = q_clone
                            .lock()
                            .unwrap()
                            .pop_front()
                            .unwrap_or_else(|| make_interaction_resp(&["true"], 100));
                        let resp_str = resp_val.to_string();
                        let http = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            resp_str.len(),
                            resp_str
                        );
                        let _ = stream.write_all(http.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            base_url: format!("http://{addr}"),
            received_bodies: received,
            stop_flag,
        }
    }

    fn requests(&self) -> Vec<Value> {
        self.received_bodies.lock().unwrap().clone()
    }
}

impl Drop for MockGeminiServer {
    fn drop(&mut self) {
        *self.stop_flag.lock().unwrap() = true;
    }
}

fn read_http_body(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut content_len: Option<usize> = None;
    let mut header_end: Option<usize> = None;

    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if header_end.is_none() {
                    if let Some(pos) = find_header_end(&buf) {
                        header_end = Some(pos);
                        let hdr = String::from_utf8_lossy(&buf[..pos]);
                        for line in hdr.lines() {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.trim().eq_ignore_ascii_case("content-length") {
                                    content_len = v.trim().parse::<usize>().ok();
                                }
                            }
                        }
                    }
                }
                if let (Some(hend), Some(clen)) = (header_end, content_len) {
                    if buf.len() >= hend + clen {
                        return String::from_utf8_lossy(&buf[hend..hend + clen]).into_owned();
                    }
                }
            }
            Err(_) => break,
        }
    }
    if let Some(hend) = header_end {
        String::from_utf8_lossy(&buf[hend..]).into_owned()
    } else {
        String::new()
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4)
}

fn make_interaction_resp(cmds: &[&str], total_tokens: u32) -> Value {
    let inner = json!({ "commands": cmds }).to_string();
    json!({
        "id": "int_mock_1",
        "status": "completed",
        "steps": [
            {
                "type": "model_output",
                "content": [
                    { "type": "text", "text": inner }
                ]
            }
        ],
        "usage": {
            "total_tokens": total_tokens
        }
    })
}

#[cfg(unix)]
#[test]
fn test_oneshot_chmod_executes_silently_without_prose() {
    let ws = TempWorkspace::new("chmod");
    let f1 = ws.cwd.join("bashfile.sh");
    let f2 = ws.cwd.join("hello.sh");
    fs::write(&f1, "#!/bin/sh\necho a\n").unwrap();
    fs::write(&f2, "#!/bin/sh\necho b\n").unwrap();
    fs::set_permissions(&f1, fs::Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(&f2, fs::Permissions::from_mode(0o644)).unwrap();

    let server = MockGeminiServer::start(vec![make_interaction_resp(
        &["chmod +x bashfile.sh", "chmod +x hello.sh"],
        220,
    )]);

    let out = ws
        .cmd(&server.base_url)
        .args([
            "can",
            "you",
            "please",
            "make",
            "the",
            "2",
            "files",
            "bashfile.sh",
            "and",
            "hello.sh",
            "into",
            "executables",
        ])
        .output()
        .unwrap();

    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout.trim(), "chmod +x bashfile.sh\nchmod +x hello.sh");
    assert_ne!(fs::metadata(&f1).unwrap().permissions().mode() & 0o111, 0);
    assert_ne!(fs::metadata(&f2).unwrap().permissions().mode() & 0o111, 0);
}

#[test]
fn test_failure_auto_retry_and_chunked_memory_recall() {
    let ws = TempWorkspace::new("retry_mem");
    let server = MockGeminiServer::start(vec![
        make_interaction_resp(&["cat missing_note_42.txt"], 150),
        make_interaction_resp(
            &["echo recovered > missing_note_42.txt && cat missing_note_42.txt"],
            180,
        ),
        make_interaction_resp(&["ls missing_note_42.txt"], 120),
    ]);

    let out = ws
        .cmd(&server.base_url)
        .arg("read missing_note_42.txt")
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("recovered"));
    assert!(ws.cwd.join("missing_note_42.txt").exists());

    // Verify /memory shows compact chunked entries including fix
    let mem_out = ws.cmd(&server.base_url).arg("/memory").output().unwrap();
    let mem_text = String::from_utf8_lossy(&mem_out.stdout);
    assert!(mem_text.contains("[") && mem_text.contains("fix"));

    // Subsequent task recalls the chunked memory in bounded context
    let out2 = ws
        .cmd(&server.base_url)
        .arg("check missing_note_42.txt again")
        .output()
        .unwrap();
    assert!(out2.status.success());
    let reqs = server.requests();
    assert_eq!(reqs.len(), 3);
    let third_input = reqs[2]["input"].as_str().unwrap();
    assert!(third_input.contains("MEMORY_CHUNKS:"));
    assert!(third_input.contains("missing_note_42"));
}

#[test]
fn test_high_risk_command_prompts_and_respects_yn() {
    let ws = TempWorkspace::new("safety");
    let victim = ws.cwd.join("victim_dir");
    fs::create_dir_all(&victim).unwrap();
    fs::write(victim.join("keep.txt"), "important").unwrap();

    let server = MockGeminiServer::start(vec![
        make_interaction_resp(&["rm -rf ./victim_dir"], 100),
        make_interaction_resp(&["rm -rf ./victim_dir"], 100),
        make_interaction_resp(&["echo x > /tmp/terminos_outside_block_test.txt"], 100),
    ]);

    // Declined with 'n'
    let mut child = ws
        .cmd(&server.base_url)
        .arg("delete victim_dir")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(b"n\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("high-risk"));
    assert!(victim.exists());

    // Approved with 'y'
    let mut child_y = ws
        .cmd(&server.base_url)
        .arg("delete victim_dir")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child_y.stdin.as_mut().unwrap().write_all(b"y\n").unwrap();
    let out_y = child_y.wait_with_output().unwrap();
    assert!(out_y.status.success());
    assert!(!victim.exists());

    // Outside-cwd write blocked when declined
    let mut child_out = ws
        .cmd(&server.base_url)
        .arg("write outside")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child_out.stdin.as_mut().unwrap().write_all(b"n\n").unwrap();
    let res_out = child_out.wait_with_output().unwrap();
    assert!(!res_out.status.success());
    assert!(!Path::new("/tmp/terminos_outside_block_test.txt").exists());
}

#[test]
fn test_model_command_and_rate_limit_across_processes() {
    let ws = TempWorkspace::new("models_rl");
    let server = MockGeminiServer::start(vec![
        make_interaction_resp(&["true"], 100),
        make_interaction_resp(&["true"], 100),
        make_interaction_resp(&["true"], 100),
        make_interaction_resp(&["true"], 100),
        make_interaction_resp(&["true"], 100),
        make_interaction_resp(&["true"], 100),
    ]);

    // List models
    let list_out = ws
        .cmd(&server.base_url)
        .arg("/model")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let list_txt = String::from_utf8_lossy(&list_out.stdout);
    assert!(list_txt.contains("Gemini 3.5 Flash lite"));
    assert!(list_txt.contains("Gemini 3.8 Flash"));
    assert!(list_txt.contains("Gemini 4 Hydrogen"));

    // Switch to Gemini 4 Hydrogen (5 RPM, thinking_level=low)
    let sw_out = ws
        .cmd(&server.base_url)
        .args(["/model", "3"])
        .output()
        .unwrap();
    assert!(sw_out.status.success());

    for i in 0..5 {
        let r = ws
            .cmd(&server.base_url)
            .arg(format!("noop {i}"))
            .output()
            .unwrap();
        assert!(r.status.success(), "call {i} failed");
    }

    // 6th call within 60s must be blocked by persistent rate limiter before hitting server
    let sixth = ws.cmd(&server.base_url).arg("noop 5").output().unwrap();
    assert!(!sixth.status.success());
    assert!(String::from_utf8_lossy(&sixth.stderr).contains("Rate limit reached"));

    let reqs = server.requests();
    assert_eq!(reqs.len(), 5);
    assert_eq!(reqs[0]["model"], "gemini-4-hydrogen");
    assert_eq!(reqs[0]["generation_config"]["thinking_level"], "low");
}

#[test]
fn test_interactive_mode_logo_and_slash_commands() {
    let ws = TempWorkspace::new("repl");
    let server = MockGeminiServer::start(vec![]);

    let mut child = ws
        .cmd(&server.base_url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"/status\n/memory\n/help\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("terminOS // Secure Low-RAM Linux Terminal Agent"));
    assert!(stdout.contains("test...5678"));
    assert!(stdout.contains("gemini-3.5-flash-lite"));
    assert!(stdout.contains("/access"));
}

#[test]
fn test_access_command_and_autopilot_mode() {
    let ws = TempWorkspace::new("access");
    let victim = ws.cwd.join("auto_victim");
    fs::create_dir_all(&victim).unwrap();
    fs::write(victim.join("tmp.txt"), "x").unwrap();

    let server = MockGeminiServer::start(vec![
        make_interaction_resp(&["rm -rf ./auto_victim"], 100),
        make_interaction_resp(&["mkdir -p restored_check"], 100),
    ]);

    // List /access options
    let list_out = ws
        .cmd(&server.base_url)
        .arg("/access")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(list_out.status.success());
    let list_txt = String::from_utf8_lossy(&list_out.stdout);
    assert!(list_txt.contains("Ask (Y/N)"));
    assert!(list_txt.contains("Auto Pilot"));

    // Switch to Auto Pilot (2)
    let sw_auto = ws
        .cmd(&server.base_url)
        .args(["/access", "2"])
        .output()
        .unwrap();
    assert!(sw_auto.status.success());
    assert!(String::from_utf8_lossy(&sw_auto.stdout).contains("Auto Pilot"));

    // High-risk command runs without [y/N] prompt in Auto Pilot
    let auto_run = ws
        .cmd(&server.base_url)
        .arg("remove auto_victim")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        auto_run.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&auto_run.stderr)
    );
    assert!(!victim.exists());

    // Switch back to Ask (Y/N) (1) via single-arg quoted slash form
    let sw_ask = ws.cmd(&server.base_url).arg("/access 1").output().unwrap();
    assert!(sw_ask.status.success());
    assert!(String::from_utf8_lossy(&sw_ask.stdout).contains("Ask (Y/N)"));
}

#[test]
fn test_special_chars_git_autofix_and_colors() {
    let ws = TempWorkspace::new("git_special");
    fs::write(ws.cwd.join("hello.txt"), "hello world\n").unwrap();

    let server = MockGeminiServer::start(vec![
        // First plan fails because git repo does not exist yet
        make_interaction_resp(
            &["git add .", "git commit -m \"Initial commit\""],
            140,
        ),
        // Auto-fix initializes git, configures local author, adds and commits
        make_interaction_resp(
            &[
                "git init && git config user.name Test && git config user.email test@example.com && git add . && git commit -m \"Initial commit\"",
            ],
            180,
        ),
        // Next command tests special characters prompt & ANSI color output (without NO_COLOR)
        make_interaction_resp(&["git status --short"], 110),
    ]);

    let out = ws
        .cmd(&server.base_url)
        .arg("please commit hello.txt using git fine?? * '$HOME'")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(ws.cwd.join(".git").is_dir());

    // Verify fix prompt included REMAINING_UNEXECUTED_CMDS and snapshot included git= & tools=[
    let reqs = server.requests();
    assert_eq!(reqs.len(), 2);
    assert!(reqs[0]["input"].as_str().unwrap().contains("git=no"));
    assert!(reqs[0]["input"].as_str().unwrap().contains("tools=["));
    assert!(reqs[1]["input"]
        .as_str()
        .unwrap()
        .contains("REMAINING_UNEXECUTED_CMDS:"));

    // Verify ANSI colors are emitted when NO_COLOR is unset
    let mut color_cmd = Command::new(env!("CARGO_BIN_EXE_terminos-core"));
    color_cmd
        .current_dir(&ws.cwd)
        .env("HOME", &ws.home)
        .env("XDG_CONFIG_HOME", &ws.config)
        .env("XDG_DATA_HOME", &ws.data)
        .env_remove("NO_COLOR")
        .env("TERMINOS_GEMINI_API_KEY", "test-key-12345678")
        .env("TERMINOS_API_BASE_URL", &server.base_url)
        .env("TERMINOS_NO_RATE_WAIT", "1")
        .arg("check git status??");
    let colored = color_cmd.output().unwrap();
    assert!(colored.status.success());
    let colored_stdout = String::from_utf8_lossy(&colored.stdout);
    assert!(
        colored_stdout.contains("\x1b["),
        "expected ANSI color codes in stdout: {colored_stdout:?}"
    );
}

#[test]
fn test_terminal_session_log_is_injected_and_redacted() {
    let ws = TempWorkspace::new("session_ctx");
    let log_file = ws.root.join("session.log");
    fs::write(
        &log_file,
        "$ bun run build\nerror: Cannot find module './App.jsx'\nGEMINI_API_KEY=AIzaSySecretValue9999999\n",
    )
    .unwrap();

    let server = MockGeminiServer::start(vec![make_interaction_resp(&["ls -la"], 110)]);
    let out = ws
        .cmd(&server.base_url)
        .env("TERMINOS_SESSION_LOG", &log_file)
        .arg("fix the error I just got")
        .output()
        .unwrap();
    assert!(out.status.success());

    let reqs = server.requests();
    assert_eq!(reqs.len(), 1);
    let inp = reqs[0]["input"].as_str().unwrap();
    assert!(inp.contains("TERMINAL_SESSION:"));
    assert!(inp.contains("Cannot find module './App.jsx'"));
    assert!(!inp.contains("AIzaSySecretValue9999999"));
}

#[test]
fn test_direct_shell_skips_gemini_and_reply_prints_in_blue() {
    let ws = TempWorkspace::new("direct_and_blue");
    fs::write(ws.cwd.join("sample.txt"), "hello\n").unwrap();

    // Server expects ONLY 2 requests: 1) conversational "hi", 2) follow-up "what did ls show?"
    // The direct `ls` and `pwd` commands inside interactive mode must NOT call Gemini!
    let server = MockGeminiServer::start(vec![
        json!({
            "id": "int_hi",
            "status": "completed",
            "steps": [{
                "type": "model_output",
                "content": [{"type": "text", "text": "{\"reply\":\"Hello! Doing great.\",\"commands\":[]}"}]
            }],
            "usage": { "total_tokens": 90 }
        }),
        json!({
            "id": "int_followup",
            "status": "completed",
            "steps": [{
                "type": "model_output",
                "content": [{"type": "text", "text": "{\"reply\":\"It showed sample.txt.\",\"commands\":[]}"}]
            }],
            "usage": { "total_tokens": 110 }
        }),
    ]);

    let mut child = Command::new(env!("CARGO_BIN_EXE_terminos-core"))
        .current_dir(&ws.cwd)
        .env("HOME", &ws.home)
        .env("XDG_CONFIG_HOME", &ws.config)
        .env("XDG_DATA_HOME", &ws.data)
        .env_remove("NO_COLOR")
        .env("TERMINOS_GEMINI_API_KEY", "test-key-12345678")
        .env("TERMINOS_API_BASE_URL", &server.base_url)
        .env("TERMINOS_NO_RATE_WAIT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"pwd\nls\nhi\nwhat did ls show?\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());

    let stdout = String::from_utf8_lossy(&out.stdout);
    // Conversational reply is rendered via the Markdown terminal formatter without any `echo "..."` command
    assert!(stdout.contains("\x1b[38;5;252mHello! Doing great.\x1b[0m"));
    assert!(!stdout.contains("echo \"Hello"));
    assert!(stdout.contains("sample.txt"));

    // Only "hi" and "what did ls show?" hit Gemini; `pwd` and `ls` ran directly
    let reqs = server.requests();
    assert_eq!(reqs.len(), 2);
    let second_inp = reqs[1]["input"].as_str().unwrap();
    assert!(second_inp.contains("TERMINAL_SESSION:"));
    assert!(second_inp.contains("sample.txt"));

    // /clear must keep stored memory; /clear-memory must wipe it
    let clear_screen = ws.cmd(&server.base_url).arg("/clear").output().unwrap();
    assert!(clear_screen.status.success());
    let mem_after_clear = ws.cmd(&server.base_url).arg("/memory").output().unwrap();
    assert!(String::from_utf8_lossy(&mem_after_clear.stdout).contains("reply"));

    let clear_mem = ws
        .cmd(&server.base_url)
        .arg("/clear-memory")
        .output()
        .unwrap();
    assert!(clear_mem.status.success());
    let mem_after_wipe = ws.cmd(&server.base_url).arg("/memory").output().unwrap();
    assert!(String::from_utf8_lossy(&mem_after_wipe.stdout).contains("no memory chunks"));
}
