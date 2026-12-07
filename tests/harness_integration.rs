use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

struct HarnessWorkspace {
    root: PathBuf,
    home: PathBuf,
    config: PathBuf,
    data: PathBuf,
    cwd: PathBuf,
}

impl HarnessWorkspace {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("terminos_harness_{name}_{nanos}"));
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

    fn cmd(&self) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_terminos-core"));
        c.current_dir(&self.cwd)
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("APPDATA", &self.config)
            .env("XDG_DATA_HOME", &self.data)
            .env("LOCALAPPDATA", &self.data)
            .env("NO_COLOR", "1")
            .env("TERMINOS_NO_RATE_WAIT", "1");
        c
    }
}

impl Drop for HarnessWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct MockAgentServer {
    base_url: String,
    received: Arc<Mutex<Vec<Value>>>,
    stop: Arc<Mutex<bool>>,
}

impl MockAgentServer {
    fn start(responses: Vec<Value>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();

        let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
        let received = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(Mutex::new(false));
        let q = Arc::clone(&queue);
        let r = Arc::clone(&received);
        let s = Arc::clone(&stop);

        thread::spawn(move || {
            while !*s.lock().unwrap() {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let body = read_http(&mut stream);
                        if let Ok(v) = serde_json::from_str::<Value>(&body) {
                            r.lock().unwrap().push(v);
                        }
                        let resp = q
                            .lock()
                            .unwrap()
                            .pop_front()
                            .unwrap_or_else(|| json!({ "choices": [{ "finish_reason": "stop", "message": { "content": "done" } }] }));
                        let text = resp.to_string();
                        let http = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            text.len(),
                            text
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
            received,
            stop,
        }
    }
}

impl Drop for MockAgentServer {
    fn drop(&mut self) {
        *self.stop.lock().unwrap() = true;
    }
}

fn read_http(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut content_len: Option<usize> = None;
    let mut hdr_end: Option<usize> = None;
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if hdr_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4)
                    {
                        hdr_end = Some(pos);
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
                if let (Some(h), Some(c)) = (hdr_end, content_len) {
                    if buf.len() >= h + c {
                        return String::from_utf8_lossy(&buf[h..h + c]).into_owned();
                    }
                }
            }
            Err(_) => break,
        }
    }
    String::new()
}

#[test]
fn test_ui_modes_connect_custom_model_and_agent_tool_loop() {
    let ws = HarnessWorkspace::new("full_loop");
    fs::write(ws.cwd.join("README.md"), "# Test App\n").unwrap();

    // 1. Switch UI modes & scaffold custom JSON template
    let ui_tpl = ws.cmd().args(["/ui", "template mytheme"]).output().unwrap();
    assert!(ui_tpl.status.success());
    assert!(String::from_utf8_lossy(&ui_tpl.stdout).contains("mytheme.json"));

    let ui_custom = ws.cmd().args(["/ui", "custom mytheme"]).output().unwrap();
    assert!(ui_custom.status.success());

    let ui_split = ws.cmd().args(["/ui", "split"]).output().unwrap();
    assert!(ui_split.status.success());
    assert!(String::from_utf8_lossy(&ui_split.stdout).contains("Split Pane"));

    // 2. Connect API key & add custom OpenAI-compatible model pointing at mock server
    let server = MockAgentServer::start(vec![
        json!({
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "content": null,
                    "tool_calls": [
                        {
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "todo_write",
                                "arguments": "{\"items\":[{\"title\":\"Inspect README\",\"status\":\"getting_info\"},{\"title\":\"Verify security\",\"status\":\"security_check\"}]}"
                            }
                        },
                        {
                            "id": "call_2",
                            "type": "function",
                            "function": {
                                "name": "read_file",
                                "arguments": "{\"path\":\"README.md\"}"
                            }
                        }
                    ]
                }
            }],
            "usage": { "total_tokens": 180 }
        }),
        json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {
                    "content": "README.md contains `# Test App`."
                }
            }],
            "usage": { "total_tokens": 90 }
        }),
    ]);

    let conn = ws
        .cmd()
        .args(["/connect", "custom_ai test-secret-key-9999"])
        .output()
        .unwrap();
    assert!(conn.status.success());
    assert!(String::from_utf8_lossy(&conn.stdout).contains("test...9999"));

    let add_m = ws
        .cmd()
        .args([
            "/model",
            &format!("add custom_ai my-model {}", server.base_url),
        ])
        .output()
        .unwrap();
    assert!(add_m.status.success());

    let agent_out = ws
        .cmd()
        .arg("inspect README.md and summarize")
        .output()
        .unwrap();
    assert!(agent_out.status.success());
    let stdout = String::from_utf8_lossy(&agent_out.stdout);
    assert!(stdout.contains("{getting info}"));
    assert!(stdout.contains("{security check}"));
    assert!(stdout.contains("README.md contains") && stdout.contains("# Test App"));
    assert!(!stdout.contains("`# Test App`"));
    assert_eq!(server.received.lock().unwrap().len(), 2);
}

#[test]
fn test_ecc_discovery_mcp_security_scan_and_eval_commands() {
    let ws = HarnessWorkspace::new("ecc_sec_eval");
    let skill_dir = ws.cwd.join(".agents").join("skills").join("demo-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: demo-skill\ndescription: Demo ECC skill for testing\n---\n\n# Demo\n",
    )
    .unwrap();
    fs::write(
        ws.cwd.join("main.rs"),
        "fn main() { println!(\"safe\"); }\n",
    )
    .unwrap();

    let sk = ws.cmd().args(["/skill", "list"]).output().unwrap();
    assert!(sk.status.success());
    assert!(String::from_utf8_lossy(&sk.stdout).contains("demo-skill"));

    let sec = ws.cmd().arg("/security-scan").output().unwrap();
    assert!(sec.status.success());
    assert!(String::from_utf8_lossy(&sec.stdout).contains("[PASS]"));

    let ev_init = ws.cmd().args(["/eval", "init smoke"]).output().unwrap();
    assert!(ev_init.status.success());
    let ev_run = ws.cmd().args(["/eval", "run smoke"]).output().unwrap();
    assert!(ev_run.status.success());
    let ev_out = String::from_utf8_lossy(&ev_run.stdout);
    assert!(ev_out.contains("pass@1: 100%"));
    assert!(ev_out.contains("pass^k: 100%"));

    let mcp_add = ws
        .cmd()
        .args(["/mcp", "add docs https://example.com/mcp"])
        .output()
        .unwrap();
    assert!(mcp_add.status.success());
    let mcp_list = ws.cmd().args(["/mcp", "list"]).output().unwrap();
    assert!(String::from_utf8_lossy(&mcp_list.stdout).contains("docs"));
}

#[test]
fn test_system_design_workflow_asks_and_generates_design_with_security_scan_and_graph() {
    let ws = HarnessWorkspace::new("sys_design");
    fs::write(ws.cwd.join("main.rs"), "fn main() { println!(\"ok\"); }\n").unwrap();

    // 1. Without an idea in non-TTY, it asks what we are planning to build
    let ask_out = ws.cmd().arg("/system-design").output().unwrap();
    assert!(ask_out.status.success());
    let ask_txt = String::from_utf8_lossy(&ask_out.stdout);
    assert!(ask_txt.contains("What are you planning to build?"));

    // 2. With an idea + mock LLM, it runs /security-scan, uses security_scan & save_system_design, and outputs Fundamentals Graph
    let server = MockAgentServer::start(vec![
        json!({
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "content": null,
                    "tool_calls": [
                        {
                            "id": "call_sec",
                            "type": "function",
                            "function": {
                                "name": "security_scan",
                                "arguments": "{}"
                            }
                        },
                        {
                            "id": "call_save",
                            "type": "function",
                            "function": {
                                "name": "save_system_design",
                                "arguments": "{\"filename\":\"SYSTEM_DESIGN.md\",\"content\":\"# System Design\\n\\n## System Design Fundamentals Graph\\n```mermaid\\nflowchart LR\\n  Rust[Low-RAM Rust Core] --> Cost[Saves VPS RAM & Cost]\\n```\\n\"}"
                            }
                        }
                    ]
                }
            }],
            "usage": { "total_tokens": 210 }
        }),
        json!({
            "choices": [{
                "finish_reason": "stop",
                "message": {
                    "content": "System Design & Fundamentals Graph saved to docs/SYSTEM_DESIGN.md."
                }
            }],
            "usage": { "total_tokens": 80 }
        }),
    ]);

    assert!(ws
        .cmd()
        .args(["/connect", "custom_ai test-key-1234"])
        .output()
        .unwrap()
        .status
        .success());
    assert!(ws
        .cmd()
        .args([
            "/model",
            &format!("add custom_ai sd-model {}", server.base_url)
        ])
        .output()
        .unwrap()
        .status
        .success());

    let sd_out = ws
        .cmd()
        .args(["/system-design", "Low-RAM URL shortener on a 512MB VPS"])
        .output()
        .unwrap();
    assert!(sd_out.status.success());
    let sd_txt = String::from_utf8_lossy(&sd_out.stdout);
    assert!(sd_txt.contains("Zero-Skip Security Audit (/security-scan)"));
    assert!(sd_txt.contains("SYSTEM_DESIGN.md"));
    assert!(ws.cwd.join("docs").join("SYSTEM_DESIGN.md").is_file());
    let saved = fs::read_to_string(ws.cwd.join("docs").join("SYSTEM_DESIGN.md")).unwrap();
    assert!(saved.contains("System Design Fundamentals Graph"));
}

#[test]
fn test_settings_command_lists_and_updates_preferences() {
    let ws = HarnessWorkspace::new("settings");

    let list_out = ws.cmd().arg("/settings").output().unwrap();
    assert!(list_out.status.success());
    let list_txt = String::from_utf8_lossy(&list_out.stdout);
    assert!(list_txt.contains("terminOS Settings:"));
    assert!(list_txt.contains("UI Layout"));
    assert!(list_txt.contains("Agent Mode"));

    let mode_out = ws
        .cmd()
        .args(["/settings", "mode system-design"])
        .output()
        .unwrap();
    assert!(mode_out.status.success());
    assert!(String::from_utf8_lossy(&mode_out.stdout).contains("SYSTEM DESIGN"));

    let contrast_out = ws.cmd().args(["/settings", "contrast"]).output().unwrap();
    assert!(contrast_out.status.success());
    assert!(String::from_utf8_lossy(&contrast_out.stdout).contains("ON"));
}

#[test]
fn test_stock_terminos_ui_sessions_stats_and_themes() {
    let ws = HarnessWorkspace::new("stock_ui");

    // Default /ui shows Stock: Terminos first
    let ui_out = ws.cmd().arg("/ui").output().unwrap();
    assert!(ui_out.status.success());
    let ui_txt = String::from_utf8_lossy(&ui_out.stdout);
    assert!(ui_txt.contains("Stock: Terminos (terminos)"));

    // /themes switches surface cleanly
    let th_out = ws
        .cmd()
        .args(["/themes", "stock-transparent"])
        .output()
        .unwrap();
    assert!(th_out.status.success());
    assert!(String::from_utf8_lossy(&th_out.stdout).contains("100% transparent"));

    // /init scaffolds AGENTS.md
    let init_out = ws.cmd().arg("/init").output().unwrap();
    assert!(init_out.status.success());
    assert!(ws.cwd.join("AGENTS.md").is_file());

    // OpenCode CLI subcommands: stats, models, session list, --completions
    let stats_out = ws.cmd().arg("stats").output().unwrap();
    assert!(stats_out.status.success());
    let stats_txt = String::from_utf8_lossy(&stats_out.stdout);
    assert!(stats_txt.contains("terminOS Telemetry & Usage Stats:"));
    assert!(stats_txt.contains("Process Memory"));

    let models_out = ws.cmd().arg("models").output().unwrap();
    assert!(models_out.status.success());
    assert!(String::from_utf8_lossy(&models_out.stdout).contains("Gemini 3.5 Flash lite"));

    let sess_out = ws.cmd().args(["session", "list"]).output().unwrap();
    assert!(sess_out.status.success());
    assert!(String::from_utf8_lossy(&sess_out.stdout).contains("Saved Sessions"));

    let comp_out = ws.cmd().args(["--completions", "bash"]).output().unwrap();
    assert!(comp_out.status.success());
    assert!(String::from_utf8_lossy(&comp_out.stdout).contains("complete -F _terminos_completions"));
}
