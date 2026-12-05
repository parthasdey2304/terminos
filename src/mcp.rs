use crate::config::{config_dir, ensure_private_dir, home_dir};
use crate::context::redact_secrets;
use crate::tools::truncate_chars;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct McpServerConfig {
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default, alias = "serverUrl")]
    pub url: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub disabled: bool,
}

impl McpServerConfig {
    pub fn transport_label(&self) -> &'static str {
        if self
            .url
            .as_deref()
            .map(|u| !u.trim().is_empty())
            .unwrap_or(false)
        {
            "http"
        } else {
            "stdio"
        }
    }

    pub fn target_summary(&self) -> String {
        if let Some(ref u) = self.url {
            if !u.trim().is_empty() {
                return u.clone();
            }
        }
        let cmd = self.command.as_deref().unwrap_or("(unset)");
        if self.args.is_empty() {
            cmd.to_string()
        } else {
            format!("{cmd} {}", self.args.join(" "))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct McpFileFormat {
    #[serde(default, rename = "mcpServers")]
    mcp_servers: BTreeMap<String, McpServerConfig>,
}

#[derive(Debug, Clone)]
pub struct DiscoveredMcpServer {
    pub name: String,
    pub source: String,
    pub config: McpServerConfig,
}

#[derive(Debug, Clone)]
pub struct McpToolInfo {
    pub name: String,
    pub description: String,
    #[allow(dead_code)]
    pub input_schema: Value,
}

pub fn terminos_mcp_path() -> PathBuf {
    config_dir().join("mcp.json")
}

fn read_mcp_file(path: &Path) -> BTreeMap<String, McpServerConfig> {
    let Ok(raw) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    serde_json::from_str::<McpFileFormat>(&raw)
        .map(|f| f.mcp_servers)
        .unwrap_or_default()
}

fn write_terminos_mcp_file(servers: &BTreeMap<String, McpServerConfig>) -> io::Result<()> {
    let dir = config_dir();
    ensure_private_dir(&dir)?;
    let path = terminos_mcp_path();
    let payload = McpFileFormat {
        mcp_servers: servers.clone(),
    };
    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&path, format!("{json}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn load_all_mcp_servers(cwd: &Path) -> Vec<DiscoveredMcpServer> {
    let mut merged: BTreeMap<String, DiscoveredMcpServer> = BTreeMap::new();

    let gemini_mcp = home_dir()
        .join(".gemini")
        .join("config")
        .join("mcp_config.json");
    for (name, cfg) in read_mcp_file(&gemini_mcp) {
        merged.insert(
            name.clone(),
            DiscoveredMcpServer {
                name,
                source: "gemini".to_string(),
                config: cfg,
            },
        );
    }

    for (name, cfg) in read_mcp_file(&terminos_mcp_path()) {
        merged.insert(
            name.clone(),
            DiscoveredMcpServer {
                name,
                source: "terminos".to_string(),
                config: cfg,
            },
        );
    }

    let project_mcp = cwd.join(".mcp.json");
    for (name, cfg) in read_mcp_file(&project_mcp) {
        merged.insert(
            name.clone(),
            DiscoveredMcpServer {
                name,
                source: "project".to_string(),
                config: cfg,
            },
        );
    }

    merged.into_values().collect()
}

pub fn add_mcp_server(name: &str, target: &str, extra_args: &[String]) -> Result<String, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("MCP server name cannot be empty.".to_string());
    }
    let mut servers = read_mcp_file(&terminos_mcp_path());
    let cfg = if target.starts_with("http://") || target.starts_with("https://") {
        McpServerConfig {
            command: None,
            args: Vec::new(),
            env: BTreeMap::new(),
            url: Some(target.trim().to_string()),
            headers: BTreeMap::new(),
            disabled: false,
        }
    } else {
        McpServerConfig {
            command: Some(target.trim().to_string()),
            args: extra_args.to_vec(),
            env: BTreeMap::new(),
            url: None,
            headers: BTreeMap::new(),
            disabled: false,
        }
    };
    let transport = cfg.transport_label();
    servers.insert(clean_name.to_string(), cfg);
    write_terminos_mcp_file(&servers).map_err(|e| format!("Failed saving mcp.json: {e}"))?;
    Ok(format!(
        "Added {transport} MCP server '{clean_name}' to {}",
        terminos_mcp_path().display()
    ))
}

pub fn toggle_mcp_server(name: &str, enabled: bool) -> Result<String, String> {
    let mut servers = read_mcp_file(&terminos_mcp_path());
    let Some(entry) = servers.get_mut(name.trim()) else {
        return Err(format!(
            "Server '{name}' is not in {}. Only user-managed servers in mcp.json can be toggled directly.",
            terminos_mcp_path().display()
        ));
    };
    entry.disabled = !enabled;
    write_terminos_mcp_file(&servers).map_err(|e| format!("Failed updating mcp.json: {e}"))?;
    Ok(format!(
        "MCP server '{name}' is now {}.",
        if enabled { "enabled" } else { "disabled" }
    ))
}

pub fn remove_mcp_server(name: &str) -> Result<String, String> {
    let mut servers = read_mcp_file(&terminos_mcp_path());
    if servers.remove(name.trim()).is_none() {
        return Err(format!(
            "Server '{name}' not found in {}",
            terminos_mcp_path().display()
        ));
    }
    write_terminos_mcp_file(&servers).map_err(|e| format!("Failed saving mcp.json: {e}"))?;
    Ok(format!("Removed MCP server '{name}'."))
}

pub fn list_mcp_tools(cfg: &McpServerConfig) -> Result<Vec<McpToolInfo>, String> {
    if cfg.disabled {
        return Err("MCP server is disabled.".to_string());
    }
    if let Some(ref url) = cfg.url {
        return list_http_mcp_tools(url, &cfg.headers);
    }
    list_stdio_mcp_tools(cfg)
}

pub fn call_mcp_tool(
    cfg: &McpServerConfig,
    tool_name: &str,
    arguments: &Value,
) -> Result<String, String> {
    if cfg.disabled {
        return Err("MCP server is disabled.".to_string());
    }
    if let Some(ref url) = cfg.url {
        return call_http_mcp_tool(url, &cfg.headers, tool_name, arguments);
    }
    call_stdio_mcp_tool(cfg, tool_name, arguments)
}

fn spawn_and_init_stdio(
    cfg: &McpServerConfig,
) -> Result<
    (
        std::process::Child,
        std::process::ChildStdin,
        BufReader<std::process::ChildStdout>,
    ),
    String,
> {
    let cmd_bin = cfg
        .command
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "MCP stdio server missing 'command'".to_string())?;

    let mut cmd = Command::new(cmd_bin);
    cmd.args(&cfg.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (k, v) in &cfg.env {
        cmd.env(k, v);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed spawning MCP server '{cmd_bin}': {e}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open MCP stdin".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to open MCP stdout".to_string())?;
    let mut reader = BufReader::new(stdout);

    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "terminos", "version": env!("CARGO_PKG_VERSION") }
        }
    });
    send_rpc_line(&mut stdin, &init_req)?;
    let _ = read_rpc_response(&mut reader, 1)?;

    let initialized_notif = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    send_rpc_line(&mut stdin, &initialized_notif)?;
    Ok((child, stdin, reader))
}

fn send_rpc_line(stdin: &mut impl Write, val: &Value) -> Result<(), String> {
    let line = format!("{}\n", val);
    stdin
        .write_all(line.as_bytes())
        .and_then(|_| stdin.flush())
        .map_err(|e| format!("Failed writing JSON-RPC to MCP stdin: {e}"))
}

fn read_rpc_response(reader: &mut impl BufRead, expected_id: u64) -> Result<Value, String> {
    let mut line = String::new();
    for _ in 0..64 {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("Failed reading MCP stdout: {e}"))?;
        if n == 0 {
            return Err("MCP server closed stdout unexpectedly.".to_string());
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if val.get("id").and_then(|v| v.as_u64()) == Some(expected_id) {
            if let Some(err) = val.get("error") {
                return Err(format!("MCP error: {err}"));
            }
            return Ok(val.get("result").cloned().unwrap_or(Value::Null));
        }
    }
    Err("Timed out waiting for matching JSON-RPC response id.".to_string())
}

fn list_stdio_mcp_tools(cfg: &McpServerConfig) -> Result<Vec<McpToolInfo>, String> {
    let (mut child, mut stdin, mut reader) = spawn_and_init_stdio(cfg)?;
    let req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {}
    });
    let res = send_rpc_line(&mut stdin, &req).and_then(|_| read_rpc_response(&mut reader, 2));
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    let result = res?;
    Ok(parse_mcp_tools_result(&result))
}

fn call_stdio_mcp_tool(
    cfg: &McpServerConfig,
    tool_name: &str,
    arguments: &Value,
) -> Result<String, String> {
    let (mut child, mut stdin, mut reader) = spawn_and_init_stdio(cfg)?;
    let req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    });
    let res = send_rpc_line(&mut stdin, &req).and_then(|_| read_rpc_response(&mut reader, 2));
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    let result = res?;
    Ok(extract_mcp_call_text(&result))
}

fn post_http_rpc(
    url: &str,
    headers: &BTreeMap<String, String>,
    body: &Value,
) -> Result<Value, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(30))
        .build();
    let mut req = agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json, text/event-stream");
    for (k, v) in headers {
        req = req.set(k, v);
    }
    let resp = req
        .send_json(body.clone())
        .map_err(|e| format!("MCP HTTP error: {e}"))?;
    let val = resp
        .into_json::<Value>()
        .map_err(|e| format!("Invalid MCP HTTP JSON: {e}"))?;
    if let Some(err) = val.get("error") {
        return Err(format!("MCP error: {err}"));
    }
    Ok(val.get("result").cloned().unwrap_or(Value::Null))
}

fn list_http_mcp_tools(
    url: &str,
    headers: &BTreeMap<String, String>,
) -> Result<Vec<McpToolInfo>, String> {
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {}
    });
    let res = post_http_rpc(url, headers, &req)?;
    Ok(parse_mcp_tools_result(&res))
}

fn call_http_mcp_tool(
    url: &str,
    headers: &BTreeMap<String, String>,
    tool_name: &str,
    arguments: &Value,
) -> Result<String, String> {
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": arguments
        }
    });
    let res = post_http_rpc(url, headers, &req)?;
    Ok(extract_mcp_call_text(&res))
}

pub fn parse_mcp_tools_result(result: &Value) -> Vec<McpToolInfo> {
    let mut out = Vec::new();
    if let Some(arr) = result.get("tools").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                let desc = item
                    .get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string();
                let schema = item
                    .get("inputSchema")
                    .cloned()
                    .unwrap_or_else(|| json!({ "type": "object", "properties": {} }));
                out.push(McpToolInfo {
                    name: name.to_string(),
                    description: desc,
                    input_schema: schema,
                });
            }
        }
    }
    out
}

pub fn extract_mcp_call_text(result: &Value) -> String {
    if let Some(arr) = result.get("content").and_then(|v| v.as_array()) {
        let mut parts = Vec::new();
        for item in arr {
            if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                parts.push(t.to_string());
            } else {
                parts.push(item.to_string());
            }
        }
        return truncate_chars(&redact_secrets(&parts.join("\n")), 8192);
    }
    truncate_chars(&redact_secrets(&result.to_string()), 8192)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mcp_tools_list_and_call_content() {
        let tools_res = json!({
            "tools": [
                {
                    "name": "list_tables",
                    "description": "List SQL tables",
                    "inputSchema": { "type": "object", "properties": {} }
                }
            ]
        });
        let tools = parse_mcp_tools_result(&tools_res);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "list_tables");

        let call_res = json!({
            "content": [
                { "type": "text", "text": "users, orders" }
            ]
        });
        assert_eq!(extract_mcp_call_text(&call_res), "users, orders");
    }

    #[test]
    fn parses_mcp_file_format_with_stdio_and_http() {
        let raw = r#"{
            "mcpServers": {
                "github": { "command": "npx", "args": ["-y", "@modelcontextprotocol/server-github"] },
                "supabase": { "url": "https://mcp.supabase.com/mcp" }
            }
        }"#;
        let parsed: McpFileFormat = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.mcp_servers.len(), 2);
        assert_eq!(parsed.mcp_servers["github"].transport_label(), "stdio");
        assert_eq!(parsed.mcp_servers["supabase"].transport_label(), "http");
    }
}
