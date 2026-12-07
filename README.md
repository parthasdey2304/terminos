<div align="center">

# terminOS

**Secure, ultra-low-RAM agentic terminal & coding harness for Linux and native Windows (no WSL required), written in pure Rust.**

<p>
  <img src="https://img.shields.io/badge/Rust-1.99+-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Linux-apt%20%7C%20pacman%20%7C%20dnf-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Linux" />
  <img src="https://img.shields.io/badge/Windows-Native%20%7C%20WinGet-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/Providers-Gemini%20%7C%20Claude%20%7C%20OpenAI%20%7C%20Custom-8E75B2?style=for-the-badge" alt="Multi-Provider" />
  <img src="https://img.shields.io/badge/SQLite-FTS5%20%2B%20Progressive%20Index-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite FTS5" />
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-1f6feb?style=for-the-badge" alt="Apache 2.0 License" />
  </a>
</p>

<p>
  <img src="https://img.shields.io/badge/Release%20Binary-~2.97%20MB-0ea5e9?style=flat-square" alt="Binary Size" />
  <img src="https://img.shields.io/badge/Peak%20RSS-~4.7%20MB%20(%3C50%20MB%20cap)-10b981?style=flat-square" alt="Low RAM" />
  <img src="https://img.shields.io/badge/Shells-bash%20%7C%20zsh%20%7C%20fish%20%7C%20PowerShell-f59e0b?style=flat-square" alt="Supported Shells" />
</p>

</div>

---

## Overview

**terminOS** is a full agentic coding harness and interactive terminal workspace built in pure Rust (`opt-level = "z"`, full LTO, stripped). Its **Stock: Terminos** default UI centers a two-tone `TERMINOS` landing hero over your terminal's **native transparent background** (never forcing a pitch-black canvas) and docks an OpenCode-style left-accented composer bar at the bottom with live `[Plan | Build | System Design]` switching (`Shift+Tab`), inline `/model` selection, upward slash/command palettes (`Ctrl+P`), `Ctrl+X` leader chords, persistent SQLite sessions, turn file `/undo`/`/redo` checkpoints, built-in `/diff` viewer, lazy-spawned MCP servers, zero-skip security audits, and `pass@k` / `pass^k` evaluations.

On **Windows**, terminOS runs **natively without WSL**: type familiar Linux commands (`ls`, `cat`, `grep`, `mkdir -p`, `rm -rf`, `find`, `head`, `tail`, `wc`, `du`, `which`, `pwd`, `df`, `ps`, `kill`, etc.) or plain English, and terminOS converts and runs them via native PowerShell.

---

## System Design & Architecture

```text
User Input (Bottom Composer)
  │
  ├──▶ Direct OS Command? (ls, git, cargo, PowerShell, Linux-to-PS)
  │      └──▶ Instant local execution (0 API calls, 0 LLM latency)
  │
  └──▶ Natural Language or /workflow
         └──▶ Agent Loop (PLAN read-only + Gate 1  |  SYSTEM DESIGN + Graph  |  BUILD read/write/exec)
                ├──▶ Multi-Provider Router (Gemini / Anthropic / OpenAI / Custom)
                ├──▶ SQLite Progressive-Disclosure Index (Skills, Rules, Agents, Workflows)
                ├──▶ Built-in Lifecycle Hooks (PreToolUse, PostToolUse, Stop)
                ├──▶ Native Tools (read_file, write_file, edit_file, glob, grep, run_command, todo_write)
                ├──▶ Isolated Subagents (`run_subagent`, `spawn_subagents`, nested tabs up to depth 3, 10 RPM cap)
                └──▶ Lazy-Spawned MCP Client (stdio / HTTP JSON-RPC 2.0)
```

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Core Engine** | Pure Rust (`terminos-core`, sync `ureq`, `serde_json`) | Multi-turn agent loop, tool execution, diff cards, rate limiter (`~2.97 MB` binary, `~4.7 MB` peak RSS) |
| **Markdown & Highlighting** | Pure-Rust Renderer (`markdown.rs`) | Terminal Markdown formatting (headings, `+`/`-`/`*` bullets, links, inline code, `**bold**`, `*italic*`), ```` ``` ```` & ```` ~~~ ```` fenced code blocks with keyword/syntax highlighting, and responsive ANSI-preserving word-wrap down to phone-width windows |
| **UI & Themes** | Raw VT / Win32 Console (`theme.rs`, `tui.rs`, `ui.rs`) | **5 UI modes** (`Stock: Terminos` default, `opencode`, `minimal`, `split`, `custom` JSON), native transparent canvas, balanced composer spacing, upward palettes, `/themes`, `/diff` viewer, trackpad/mouse scroll |
| **Providers** | Gemini, Anthropic, OpenAI, OpenRouter, Ollama, Custom | Unified tool-calling adapters with per-provider `0600` credentials, `F2` recent-model cycle, and sliding-window RPM/TPM limits |
| **Storage & Undo** | Bundled SQLite + FTS5 (`memory.db`) | Chunked FTS5 memory, persistent multi-session history (`/new`, `/session`, `--continue`), turn file `/undo` & `/redo` snapshots, prompt stash |
| **Security & Hooks** | `hooks.rs`, `safety.rs`, `security_audit.rs` | `PreToolUse` secret/destructive guards, symlink refusal, secret redaction, zero-skip `/security-scan` |
| **MCP Client** | `mcp.rs` (JSON-RPC 2.0 `stdio` & `http`) | Lazy-spawns `stdio` MCP servers on demand (0 MB idle RAM) and supports remote HTTP/SSE MCP endpoints |
| **System Design** | `/system-design` (`AgentMode::SystemDesign`, `save_system_design`, `security_scan`) | Senior System Design Expert: project intake, pre-design `/security-scan`, tool-assisted low-cost/RAM/storage/CPU architecture, Implementation Plan, and System Design Fundamentals Graph (`docs/SYSTEM_DESIGN.md`) |

---

## Configurable UI, Shortcuts & Settings (`/settings`, `/ui`, `/themes`, `/access`)

Run `/settings` anytime for an interactive settings menu (UI layout, agent mode, active model, API keys, access mode, high contrast, external hooks), `/themes` to switch surface styling (`stock`, `stock-transparent`, `opencode-slate`, `nord`, `emerald-steel`), or choose between **5 UI layouts**:

| UI Mode | Command | Description |
| :--- | :--- | :--- |
| **Stock: Terminos** *(default)* | `/ui terminos` *(or `/ui stock`)* | Centered geometric `TERMINOS` hero on native transparent background (no pitch-black fill), bottom-docked composer with left accent bar, `[Plan \| Build \| System Design]` selector, `/model` readout, upward `/` & `Ctrl+P` palettes, and footer telemetry |
| **OpenCode** | `/ui opencode` | Bordered tool/diff cards, top banner stream, and pinned bottom status bar |
| **Minimal** | `/ui minimal` | Classic terminOS plain stream with compact status bar and input box |
| **Split Pane** | `/ui split` | Responsive workspace sidebar (live Todos, indexed skills/rules, MCPs, modified files) + main stream |
| **Custom JSON** | `/ui custom <name>` | User-built declarative JSON layout & color theme stored in `~/.config/terminos/ui-themes/<name>.json` |

### Keybindings & Composer Shortcuts (`Stock: Terminos`)
- **`Shift+Tab`** (or `Ctrl+X a`) — Cycle agent mode (`Plan` → `Build` → `System Design`) right inside the composer
- **`Ctrl+P`** / **`/`** — Open the upward fuzzy Command Palette or live slash-command autocomplete
- **`Ctrl+X <key>` Leader Chords** — `m` (`/model`), `n` (`/new`), `l` (`/session list`), `u` (`/undo`), `r` (`/redo`), `d` (`/diff`), `e` (`/editor`), `c` (`/compact`), `s` (`/stats`), `t` (`/themes`), `y` (`/copy`), `g` (`/timeline`)
- **`F2` / `Shift+F2`** — Cycle recently used models forward/backward
- **`Ctrl+J` / `Shift+Enter` / `Alt+Enter`** — Multi-line prompt composition inside the bottom composer; **`Ctrl+S`** / `/stash` to stash & restore drafts; **`Ctrl+O`** to list recent sessions
- **`Ctrl+\` / `Ctrl+]` / `Ctrl+G` & Draggable Split Panes** — When subagents (`run_subagent`, `spawn_subagents`, `/subagent`) run, the left pane keeps the full `Ask anything...` composer box + live subagent activity status, while a resizable black terminal pane opens on the right with clickable subagent tabs (`deep-coder-0`, child tabs, etc.), live RPM wait countdowns, an interactive subagent follow-up input box (`Ctrl+G` or click to switch focus), independent mouse-wheel scroll per pane, and a mouse-draggable `│` divider (plus `Alt+Left`/`Alt+Right` or `Ctrl+Left`/`Ctrl+Right` resize)
- **Accessibility & Responsive Word-Wrap**: Toggle high-contrast mode with `/ui contrast`, switch to zero-fill transparent borders via `/themes stock-transparent`, `NO_COLOR` support, text badges paired with all colors, and dynamic ANSI-preserving word-wrapping that adapts cleanly down to narrow phone-width terminal windows without mid-word splits.
- **Terminal Markdown & Syntax Highlighting**: Assistant replies render formatted headings (without raw `#`), `+`/`-`/`*` bullets as `•` with hanging indents, `[label](url)` links, inline code pills, `**bold**`/`*italic*`, and both ```` ```lang ```` and ```` ~~~lang ```` fenced code blocks with keyword/syntax highlighting (JavaScript/TypeScript, Java/C#, Rust, Python, SQL, Bash, JSON).
- **Live Working Phase & AI Todo Checklist**:
  - Displays active phase banners (`[Getting info]`, `[Planning]`, `[Working]`, `[Security check]`, `[Commit to GitHub]`, `[Done]`).
  - Renders live AI-updated checklist items with status badges: `{listed}`, `{getting info}`, `{working}`, `{security check}`, `{commit to GitHub}`, `{done}`, `{failed}`, `{skipped}`.

---

## Multi-Provider Models & API Keys (`/model`, `/connect`)

Switch models across providers or register any custom OpenAI-compatible endpoint:

- **Built-in Providers**:
  - **Google Gemini**: `gemini-3.5-flash-lite` *(default)*, `gemini-3.8-flash`, `gemini-4-hydrogen`, `gemini-2.5-flash`, `gemini-2.5-pro`
  - **Anthropic Claude**: `claude-sonnet-4-20250514`, `claude-opus-4-20250514`, `claude-3-5-haiku-20241022`
  - **OpenAI**: `gpt-4o`, `gpt-4.1`, `o3-mini`
  - **OpenAI-Compatible**: OpenRouter (`anthropic/claude-sonnet-4`), Ollama (`qwen2.5-coder:14b`), vLLM, Groq, or custom base URLs
- **Manage Models & Keys**:
  - `/model` — List and switch between all curated and custom models
  - `/model add <provider> <model_id> [base_url]` — Add and activate any custom model
  - `/connect <provider>` — Securely enter and save a per-provider API key (hidden input, `chmod 0600` in `~/.config/terminos/credentials`, symlink-refusal enforced)

---

## Planning, System Design, Build Mode & Execution Safety (`/plan`, `/system-design`, `/build`, `/access`)

- **`/system-design [idea]` (System Design Expert Mode)**: Acts like a Senior Software Engineer—first asks what you are planning to build (if not provided), runs `/security-scan` automatically, actively uses codebase/skill/subagent/MCP tools, generates a cost-, RAM-, storage-, and CPU-optimized System Design + Implementation Plan + **System Design Fundamentals Graph** (explaining *which* fundamentals & tools were used and *why*), saves `docs/SYSTEM_DESIGN.md`, and pauses at **Gate 1** (`[y/N]`) before switching to `BUILD`.
- **`/plan [task]` (Read-Only Planning)**: Restricts the agent to read-only inspection (`read_file`, `glob`, `grep`, `todo_write`), generates a step-by-step plan, and pauses at **Gate 1** (`[y/N]`) before switching to `BUILD` mode.
- **`/build [task]` (Implementation Mode)**: Enables file writes, exact-match diffs (`edit_file`), and command execution. Press **`Ctrl+P`** anytime in interactive mode to cycle `PLAN` → `BUILD` → `SYSTEM DESIGN`.
- **`/access` (Permission Modes)**:
  1. **Ask (`Y/N`)** *(default)* — Prompts `[y/N]` before high-risk/privileged commands or writes outside the workspace.
  2. **Auto Pilot** — Executes generated commands directly without `[y/N]` prompts.

---

## Plugins, Skills, Rules, Subagents, Workflows & Hooks

To keep peak RAM under `< 50 MB`, terminOS uses **SQLite progressive disclosure**: it indexes only YAML frontmatter metadata (`name`, `description`, `trigger`, `globs`) from `.agents/`, `.claude/`, `.gemini/`, `~/.gemini/config/plugins/`, and `~/.config/terminos/` and loads full markdown instructions on demand.

| Feature | Commands | Capabilities |
| :--- | :--- | :--- |
| **Plugins** | `/plugin [list\|sync\|add <dir\|git_url>\|enable\|disable]` | Install, sync, or toggle plugin bundles from local folders or Git URLs |
| **Skills** | `/skill [list\|search <q>\|load <name>\|add <name> [src]\|enable\|disable]` | Progressive-disclosure domain guides loaded on demand via `load_skill` |
| **Rules** | `/rule [list\|add <name> [src]\|enable\|disable]` | Always-on & workspace-scoped engineering standards (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`) |
| **Subagents & Split Tabs** | `/subagent [spawn\|parallel\|list\|tab\|toggle\|close]`, `/agent [list\|add <name>\|run <role> <task>]`, `/rate-limit [N]` | Fire named, nested, or parallel subagents (`deep-coder-0` spawning child tabs) in a live resizable split black terminal pane with clickable tabs, mouse-drag `│` divider, independent wheel scroll, and a shared 10 RPM subagent rate-limit cap |
| **Workflows** | `/workflow [list\|add <name>\|run <name> [args]]` | Run any discovered `/<workflow-name>` command directly in the agent loop |
| **Lifecycle Hooks** | `/hooks [list\|enable\|disable]` | Built-in zero-overhead Rust `PreToolUse` (`secret-guard`, `safety-guard`), `PostToolUse` (`post-edit-check`), and `Stop` hooks + optional `hooks.json` bridge |

---

## MCP Servers (`/mcp`)

Connect external tools via the built-in pure-Rust JSON-RPC 2.0 MCP client (discovers `.mcp.json`, `~/.config/terminos/mcp.json`, and `~/.gemini/config/mcp_config.json`):

- `/mcp list` — Show all configured `stdio` and `http` MCP servers and their status
- `/mcp add <name> <url_or_command> [args...]` — Add a remote HTTP/SSE or local stdio MCP server
- `/mcp test <name>` — Lazily initialize the server and list its available tools
- `/mcp enable <name>` / `/mcp disable <name>` / `/mcp remove <name>` — Manage active servers

`stdio` servers are spawned lazily on tool invocation and closed immediately afterward so idle servers consume **0 MB** of RAM.

---

## Security Scan, Audit, Build-Fix, TDD & Eval Harness

| Command | Purpose |
| :--- | :--- |
| `/system-design [idea]` | Senior System Design Expert: project intake → `/security-scan` → low-cost/RAM/CPU architecture + **System Design Fundamentals Graph** (`docs/SYSTEM_DESIGN.md`) + Gate 1 |
| `/orch-add-feature <task>` | End-to-end feature pipeline: Research → Plan (Gate 1) → TDD → Review → Security → PR |
| `/tdd <task>` | Test-driven development workflow (red → green → refactor) |
| `/build-fix [context]` | Auto-detects `cargo check`, `npm run build`, or `go build` and assists with minimal fixes |
| `/code-review` | Multi-angle review for correctness, silent failures, performance, and security triggers |
| `/security-scan` | Zero-skip static security audit scanning for hardcoded secrets, `.env` gitignore gaps, SQL interpolation, and unsafe `eval`/HTML |
| `/a11y-audit` | Audits UI/TUI files for WCAG 2.2 AA compliance |
| `/eval [init\|run\|list]` | Runs deterministic capability & regression eval suites across `k` trials and tracks **`pass@1`**, **`pass@k`**, and **`pass^k`** in SQLite |
| `/pr` | Pre-commit security check + conventional commit and GitHub PR workflow |
| `/compact` | Summarizes older turns to keep session context and RAM minimal |
| `/new` · `/session` | Start, list, resume (`--continue` / `-s`), fork, rename, export, or import persistent SQLite sessions |
| `/undo` · `/redo` · `/diff` | Revert or reapply file edits captured before tool execution, and browse diffs in an interactive `j`/`k`/`]`/`[` pager |
| `/stats` · `/timeline` | View session counts, token totals, per-model breakdown, live RPM/TPM, and live OS RSS RAM |
| `/editor` · `/btw` · `/copy` · `/init` | Edit drafts in `$EDITOR`, ask context-free side questions, copy last reply (`OSC 52` + system clipboard), and scaffold `AGENTS.md` |

---

## Installation & Updating (`apt`, `pacman`, `winget`, Windows GUI, or Source)

### 1. Debian / Ubuntu (`apt`)

**Update an existing `apt` installation to the latest version:**
```bash
sudo apt update && sudo apt install --only-upgrade terminos -y
```

**Fresh install via `apt`:**
```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/apt/add-repo.sh | bash
sudo apt install terminos -y
```

Or add the repository key and source manually:
```bash
curl -fsSL https://terminos.vastaviklearning.online/apt/terminos.gpg.key | sudo gpg --dearmor -o /usr/share/keyrings/terminos.gpg
echo "deb [signed-by=/usr/share/keyrings/terminos.gpg] https://terminos.vastaviklearning.online/apt ./" | sudo tee /etc/apt/sources.list.d/terminos.list
sudo apt update && sudo apt install terminos -y
```

Or build and install a local `.deb` using [`cargo-deb`](https://github.com/kornelski/cargo-deb):
```bash
./packaging/apt/build-deb.sh
sudo apt install ./dist/terminos_*.deb -y
```

### 2. Arch Linux / Manjaro (`pacman`)

```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/pacman/add-repo.sh | bash
sudo pacman -Syu terminos
```
Or build locally with [`packaging/pacman/PKGBUILD`](./packaging/pacman/PKGBUILD):
```bash
cd packaging/pacman && makepkg -si
```

### 3. Windows (`winget` & Native GUI Installer Dialog)

```powershell
winget install terminos
# Or upgrade:
winget upgrade terminos
```
Or launch the native Windows Setup GUI (`terminos-setup-x64.exe` from Releases or [`packaging/windows/install.ps1`](./packaging/windows/install.ps1)):
```powershell
.\packaging\windows\install.ps1
```

### 4. Build from Source (`install.sh`)

```bash
git clone https://github.com/parthasdey2304/terminos.git
cd terminos
./install.sh
```

Useful installer flags:
```bash
./install.sh --user                     # Install to ~/.local/bin without sudo
./install.sh --skip-deps --skip-key     # Upgrade binaries/shell hooks while keeping saved key
./uninstall.sh                          # Remove binaries & shell hooks (keep memory/config)
./uninstall.sh --purge                  # Also remove ~/.config/terminos and ~/.local/share/terminos
```

---

## Quick Usage

```bash
# Launch interactive workspace (Stock: Terminos centered hero, bottom composer, keybinds)
terminos
terminos --continue               # Resume the latest session in this directory
terminos stats                    # Inspect tokens, RPM/TPM & live RAM usage
terminos models                   # List all configured multi-provider models
terminos --completions bash       # Generate bash/zsh/fish/powershell completions

# Direct OS commands (also works natively on Windows without WSL!)
ls -la
grep -rn "fn main" src/

# Run built-in security & accessibility audits from CLI or inside interactive mode
terminos /security-scan
terminos /a11y-audit
terminos /status
```

---

## Packaging & Release Layout

- [`packaging/apt/`](./packaging/apt) — Debian `.deb` builder (`build-deb.sh`) & APT repo helper
- [`packaging/pacman/`](./packaging/pacman) — Arch `PKGBUILD`, `.SRCINFO`, and `[terminos]` repo helper
- [`packaging/winget/`](./packaging/winget) — WinGet 1.6 manifests (`Parthasdey.Terminos.*.yaml`) and [notes](./packaging/winget-README.md)
- [`packaging/windows/`](./packaging/windows) — Native WinForms GUI installer (`TerminosSetup.cs`), `install.ps1`, `uninstall.ps1`
- [`.github/workflows/release.yml`](./.github/workflows/release.yml) — Automated multi-OS release builds, APT/Arch repo publishing, and GitHub Pages deployment

---

## Architecture & Knowledge Graph

- Repository knowledge graph and call-flow diagrams are maintained in [`graphify-out/`](./graphify-out) (`graph.html`, `GRAPH_TREE.html`, `terminos-callflow.html`, `GRAPH_REPORT.md`).
- Automated verification suite: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `bash -n`, and `winget validate --manifest packaging\winget`.

---

## Security & Rate-Limit Guarantees

- **Hidden API Key Input & `chmod 600` Storage**: `terminos` disables terminal echo when reading API keys, refuses symlinked credential/config paths, scrubs secrets (`AIza*`, `sk-ant-*`, `sk-*`, `ghp_*`, `Bearer *`) before logging or prompting, and stores keys with `0600` permissions in `~/.config/terminos/credentials`.
- **Built-in `PreToolUse` Guardrails**: Blocks automated writes to `.env`, `.git/config`, and `credentials`, blocks hardcoded secret literals, and blocks destructive remote git commands (`git push --force`).
