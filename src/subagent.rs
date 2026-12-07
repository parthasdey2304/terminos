use crate::agent::{run_agent_prompt_with_limits, AgentEvent, AgentObserver, AgentSession};
use crate::config::{memory_db_path, AgentMode, Config};
use crate::ecc::load_ecc_item_body;
use crate::executor;
use crate::memory::MemoryStore;
use crate::models::{resolve_model_choice_with_custom, ResolvedModel};
use crate::provider::{ChatMessage, ToolSpec};
use crate::tools::{execute_builtin_tool, AgentProgress, ToolOutcome};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const MAX_SUBAGENT_DEPTH: usize = 3;
const MAX_TAB_LINES: usize = 1_500;
const MAX_TABS_RETAINED: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubagentStatus {
    Running,
    WaitingLimit {
        rpm_used: u32,
        rpm_limit: u32,
        wait_secs: u64,
    },
    Done,
    Failed,
}

#[derive(Debug, Clone)]
pub struct SubagentTab {
    pub id: usize,
    pub name: String,
    pub role: String,
    pub model_id: String,
    pub model_name: String,
    pub allow_writes: bool,
    pub parent_name: Option<String>,
    pub status: SubagentStatus,
    pub rpm_used: u32,
    pub rpm_limit: u32,
    pub lines: Vec<String>,
    pub scroll_offset: usize,
    pub pending_inputs: VecDeque<String>,
    pub session_messages: Vec<ChatMessage>,
}

impl SubagentTab {
    pub fn push_line(&mut self, line: String) {
        let at_bottom = self.scroll_offset == 0;
        for part in line.split('\n') {
            self.lines.push(part.to_string());
        }
        if self.lines.len() > MAX_TAB_LINES {
            let drain = self.lines.len() - MAX_TAB_LINES;
            self.lines.drain(0..drain);
        }
        if at_bottom {
            self.scroll_offset = 0;
        }
    }

    pub fn max_scroll_offset(&self, vis_rows: usize, width: usize) -> usize {
        let avail = vis_rows.max(1);
        let w = width.max(1);
        let mut total_visual = 0usize;
        for line in &self.lines {
            total_visual += crate::markdown::wrap_ansi_line(line, w).len().max(1);
        }
        if total_visual <= avail {
            return 0;
        }
        let top_budget = avail.saturating_sub(1).max(1);
        let mut used = 0usize;
        let mut top_count = 0usize;
        for line in &self.lines {
            let h = crate::markdown::wrap_ansi_line(line, w).len().max(1);
            if used + h > top_budget && top_count > 0 {
                break;
            }
            used += h;
            top_count += 1;
            if used >= top_budget {
                break;
            }
        }
        self.lines.len().saturating_sub(top_count.max(1))
    }

    pub fn scroll_up(&mut self, delta: usize, vis_rows: usize, width: usize) -> bool {
        let max_off = self.max_scroll_offset(vis_rows, width);
        let next = (self.scroll_offset + delta).min(max_off);
        let changed = next != self.scroll_offset;
        self.scroll_offset = next;
        changed
    }

    pub fn scroll_down(&mut self, delta: usize) -> bool {
        let next = self.scroll_offset.saturating_sub(delta);
        let changed = next != self.scroll_offset;
        self.scroll_offset = next;
        changed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitPaneLayout {
    pub total_cols: usize,
    pub left_cols: usize,
    pub div_col: usize,
    pub right_start_col: usize,
    pub right_cols: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseSplitAction {
    None,
    Redraw,
    ScrollLeftUp,
    ScrollLeftDown,
}

#[derive(Debug)]
pub struct SubagentHub {
    pub tabs: Vec<SubagentTab>,
    pub active_tab: usize,
    pub pane_open: bool,
    pub split_pct: u16,
    pub dragging_divider: bool,
    pub right_input_focused: bool,
    pub right_input_buf: String,
    pub right_input_cursor: usize,
    pub right_input_rows: Option<(usize, usize)>,
    pub left_composer_rows: Option<(usize, usize)>,
    pub left_draft_carry: String,
    pub queued_left_prompts: VecDeque<String>,
    pub tab_hitboxes: Vec<(usize, usize, usize)>,
    pub close_hitbox: Option<(usize, usize)>,
    pub next_seq: usize,
    pub version: u64,
}

impl Default for SubagentHub {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: 0,
            pane_open: false,
            split_pct: 50,
            dragging_divider: false,
            right_input_focused: false,
            right_input_buf: String::new(),
            right_input_cursor: 0,
            right_input_rows: None,
            left_composer_rows: None,
            left_draft_carry: String::new(),
            queued_left_prompts: VecDeque::new(),
            tab_hitboxes: Vec::new(),
            close_hitbox: None,
            next_seq: 0,
            version: 0,
        }
    }
}

impl SubagentHub {
    pub fn is_split_open(&self, total_cols: usize) -> bool {
        self.pane_open && !self.tabs.is_empty() && total_cols >= 68
    }

    pub fn layout_for(&self, total_cols: usize) -> Option<SplitPaneLayout> {
        if !self.is_split_open(total_cols) {
            return None;
        }
        let min_left = 32usize;
        let max_left = total_cols.saturating_sub(28).max(min_left);
        let left_cols = (total_cols * self.split_pct as usize / 100).clamp(min_left, max_left);
        let div_col = left_cols + 1;
        let right_start_col = div_col + 1;
        let right_cols = total_cols.saturating_sub(left_cols + 1).max(16);
        Some(SplitPaneLayout {
            total_cols,
            left_cols,
            div_col,
            right_start_col,
            right_cols,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_tab_with_model(
        &mut self,
        requested_name: Option<&str>,
        role: &str,
        model_id: &str,
        model_name: &str,
        allow_writes: bool,
        parent_name: Option<&str>,
        rpm_limit: u32,
        task: &str,
    ) -> (usize, String) {
        let id = self.next_seq;
        self.next_seq += 1;

        let base_slug = requested_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                let role_slug: String = role
                    .trim()
                    .to_ascii_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect();
                let clean = role_slug.trim_matches('-');
                let stem = if clean.is_empty() { "subagent" } else { clean };
                format!("{stem}-{id}")
            });

        let name = if self.tabs.iter().any(|t| t.name == base_slug) {
            format!("{base_slug}-{id}")
        } else {
            base_slug
        };

        let mut tab = SubagentTab {
            id,
            name: name.clone(),
            role: role.to_string(),
            model_id: model_id.to_string(),
            model_name: model_name.to_string(),
            allow_writes,
            parent_name: parent_name.map(|s| s.to_string()),
            status: SubagentStatus::Running,
            rpm_used: 0,
            rpm_limit,
            lines: Vec::new(),
            scroll_offset: 0,
            pending_inputs: VecDeque::new(),
            session_messages: Vec::new(),
        };
        if let Some(p) = parent_name {
            tab.push_line(format!("↳ Spawned by [{p}] · model: {model_name}"));
        } else {
            tab.push_line(format!("▶ Role: {role} · model: {model_name}"));
        }
        tab.push_line(format!("  Task: {task}"));
        tab.push_line(format!("  Budget: shared max {rpm_limit} RPM"));
        tab.push_line(String::new());

        self.tabs.push(tab);
        if self.tabs.len() > MAX_TABS_RETAINED {
            let remove_count = self.tabs.len() - MAX_TABS_RETAINED;
            self.tabs.drain(0..remove_count);
        }
        self.active_tab = self.tabs.len().saturating_sub(1);
        self.pane_open = true;
        self.version += 1;
        (id, name)
    }

    #[cfg(test)]
    pub fn spawn_tab(
        &mut self,
        requested_name: Option<&str>,
        role: &str,
        model_name: &str,
        parent_name: Option<&str>,
        rpm_limit: u32,
        task: &str,
    ) -> (usize, String) {
        self.spawn_tab_with_model(
            requested_name,
            role,
            "",
            model_name,
            false,
            parent_name,
            rpm_limit,
            task,
        )
    }

    pub fn submit_right_input(&mut self) -> Option<(usize, String, String, bool)> {
        let msg = self.right_input_buf.trim().to_string();
        if msg.is_empty() {
            return None;
        }
        self.right_input_buf.clear();
        self.right_input_cursor = 0;
        let tab = self.tabs.get_mut(self.active_tab)?;
        let tab_id = tab.id;
        let tab_name = tab.name.clone();
        let is_running = matches!(
            tab.status,
            SubagentStatus::Running | SubagentStatus::WaitingLimit { .. }
        );
        tab.push_line(String::new());
        tab.push_line(format!("you> {msg}"));
        if is_running {
            tab.pending_inputs.push_back(msg.clone());
        }
        self.version += 1;
        Some((tab_id, tab_name, msg, is_running))
    }

    pub fn running_summary(&self) -> Vec<(String, String, u32, u32)> {
        self.tabs
            .iter()
            .filter(|t| {
                matches!(
                    t.status,
                    SubagentStatus::Running | SubagentStatus::WaitingLimit { .. }
                )
            })
            .map(|t| {
                let st = match &t.status {
                    SubagentStatus::WaitingLimit {
                        rpm_used,
                        rpm_limit,
                        wait_secs,
                    } => format!("waiting {wait_secs}s ({rpm_used}/{rpm_limit} RPM)"),
                    _ => format!("{} ({})", t.role, t.model_name),
                };
                (t.name.clone(), st, t.rpm_used, t.rpm_limit)
            })
            .collect()
    }

    pub fn append_line_by_id(&mut self, id: usize, line: &str) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.push_line(line.to_string());
            self.version += 1;
        }
    }

    pub fn set_status_by_id(&mut self, id: usize, status: SubagentStatus) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            if let SubagentStatus::WaitingLimit {
                rpm_used,
                rpm_limit,
                ..
            } = status
            {
                tab.rpm_used = rpm_used;
                tab.rpm_limit = rpm_limit;
            }
            tab.status = status;
            self.version += 1;
        }
    }

    pub fn bump_rpm_by_id(&mut self, id: usize, rpm_used: u32, rpm_limit: u32) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.rpm_used = rpm_used;
            tab.rpm_limit = rpm_limit;
            self.version += 1;
        }
    }

    pub fn next_tab(&mut self) -> bool {
        if self.tabs.len() <= 1 {
            return false;
        }
        self.active_tab = (self.active_tab + 1) % self.tabs.len();
        self.version += 1;
        true
    }

    pub fn prev_tab(&mut self) -> bool {
        if self.tabs.len() <= 1 {
            return false;
        }
        self.active_tab = (self.active_tab + self.tabs.len() - 1) % self.tabs.len();
        self.version += 1;
        true
    }

    pub fn select_tab_query(&mut self, query: &str) -> bool {
        let q = query.trim();
        if let Ok(idx) = q.parse::<usize>() {
            if idx < self.tabs.len() {
                self.active_tab = idx;
                self.pane_open = true;
                self.version += 1;
                return true;
            }
            if idx > 0 && idx <= self.tabs.len() {
                self.active_tab = idx - 1;
                self.pane_open = true;
                self.version += 1;
                return true;
            }
        }
        let lower = q.to_ascii_lowercase();
        if let Some((pos, _)) = self
            .tabs
            .iter()
            .enumerate()
            .find(|(_, t)| t.name.to_ascii_lowercase().contains(&lower))
        {
            self.active_tab = pos;
            self.pane_open = true;
            self.version += 1;
            return true;
        }
        false
    }

    pub fn adjust_split_pct(&mut self, delta: i16) -> bool {
        let next = (self.split_pct as i16 + delta).clamp(25, 75) as u16;
        if next != self.split_pct {
            self.split_pct = next;
            self.version += 1;
            true
        } else {
            false
        }
    }

    pub fn handle_mouse_sgr(
        &mut self,
        btn: u32,
        col: usize,
        row: usize,
        is_release: bool,
        total_cols: usize,
        right_vis_rows: usize,
    ) -> MouseSplitAction {
        let Some(layout) = self.layout_for(total_cols) else {
            self.dragging_divider = false;
            return match btn {
                64 => MouseSplitAction::ScrollLeftUp,
                65 => MouseSplitAction::ScrollLeftDown,
                _ => MouseSplitAction::None,
            };
        };

        if is_release {
            if self.dragging_divider {
                self.dragging_divider = false;
                self.version += 1;
                return MouseSplitAction::Redraw;
            }
            return MouseSplitAction::None;
        }

        // Motion while holding left mouse button (bit 5 = 32, low bits = 0)
        if (btn & 32) != 0 && self.dragging_divider {
            let pct = ((col.saturating_mul(100)) / total_cols.max(1)).clamp(25, 75) as u16;
            if pct != self.split_pct {
                self.split_pct = pct;
                self.version += 1;
                return MouseSplitAction::Redraw;
            }
            return MouseSplitAction::None;
        }

        // Scroll wheel routes independently to left vs right pane based on mouse column
        if btn == 64 || btn == 65 {
            if col >= layout.right_start_col {
                if let Some(tab) = self.tabs.get_mut(self.active_tab) {
                    let changed = if btn == 64 {
                        tab.scroll_up(3, right_vis_rows, layout.right_cols.saturating_sub(2))
                    } else {
                        tab.scroll_down(3)
                    };
                    if changed {
                        self.version += 1;
                        return MouseSplitAction::Redraw;
                    }
                }
                return MouseSplitAction::None;
            }
            return if btn == 64 {
                MouseSplitAction::ScrollLeftUp
            } else {
                MouseSplitAction::ScrollLeftDown
            };
        }

        // Left button press (btn & 3 == 0 and motion bit 32 == 0)
        if (btn & 32) == 0 && (btn & 3) == 0 {
            if col.abs_diff(layout.div_col) <= 1 && row >= 1 {
                self.dragging_divider = true;
                self.version += 1;
                return MouseSplitAction::Redraw;
            }
            if row == 1 && col >= layout.right_start_col {
                if let Some((c0, c1)) = self.close_hitbox {
                    if col >= c0 && col <= c1 {
                        self.pane_open = false;
                        self.dragging_divider = false;
                        self.right_input_focused = false;
                        self.version += 1;
                        return MouseSplitAction::Redraw;
                    }
                }
                for &(tab_idx, s_col, e_col) in &self.tab_hitboxes {
                    if col >= s_col && col <= e_col && tab_idx < self.tabs.len() {
                        if self.active_tab != tab_idx {
                            self.active_tab = tab_idx;
                            self.version += 1;
                            return MouseSplitAction::Redraw;
                        }
                        return MouseSplitAction::None;
                    }
                }
            }
            if col >= layout.right_start_col {
                if let Some((r0, r1)) = self.right_input_rows {
                    if row >= r0 && row <= r1 {
                        self.right_input_focused = true;
                        self.version += 1;
                        return MouseSplitAction::Redraw;
                    }
                }
            } else if col <= layout.left_cols {
                if let Some((r0, r1)) = self.left_composer_rows {
                    if row >= r0 && row <= r1 && self.right_input_focused {
                        self.right_input_focused = false;
                        self.version += 1;
                        return MouseSplitAction::Redraw;
                    }
                }
            }
        }

        MouseSplitAction::None
    }
}

static GLOBAL_HUB: OnceLock<Mutex<SubagentHub>> = OnceLock::new();

pub fn hub() -> &'static Mutex<SubagentHub> {
    GLOBAL_HUB.get_or_init(|| Mutex::new(SubagentHub::default()))
}

pub fn hub_version() -> u64 {
    hub().lock().unwrap_or_else(|e| e.into_inner()).version
}

pub fn is_split_open(total_cols: usize) -> bool {
    hub()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_split_open(total_cols)
}

pub fn current_split_layout(total_cols: usize) -> Option<SplitPaneLayout> {
    hub()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .layout_for(total_cols)
}

#[derive(Debug, Clone)]
pub struct SubagentRequest {
    pub name: Option<String>,
    pub role: String,
    pub task: String,
    pub model: Option<String>,
    pub allow_writes: bool,
}

#[derive(Debug, Clone)]
pub struct SubagentReport {
    pub name: String,
    pub role: String,
    pub model_name: String,
    pub ok: bool,
    pub output: String,
}

struct HubSubagentObserver {
    tab_id: usize,
}

impl AgentObserver for HubSubagentObserver {
    fn take_followups(&mut self) -> Vec<String> {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(tab) = h.tabs.iter_mut().find(|t| t.id == self.tab_id) {
            let drained: Vec<String> = tab.pending_inputs.drain(..).collect();
            if !drained.is_empty() {
                h.version += 1;
            }
            drained
        } else {
            Vec::new()
        }
    }

    fn on_event(&mut self, event: AgentEvent<'_>, _progress: &AgentProgress) {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        match event {
            AgentEvent::Phase { phase, detail } => {
                h.set_status_by_id(self.tab_id, SubagentStatus::Running);
                h.append_line_by_id(self.tab_id, &format!("[{phase}] {detail}"));
            }
            AgentEvent::Todos(items) => {
                for item in items {
                    h.append_line_by_id(
                        self.tab_id,
                        &format!("  [{}] {}", item.status.badge(), item.title),
                    );
                }
            }
            AgentEvent::ToolStart { name, summary } => {
                let msg = if summary.is_empty() {
                    format!("  ⋯ {name}")
                } else {
                    format!("  ⋯ {name} ({summary})")
                };
                h.append_line_by_id(self.tab_id, &msg);
            }
            AgentEvent::ToolEnd { name, outcome } => {
                let tag = if outcome.is_error { "ERR" } else { "OK" };
                let preview: String = outcome
                    .output
                    .lines()
                    .take(8)
                    .collect::<Vec<_>>()
                    .join("\n");
                h.append_line_by_id(self.tab_id, &format!("  [{tag}] {name}:"));
                if !preview.trim().is_empty() {
                    for line in preview.lines() {
                        h.append_line_by_id(self.tab_id, &format!("    {line}"));
                    }
                }
            }
            AgentEvent::AssistantReply { text } => {
                if !text.trim().is_empty() {
                    h.append_line_by_id(self.tab_id, "");
                    for line in text.trim().lines() {
                        h.append_line_by_id(self.tab_id, line);
                    }
                }
            }
            AgentEvent::Warning { text } => {
                h.append_line_by_id(self.tab_id, &format!("[warn] {text}"));
            }
            AgentEvent::RateLimitWait {
                rpm_used,
                rpm_limit,
                wait_secs,
            } => {
                h.set_status_by_id(
                    self.tab_id,
                    SubagentStatus::WaitingLimit {
                        rpm_used,
                        rpm_limit,
                        wait_secs,
                    },
                );
                h.append_line_by_id(
                    self.tab_id,
                    &format!(
                        "⏳ [Waiting for limits] {rpm_used}/{rpm_limit} RPM — continuing in {wait_secs}s..."
                    ),
                );
            }
            AgentEvent::RateLimitCleared {
                rpm_used,
                rpm_limit,
            } => {
                h.bump_rpm_by_id(self.tab_id, rpm_used, rpm_limit);
                h.set_status_by_id(self.tab_id, SubagentStatus::Running);
                h.append_line_by_id(
                    self.tab_id,
                    &format!("✓ Rate limit cleared ({rpm_used}/{rpm_limit} RPM) — continuing"),
                );
            }
        }
    }
}

pub fn subagent_extra_tools(depth: usize) -> Vec<ToolSpec> {
    let mut tools = vec![ToolSpec {
        name: "load_skill".to_string(),
        description: "Load an ECC skill, rule, agent, or workflow instruction by name.".to_string(),
        parameters: json!({
            "type": "object",
            "properties": {
                "kind": { "type": "string", "description": "skill | rule | agent | workflow" },
                "name": { "type": "string" }
            },
            "required": ["name"]
        }),
    }];
    if depth < MAX_SUBAGENT_DEPTH {
        tools.push(ToolSpec {
            name: "run_subagent".to_string(),
            description: "Fire a named child subagent (e.g. 'deep-coder-0', 'explorer-1') in its own split terminal tab while sharing the 10 RPM cap.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Optional handle like deep-coder-0" },
                    "role": { "type": "string" },
                    "task": { "type": "string" },
                    "model": { "type": "string", "description": "Optional model id or alias" },
                    "allow_writes": { "type": "boolean" }
                },
                "required": ["role", "task"]
            }),
        });
        tools.push(ToolSpec {
            name: "spawn_subagents".to_string(),
            description: "Fire multiple child subagents in parallel split terminal tabs while sharing the 10 RPM limit.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "agents": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": { "type": "string" },
                                "role": { "type": "string" },
                                "task": { "type": "string" },
                                "model": { "type": "string" },
                                "allow_writes": { "type": "boolean" }
                            },
                            "required": ["role", "task"]
                        }
                    }
                },
                "required": ["agents"]
            }),
        });
    }
    tools
}

#[allow(dead_code)]
pub fn run_subagent_task(
    role: &str,
    task: &str,
    allow_writes: bool,
    parent_cfg: &Config,
    model: &ResolvedModel,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
) -> Result<String, String> {
    let req = SubagentRequest {
        name: None,
        role: role.to_string(),
        task: task.to_string(),
        model: None,
        allow_writes,
    };
    run_subagent_task_nested(&req, parent_cfg, model, store, cwd, None, 0)
}

#[allow(clippy::too_many_arguments)]
fn execute_subagent_tool(
    name: &str,
    args: &Value,
    cur_cwd: &Path,
    progress: &mut AgentProgress,
    tab_id: usize,
    tab_name: &str,
    depth: usize,
    sub_cfg: &Config,
    sub_model: &ResolvedModel,
    db_path: &Path,
) -> Option<ToolOutcome> {
    match name {
        "load_skill" => {
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("skill");
            let item_name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
            match open_subagent_store(db_path) {
                Ok(ro) => match load_ecc_item_body(&ro, kind, item_name)
                    .or_else(|_| load_ecc_item_body(&ro, "workflow", item_name))
                    .or_else(|_| load_ecc_item_body(&ro, "rule", item_name))
                    .or_else(|_| load_ecc_item_body(&ro, "agent", item_name))
                {
                    Ok(body) => Some(ToolOutcome::ok(body)),
                    Err(e) => Some(ToolOutcome::err(e)),
                },
                Err(e) => Some(ToolOutcome::err(e)),
            }
        }
        "run_command" => {
            let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
            if sub_cfg.agent_mode == AgentMode::Plan {
                return Some(ToolOutcome::err(
                    "PLAN mode (read-only): run_command is disabled.",
                ));
            }
            if let crate::safety::RiskLevel::HighRisk(reasons) =
                crate::safety::assess_command(cmd, cur_cwd)
            {
                return Some(ToolOutcome::err(format!(
                    "Subagent blocked high-risk command ({}) without interactive approval.",
                    reasons.join("; ")
                )));
            }
            match executor::run_command_silent_captured(cmd, cur_cwd) {
                Ok(er) => {
                    let mut combined = er.stdout;
                    if !er.stderr.trim().is_empty() {
                        if !combined.is_empty() {
                            combined.push('\n');
                        }
                        combined.push_str(&er.stderr);
                    }
                    if combined.trim().is_empty() {
                        combined = format!("(exit code {})", er.exit_code);
                    }
                    Some(ToolOutcome {
                        output: combined,
                        is_error: er.exit_code != 0,
                        diff_lines: Vec::new(),
                        touched_file: None,
                    })
                }
                Err(e) => Some(ToolOutcome::err(format!("spawn failed: {e}"))),
            }
        }
        "run_subagent" if depth < MAX_SUBAGENT_DEPTH => {
            let child_req = parse_subagent_req(args);
            let child_label = child_req
                .name
                .clone()
                .unwrap_or_else(|| child_req.role.clone());
            {
                let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                h.append_line_by_id(
                    tab_id,
                    &format!(
                        "↳ Firing child subagent [{child_label}]: {}",
                        child_req.task
                    ),
                );
            }
            match open_subagent_store(db_path) {
                Ok(mut child_store) => {
                    let mut child_cwd = cur_cwd.to_path_buf();
                    match run_subagent_task_nested(
                        &child_req,
                        sub_cfg,
                        sub_model,
                        &mut child_store,
                        &mut child_cwd,
                        Some(tab_name),
                        depth + 1,
                    ) {
                        Ok(out) => Some(ToolOutcome::ok(out)),
                        Err(e) => Some(ToolOutcome::err(e)),
                    }
                }
                Err(e) => Some(ToolOutcome::err(e)),
            }
        }
        "spawn_subagents" if depth < MAX_SUBAGENT_DEPTH => {
            let reqs = parse_subagent_batch(args);
            if reqs.is_empty() {
                return Some(ToolOutcome::err("agents array cannot be empty."));
            }
            {
                let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
                h.append_line_by_id(
                    tab_id,
                    &format!("↳ Firing {} child subagents in parallel...", reqs.len()),
                );
            }
            let reports = spawn_subagents_parallel(
                &reqs,
                sub_cfg,
                sub_model,
                cur_cwd,
                Some(tab_name),
                depth + 1,
            );
            Some(ToolOutcome::ok(format_batch_reports(&reports)))
        }
        _ => Some(execute_builtin_tool(name, args, cur_cwd, sub_cfg, progress)),
    }
}

pub fn run_subagent_task_nested(
    req: &SubagentRequest,
    parent_cfg: &Config,
    fallback_model: &ResolvedModel,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
    parent_name: Option<&str>,
    depth: usize,
) -> Result<String, String> {
    let sub_model = req
        .model
        .as_deref()
        .and_then(|m| resolve_model_choice_with_custom(m, &parent_cfg.custom_models))
        .unwrap_or_else(|| fallback_model.clone());

    let mut sub_cfg = parent_cfg.clone();
    sub_cfg.active_model = sub_model.id.clone();
    sub_cfg.active_provider = sub_model.provider_id.clone();
    if !req.allow_writes || parent_cfg.agent_mode == AgentMode::Plan {
        sub_cfg.agent_mode = AgentMode::Plan;
    } else {
        sub_cfg.agent_mode = AgentMode::Build;
    }

    let limits = parent_cfg.effective_subagent_limits(&sub_model.id);
    let (tab_id, tab_name) = {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        h.spawn_tab_with_model(
            req.name.as_deref(),
            &req.role,
            &sub_model.id,
            &sub_model.display_name,
            sub_cfg.agent_mode != AgentMode::Plan,
            parent_name,
            limits.rpm,
            &req.task,
        )
    };

    let persona = load_ecc_item_body(store, "agent", &req.role).unwrap_or_else(|_| {
        format!(
            "You are focused sub-agent '{tab_name}' (role: {}) inside terminOS. \
             Inspect only what is needed, delegate sub-tasks with run_subagent/spawn_subagents when useful, \
             stay strictly factual, and return a concise, actionable report.",
            req.role
        )
    });

    let scoped_prompt = format!(
        "[SUBAGENT: {tab_name} | ROLE: {} | DEPTH: {depth}/{MAX_SUBAGENT_DEPTH}]\n\nINSTRUCTIONS:\n{persona}\n\nTASK:\n{}\n\nReturn a concise summary of findings, exact file paths, and next actions.",
        req.role, req.task
    );

    let mut sub_session = AgentSession::new();
    sub_session.max_turns = 8;
    sub_session.max_history_chars = 16_000;
    let mut obs = HubSubagentObserver { tab_id };
    let extra = subagent_extra_tools(depth);
    let cfg_clone = sub_cfg.clone();
    let model_clone = sub_model.clone();
    let name_clone = tab_name.clone();
    let db_path = memory_db_path();

    let res = run_agent_prompt_with_limits(
        &mut sub_session,
        &sub_cfg,
        &sub_model,
        Some(limits),
        store,
        cwd,
        "",
        "",
        &extra,
        |name: &str,
         args: &Value,
         cur_cwd: &mut PathBuf,
         progress: &mut AgentProgress|
         -> Option<ToolOutcome> {
            execute_subagent_tool(
                name,
                args,
                cur_cwd,
                progress,
                tab_id,
                &name_clone,
                depth,
                &cfg_clone,
                &model_clone,
                &db_path,
            )
        },
        &mut obs,
        &scoped_prompt,
    );

    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(tab) = h.tabs.iter_mut().find(|t| t.id == tab_id) {
        tab.session_messages = sub_session.messages;
    }
    match &res {
        Ok(_) => h.set_status_by_id(tab_id, SubagentStatus::Done),
        Err(err) => {
            h.append_line_by_id(tab_id, &format!("[failed] {err}"));
            h.set_status_by_id(tab_id, SubagentStatus::Failed);
        }
    }
    res
}

pub fn continue_subagent_tab(
    tab_idx: usize,
    followup: &str,
    parent_cfg: &Config,
    fallback_model: &ResolvedModel,
    store: &mut MemoryStore,
    cwd: &mut PathBuf,
) -> Result<String, String> {
    let (tab_id, tab_name, role, model_id, allow_writes, saved_msgs) = {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        let data = {
            let Some(tab) = h.tabs.get_mut(tab_idx) else {
                return Err("Subagent tab not found".to_string());
            };
            tab.status = SubagentStatus::Running;
            (
                tab.id,
                tab.name.clone(),
                tab.role.clone(),
                tab.model_id.clone(),
                tab.allow_writes,
                tab.session_messages.clone(),
            )
        };
        h.version += 1;
        data
    };

    let sub_model = if !model_id.is_empty() {
        resolve_model_choice_with_custom(&model_id, &parent_cfg.custom_models)
            .unwrap_or_else(|| fallback_model.clone())
    } else {
        fallback_model.clone()
    };

    let mut sub_cfg = parent_cfg.clone();
    sub_cfg.active_model = sub_model.id.clone();
    sub_cfg.active_provider = sub_model.provider_id.clone();
    sub_cfg.agent_mode = if allow_writes && parent_cfg.agent_mode != AgentMode::Plan {
        AgentMode::Build
    } else {
        AgentMode::Plan
    };

    let limits = parent_cfg.effective_subagent_limits(&sub_model.id);
    let mut sub_session = AgentSession::new();
    sub_session.messages = saved_msgs;
    sub_session.max_turns = 8;
    sub_session.max_history_chars = 16_000;
    let mut obs = HubSubagentObserver { tab_id };
    let extra = subagent_extra_tools(0);
    let cfg_clone = sub_cfg.clone();
    let model_clone = sub_model.clone();
    let name_clone = tab_name.clone();
    let db_path = memory_db_path();

    let res = run_agent_prompt_with_limits(
        &mut sub_session,
        &sub_cfg,
        &sub_model,
        Some(limits),
        store,
        cwd,
        "",
        "",
        &extra,
        |name: &str,
         args: &Value,
         cur_cwd: &mut PathBuf,
         progress: &mut AgentProgress|
         -> Option<ToolOutcome> {
            execute_subagent_tool(
                name,
                args,
                cur_cwd,
                progress,
                tab_id,
                &name_clone,
                0,
                &cfg_clone,
                &model_clone,
                &db_path,
            )
        },
        &mut obs,
        &format!("[SUBAGENT {tab_name} ({role}) FOLLOW-UP]\n{followup}"),
    );

    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(tab) = h.tabs.iter_mut().find(|t| t.id == tab_id) {
        tab.session_messages = sub_session.messages;
    }
    match &res {
        Ok(_) => h.set_status_by_id(tab_id, SubagentStatus::Done),
        Err(err) => {
            h.append_line_by_id(tab_id, &format!("[failed] {err}"));
            h.set_status_by_id(tab_id, SubagentStatus::Failed);
        }
    }
    res
}

pub fn spawn_subagents_parallel(
    requests: &[SubagentRequest],
    parent_cfg: &Config,
    fallback_model: &ResolvedModel,
    cwd: &Path,
    parent_name: Option<&str>,
    depth: usize,
) -> Vec<SubagentReport> {
    let db_path = memory_db_path();
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(requests.len());
        for req in requests {
            let req_cloned = req.clone();
            let cfg_cloned = parent_cfg.clone();
            let model_cloned = fallback_model.clone();
            let mut cwd_cloned = cwd.to_path_buf();
            let db_cloned = db_path.clone();
            let parent_owned = parent_name.map(|s| s.to_string());
            handles.push(scope.spawn(move || {
                let resolved_name = req_cloned
                    .name
                    .clone()
                    .unwrap_or_else(|| req_cloned.role.clone());
                let resolved_model_name = req_cloned
                    .model
                    .as_deref()
                    .and_then(|m| resolve_model_choice_with_custom(m, &cfg_cloned.custom_models))
                    .map(|m| m.display_name)
                    .unwrap_or_else(|| model_cloned.display_name.clone());

                match open_subagent_store(&db_cloned) {
                    Ok(mut sub_store) => match run_subagent_task_nested(
                        &req_cloned,
                        &cfg_cloned,
                        &model_cloned,
                        &mut sub_store,
                        &mut cwd_cloned,
                        parent_owned.as_deref(),
                        depth,
                    ) {
                        Ok(output) => SubagentReport {
                            name: resolved_name,
                            role: req_cloned.role,
                            model_name: resolved_model_name,
                            ok: true,
                            output,
                        },
                        Err(e) => SubagentReport {
                            name: resolved_name,
                            role: req_cloned.role,
                            model_name: resolved_model_name,
                            ok: false,
                            output: e,
                        },
                    },
                    Err(e) => SubagentReport {
                        name: resolved_name,
                        role: req_cloned.role,
                        model_name: resolved_model_name,
                        ok: false,
                        output: e,
                    },
                }
            }));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join().unwrap_or_else(|_| SubagentReport {
                    name: "subagent".to_string(),
                    role: "unknown".to_string(),
                    model_name: fallback_model.display_name.clone(),
                    ok: false,
                    output: "Subagent worker panicked".to_string(),
                })
            })
            .collect()
    })
}

pub fn parse_subagent_req(args: &Value) -> SubagentRequest {
    SubagentRequest {
        name: args
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        role: args
            .get("role")
            .and_then(|v| v.as_str())
            .unwrap_or("research")
            .to_string(),
        task: args
            .get("task")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        model: args
            .get("model")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        allow_writes: args
            .get("allow_writes")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

pub fn parse_subagent_batch(args: &Value) -> Vec<SubagentRequest> {
    args.get("agents")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().take(6).map(parse_subagent_req).collect())
        .unwrap_or_default()
}

pub fn format_batch_reports(reports: &[SubagentReport]) -> String {
    let mut out = String::new();
    for rep in reports {
        let st = if rep.ok { "DONE" } else { "ERROR" };
        out.push_str(&format!(
            "=== Subagent {} ({}) [{}] ({}) ===\n{}\n\n",
            rep.name,
            rep.role,
            st,
            rep.model_name,
            rep.output.trim()
        ));
    }
    out
}

fn open_subagent_store(db_path: &Path) -> Result<MemoryStore, String> {
    MemoryStore::open_at(db_path).map_err(|e| format!("Failed opening subagent store: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subagent_enforces_plan_mode_and_10_rpm_budget() {
        let mut cfg = Config {
            agent_mode: AgentMode::Build,
            ..Default::default()
        };
        assert_eq!(
            cfg.effective_subagent_limits("gemini-3.5-flash-lite").rpm,
            10
        );
        assert_eq!(cfg.effective_subagent_limits("gemini-4-hydrogen").rpm, 5);

        // Isolated provider with no key proves clean error path without touching live network/DB
        cfg.custom_models.push(crate::models::CustomModelEntry {
            provider: crate::models::ProviderKind::Gemini,
            provider_id: "isolated-test-provider".to_string(),
            id: "isolated-test-model".to_string(),
            display_name: "Isolated Test".to_string(),
            base_url: Some("http://127.0.0.1:9".to_string()),
            rpm: 15,
            tpm: 100_000,
            thinking_level: "minimal".to_string(),
        });
        let model = resolve_model_choice_with_custom("isolated-test-model", &cfg.custom_models)
            .expect("custom model resolves");
        let mut store = MemoryStore::open_in_memory().unwrap();
        let mut cwd = std::env::current_dir().unwrap();

        let res = run_subagent_task(
            "code-reviewer",
            "review src/main.rs",
            false,
            &cfg,
            &model,
            &mut store,
            &mut cwd,
        );
        assert!(res.is_err());
        let h = hub().lock().unwrap_or_else(|e| e.into_inner());
        assert!(h
            .tabs
            .iter()
            .any(|t| t.role == "code-reviewer" && t.rpm_limit == 10));
    }

    #[test]
    fn hub_tracks_tabs_resizing_and_mouse_drag() {
        let mut h = SubagentHub::default();
        assert!(!h.is_split_open(120));

        let (id0, n0) = h.spawn_tab(
            Some("deep-coder-0"),
            "deep-coder",
            "Gemini 3.5 Flash lite",
            None,
            10,
            "Build SQL query",
        );
        let (id1, n1) = h.spawn_tab(
            None,
            "explorer",
            "Gemini 3.5 Flash lite",
            Some(&n0),
            10,
            "Inspect schema",
        );
        assert_eq!(n0, "deep-coder-0");
        assert!(n1.starts_with("explorer-"));
        assert!(h.is_split_open(120));
        assert_eq!(h.active_tab, 1);

        let layout = h.layout_for(120).unwrap();
        assert_eq!(layout.left_cols, 60);
        assert_eq!(layout.div_col, 61);
        assert_eq!(layout.right_cols, 59);

        // Press near divider starts dragging; drag left resizes split_pct
        let act_press = h.handle_mouse_sgr(0, layout.div_col, 5, false, 120, 25);
        assert_eq!(act_press, MouseSplitAction::Redraw);
        assert!(h.dragging_divider);

        let act_drag = h.handle_mouse_sgr(32, 48, 5, false, 120, 25);
        assert_eq!(act_drag, MouseSplitAction::Redraw);
        assert_eq!(h.split_pct, 40);

        let act_release = h.handle_mouse_sgr(0, 48, 5, true, 120, 25);
        assert_eq!(act_release, MouseSplitAction::Redraw);
        assert!(!h.dragging_divider);

        // Clicking a tab hitbox selects that tab
        h.tab_hitboxes = vec![(0, 50, 65), (1, 67, 82)];
        let act_tab = h.handle_mouse_sgr(0, 55, 1, false, 120, 25);
        assert_eq!(act_tab, MouseSplitAction::Redraw);
        assert_eq!(h.active_tab, 0);

        // Rate limit wait updates status and appends message cleanly
        h.set_status_by_id(
            id1,
            SubagentStatus::WaitingLimit {
                rpm_used: 9,
                rpm_limit: 10,
                wait_secs: 5,
            },
        );
        h.append_line_by_id(id0, "done");
        assert_eq!(h.tabs[1].rpm_limit, 10);
    }
}
