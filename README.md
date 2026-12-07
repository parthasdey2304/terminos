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
  <img src="https://img.shields.io/badge/Peak%20RSS-~9.2%20MB%20(%3C50%20MB%20cap)-10b981?style=flat-square" alt="Low RAM" />
  <img src="https://img.shields.io/badge/Shells-bash%20%7C%20zsh%20%7C%20fish%20%7C%20PowerShell-f59e0b?style=flat-square" alt="Supported Shells" />
</p>

<p>
  <a href="https://terminos.vastaviklearning.online/">Documentation</a> &middot;
  <a href="https://terminos.vastaviklearning.online/slash-commands.html">Slash Commands Reference</a> &middot;
  <a href="https://terminos.vastaviklearning.online/releases.html">Releases &amp; Changelogs</a> &middot;
  <a href="#installation--updating-apt-pacman-winget-windows-gui-or-source">Install / Upgrade</a>
</p>

<img src="./docs/screenshots/01-home-stock-terminos.png" alt="terminOS Stock Landing Screen in WSL HOME" />

</div>

---

## Overview

**terminOS** is a pure-Rust agentic coding harness and interactive terminal workspace (`opt-level = "z"`, full LTO, stripped). Running comfortably around `~9–11 MB` RSS (`< 50 MB` strict envelope), its **Stock: Terminos** default UI centers a two-tone `TERMINOS` hero on your terminal's **native transparent background** (never forcing a pitch-black canvas) and pins a minimal bottom composer bar with:

- **Right-aligned user message bubbles** (flush-right with purple/cyan accent bar and dynamic width-aware wrapping with zero duplicate `terminos>` echo) and **scrollable left-aligned AI responses**.
- **Dual-input split-pane subagent terminals** (`Ctrl+\`, `Ctrl+]`, `Ctrl+G`, clickable tabs, mouse-drag `│` resize, child subagent spawning, and shared `10 RPM` cap) where **both** the left composer (`Ask anything...`) and the right black subagent pane input stay live and interactive.
- **Upward fuzzy slash autocomplete & command palettes** (`/` + subsequence fuzzy matching like `/clearm` → `/clear-memory`, plus `Ctrl+P` Command Palette and `Ctrl+X` leader chords) that never distort composer alignment.
- **5 UI layouts** (`Stock: Terminos`, `OpenCode`, `Minimal`, `Split Pane` sidebar, and custom JSON templates) + **5 surface themes** (`/themes`).
- **3 safety-gated agent modes** (`Plan`, `Build`, `System Design`) cycled live via `Shift+Tab`, backed by `PreToolUse` / `PostToolUse` / `Stop` hooks, per-provider `0600` credentials, SQLite FTS5 progressive-disclosure skills/plugins/rules, turn `/undo` & `/redo`, `/diff` viewer, lazy MCP servers (`0 MB` idle RAM), `/security-scan`, `/a11y-audit`, and `pass@k` / `pass^k` evaluations.
- **Native Windows without WSL**: automatically translates common Linux commands (`ls`, `cat`, `grep`, `mkdir -p`, `rm -rf`, `find`, `head`, `tail`, `wc`, `du`, `which`, `pwd`, `df`, `ps`, `kill`, etc.) to native PowerShell or delegates natural language to your active LLM.

---

## Visual Tour: All Terminal Pages & Features (WSL `$HOME` Route)

> Every screenshot below was captured live from `terminos` running inside the WSL `$HOME` route (`/home/partha` / `~/terminos-demo`). For the interactive searchable & filterable reference table of all commands, visit **[Slash Commands Reference](https://terminos.vastaviklearning.online/slash-commands.html)**.

### 1. Stock Composer, Upward Slash Autocomplete, Fuzzy Match & `Ctrl+P` Command Palette
Typing `/` opens an upward-growing `SLASH COMMANDS` palette directly above the composer without pushing lines downward, and typing partial characters such as `/clearm` immediately fuzzy-matches `/clear-memory`. Pressing `Ctrl+P` opens the full interactive Command Palette.

| `/` Upward Slash Autocomplete | `/clearm` Fuzzy Subsequence Match | `Ctrl+P` Fuzzy Command Palette |
| :---: | :---: | :---: |
| ![Upward Slash Autocomplete](./docs/screenshots/02-slash-autocomplete.png) | ![Fuzzy Match /clearm -> /clear-memory](./docs/screenshots/03-slash-fuzzy-clearm.png) | ![Ctrl+P Command Palette](./docs/screenshots/04-command-palette-ctrl-p.png) |

---

### 2. Right-Aligned User Bubbles & Scrollable Markdown Conversation
User prompts align flush-right against the `┃` accent bar at any pane width while AI working phase banners (`[Getting info]`, `[Planning]`, `[Thinking]`, `[Done]`), Todo checklists, headings, bullets, and fenced `~~~sql` / ```` ```rust ```` syntax-highlighted code blocks stream on the left inside the scrollable pane above the composer.

![Scrollable Chat with Right-Aligned User Bubble and SQL Markdown Highlighting](./docs/screenshots/05-chat-right-bubble-markdown.png)

---

### 3. Live Dual-Input Split-Pane Subagent Terminal (`Ctrl+\`, `Ctrl+]`, `Ctrl+G`, Mouse Drag)
Spawning parallel or nested subagents (`/subagent parallel ...`, `/agent run ...`, `run_subagent`, `spawn_subagents`) opens a resizable black terminal pane on the right with:
- **Both panes interactive simultaneously**: Left keeps `Ask anything...` + live subagent activity status; right renders clickable subagent tabs (`explorer-1`, `deep-coder-0`, child tabs), shared `10 RPM` countdowns, and a dedicated `<tab>> Message <tab>... (click or Ctrl+G)` bottom input box.
- **Mouse & keyboard control**: Click any tab or input box, drag `│` with the mouse (or press `Alt+Left`/`Alt+Right` or `Ctrl+Left`/`Ctrl+Right`) to resize, scroll each pane independently with the mouse wheel, press **`Ctrl+G`** to toggle left/right input focus, **`Ctrl+]`** to cycle tabs, and **`Ctrl+\`** to toggle the split pane.

![Live Dual-Input Split-Pane Subagent Terminal](./docs/screenshots/06-split-pane-subagents.png)

---

### 4. UI Layouts (`/ui`) & Configuration Screens (`/settings`, `/themes`, `/model`, `/access`)
Switch layouts on the fly with `/ui terminos`, `/ui opencode`, `/ui split`, `/ui minimal`, or `/ui custom <name>`, customize surface themes with `/themes`, pick providers with `/model`, toggle permissions with `/access`, or edit everything in `/settings`:

| `/ui opencode` (Cards & Status Bar) | `/ui split` (Workspace Sidebar) | `/ui minimal` (Compact Stream) |
| :---: | :---: | :---: |
| ![UI OpenCode](./docs/screenshots/07-ui-opencode.png) | ![UI Split Sidebar](./docs/screenshots/08-ui-split-sidebar.png) | ![UI Minimal](./docs/screenshots/09-ui-minimal.png) |

| `/settings` (Interactive Preferences) | `/themes` (Surface Presets) | `/model` (Multi-Provider Selector) | `/access` (Ask Y/N vs Auto Pilot) |
| :---: | :---: | :---: | :---: |
| ![Settings Page](./docs/screenshots/10-settings-page.png) | ![Themes Page](./docs/screenshots/11-themes-page.png) | ![Model Page](./docs/screenshots/12-model-page.png) | ![Access Mode Picker](./docs/screenshots/19-access-page.png) |

---

### 5. Diff Viewer (`/diff`), System Design (`/system-design`), Security & Evaluations
Run git-aware colorized diffs (`/diff`, `/undo`, `/redo`), launch the Senior System Design Expert (`/system-design` with automatic pre-design `/security-scan` + Fundamentals Graph + Gate 1 `[y/N]`), run zero-skip static security & WCAG 2.2 AA audits (`/security-scan`, `/a11y-audit`), and measure reliability across `k` trials (`/eval init`, `/eval run`):

| `/diff` Colorized Pager | `/system-design` & Gate 1 | `/security-scan` & `/a11y-audit` | `/eval` (`pass@1` / `pass@k` / `pass^k`) |
| :---: | :---: | :---: | :---: |
| ![Diff Viewer](./docs/screenshots/13-diff-viewer.png) | ![System Design Workflow](./docs/screenshots/14-system-design.png) | ![Security & A11y Audits](./docs/screenshots/15-security-and-a11y.png) | ![Eval Harness Report](./docs/screenshots/16-eval-harness.png) |

---

### 6. Plugins, Skills, Rules, MCP, Hooks, Sessions, Telemetry & Help
All slash outputs (`/mcp list`, `/hooks list`, `/plugin list`, `/skill list`, `/rule list`, `/agent list`, `/workflow list`, `/stats`, `/history`, `/timeline`, `/session list`, `/memory`, `/stash`, `/clear-memory`, `/compact`, `/status`, `/btw`, `/rate-limit`, and `/help`) stay cleanly rendered inside your scrollable Stock view:

| `/mcp`, `/hooks`, `/plugin`, `/skill` | `/stats`, `/history`, `/timeline` | `/rate-limit`, `/plan`, `/build`, `/btw` | `/session`, `/memory`, `/stash`, `/clear-memory` |
| :---: | :---: | :---: | :---: |
| ![MCP, Hooks, Plugins, Skills](./docs/screenshots/17-ecc-mcp-hooks.png) | ![Stats, History, Timeline](./docs/screenshots/18-status-stats-timeline.png) | ![Plan, Build, Rate-Limit, BTW](./docs/screenshots/20-plan-build-btw.png) | ![Sessions, Memory, Stash, Compact](./docs/screenshots/21-session-memory-stash.png) |

| `/help` Full In-Terminal Overview | `/status`, `/rule`, `/agent`, `/workflow` |
| :---: | :---: |
| ![Help Overview](./docs/screenshots/22-help-overview.png) | ![Status and Registry Listings](./docs/screenshots/23-status-rule-agent-workflow.png) |

---

## Complete Slash Commands Reference (WSL `$HOME` Route)

Open the interactive searchable table with side-by-side output screenshots in your browser via the **Slash Commands** navbar tab on GitHub Pages: **[`slash-commands.html`](https://terminos.vastaviklearning.online/slash-commands.html)** — or right inside WSL `$HOME` via `cd ~ && terminos`, typing `/` (or fuzzy `/clearm`), pressing `Ctrl+P`, or running `terminos /help`:

| Category | Commands | Shortcut / Alias | WSL `$HOME` Example |
| :--- | :--- | :--- | :--- |
| **Palettes & Discovery** | `/`, `/clearm` (fuzzy), `/help` | `Ctrl+P`, `Tab` / `Enter` | `cd ~ && terminos` → type `/clearm` |
| **UI, Modes & Settings** | `/settings`, `/ui`, `/themes`, `/plan`, `/build`, `/system-design`, `/access` | `Shift+Tab`, `Ctrl+X a`, `Ctrl+X t` | `terminos /ui split` · `/system-design` |
| **Models & Keys** | `/model`, `/connect`, `/rate-limit` | `F2` / `Shift+F2`, `Ctrl+X m`, `/rpm` | `/model add ollama qwen2.5-coder:14b` |
| **Subagents & Split Pane** | `/subagent`, `/agent` | `Ctrl+\`, `Ctrl+]`, `Ctrl+G`, Drag `│` | `/subagent parallel coder@c0:task \| exp@e1:task` |
| **Sessions & Navigation** | `/new`, `/session`, `/stats`, `/timeline`, `/history`, `!N`, `/stash`, `/btw`, `/editor`, `/copy`, `/init` | `Ctrl+X n/l/s/g/e/y`, `Ctrl+O`, `Ctrl+S`, `Ctrl+J` | `/session list` · `/history` · `!1` · `/btw question` |
| **Diffs & Undo** | `/diff`, `/undo`, `/redo` | `Ctrl+X d`, `Ctrl+X u`, `Ctrl+X r` | `cd ~/terminos-demo && /diff` |
| **Plugins, Skills & MCP** | `/plugin`, `/skill`, `/rule`, `/workflow`, `/hooks`, `/mcp` | SQLite FTS5 Progressive Index | `/mcp list` · `/hooks list` · `/skill list` |
| **Verification & Evals** | `/orch-add-feature`, `/tdd`, `/build-fix`, `/code-review`, `/security-scan`, `/a11y-audit`, `/eval`, `/pr` | Zero-Skip Audit & `pass@k` | `/security-scan` · `/eval run baseline` |
| **Memory & System** | `/status`, `/memory`, `/clear`, `/clear-memory`, `/compact`, `/exit`, `/quit` | `Ctrl+X c` | `cd ~ && terminos /status` · `/clear-memory` |

---

## Keybindings & Composer Shortcuts (`Stock: Terminos`)

- **`Shift+Tab`** (or `Ctrl+X a`) — Cycle agent mode (`Plan` → `Build` → `System Design`) inline in the composer
- **`Ctrl+P`** / **`/`** — Open the upward fuzzy Command Palette or live slash-command autocomplete (supports subsequence matching like `/clearm` → `/clear-memory`)
- **`Ctrl+X <key>` Leader Chords** — `m` (`/model`), `n` (`/new`), `l` (`/session list`), `u` (`/undo`), `r` (`/redo`), `d` (`/diff`), `e` (`/editor`), `c` (`/compact`), `s` (`/stats`), `t` (`/themes`), `y` (`/copy`), `g` (`/timeline`)
- **`F2` / `Shift+F2`** — Cycle recently used models forward/backward
- **`Ctrl+J` / `Shift+Enter` / `Alt+Enter`** — Multi-line prompt composition inside the bottom composer; **`Ctrl+S`** / `/stash` to stash & restore drafts; **`Ctrl+O`** to list recent sessions
- **`Ctrl+\` / `Ctrl+]` / `Ctrl+G` & Mouse Drag `│`** — Toggle the right-hand black subagent pane, cycle subagent tabs, toggle keyboard focus between Left Composer and Right Subagent Input (`Ctrl+G` or mouse click), drag `│` (or `Alt+Left`/`Alt+Right`, `Ctrl+Left`/`Ctrl+Right`) to resize, and wheel-scroll each pane independently
- **Accessibility & Responsive Word-Wrap**: `/ui contrast` high-contrast mode, `/themes stock-transparent` zero-fill borders, `NO_COLOR` support, text badges paired with all colors, and ANSI-preserving word-wrap down to narrow phone-width terminals

---

## System Design & Architecture

```text
User Input (Left Bottom Composer — always active even during split execution)
  │
  ├──▶ Direct OS Command? (ls, git, cargo, PowerShell, Linux-to-PS)
  │      └──▶ Instant local execution (0 API calls, 0 LLM latency)
  │
  └──▶ Natural Language or /workflow
         └──▶ Agent Loop (PLAN read-only + Gate 1  |  SYSTEM DESIGN + Graph  |  BUILD read/write/exec)
                ├──▶ Multi-Provider Router (Gemini / Anthropic / OpenAI / OpenRouter / Ollama / Custom)
                ├──▶ SQLite Progressive-Disclosure Index (Skills, Rules, Agents, Workflows)
                ├──▶ Built-in Lifecycle Hooks (PreToolUse, PostToolUse, Stop)
                ├──▶ Native Tools (read_file, write_file, edit_file, glob, grep, run_command, todo_write)
                ├──▶ Dual-Input Split Subagents (run_subagent, spawn_subagents, Ctrl+G follow-ups, 10 RPM cap)
                └──▶ Lazy-Spawned MCP Client (stdio / HTTP JSON-RPC 2.0)
```

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Core Engine** | Pure Rust (`terminos-core`, sync `ureq`, `serde_json`) | Multi-turn agent loop, tool execution, diff cards, rate limiter (`~2.97 MB` binary, `< 50 MB` RSS cap) |
| **Markdown & Highlighting** | Pure-Rust Renderer (`markdown.rs`) | Terminal Markdown formatting (`+`/`-`/`*` bullets, headings, links, inline code, `**bold**`, `*italic*`), ```` ``` ```` & ```` ~~~ ```` fenced syntax highlighting (Rust, SQL, JS/TS, Python, Bash, Java, JSON), dynamic word-wrap |
| **UI & Split Panes** | Raw VT / Win32 Console (`theme.rs`, `tui.rs`, `ui.rs`, `subagent.rs`) | 5 UI modes, 5 themes, flush-right user bubbles, upward palettes, draggable subagent split panes with clickable tabs & dual input focus (`Ctrl+G`) |
| **Providers** | Gemini, Anthropic, OpenAI, OpenRouter, Ollama, Custom | Unified adapters with `0600` credentials, `F2` cycling, and sliding-window RPM/TPM limits |
| **Storage & Undo** | Bundled SQLite + FTS5 (`memory.db`) | Chunked FTS5 memory, persistent multi-session history, pre-edit byte snapshots for `/undo`/`/redo`, prompt stash |
| **Security & Hooks** | `hooks.rs`, `safety.rs`, `security_audit.rs` | `PreToolUse` secret/destructive guards, symlink refusal, secret redaction, zero-skip `/security-scan` |
| **MCP Client** | `mcp.rs` (JSON-RPC 2.0 `stdio` & `http`) | Lazy-spawns `stdio` MCP servers (`0 MB` idle RAM) and supports HTTP/SSE MCP endpoints |

---

## Multi-Provider Models (`/model`, `/connect`)

- **Google Gemini**: `gemini-3.5-flash-lite` *(default)*, `gemini-3.8-flash`, `gemini-4-hydrogen`, `gemini-2.5-flash`, `gemini-2.5-pro`
- **Anthropic Claude**: `claude-sonnet-4-20250514`, `claude-opus-4-20250514`, `claude-3-5-haiku-20241022`
- **OpenAI**: `gpt-4o`, `gpt-4.1`, `o3-mini`
- **OpenAI-Compatible**: OpenRouter, Ollama (`qwen2.5-coder:14b`), vLLM, Groq, or any custom base URL via `/model add <provider> <model_id> [base_url]`

---

## Installation & Updating (`apt`, `pacman`, `winget`, Windows GUI, or Source)

### 1. Debian / Ubuntu / WSL2 (`apt`)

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

## Quick Usage in WSL `$HOME` (or Native Windows)

```bash
cd ~ && terminos                        # Launch interactive Stock: Terminos UI in $HOME
terminos --continue                     # Resume the latest session in this directory
terminos /help                          # Show full slash commands & shortcuts reference
terminos /status                        # Check active model, UI, hooks, ECC & MCP counts
terminos stats                          # Inspect tokens, RPM/TPM & live RAM usage
terminos models                         # List all configured multi-provider models
terminos /security-scan                 # Run zero-skip static security audit
terminos /a11y-audit                    # Run WCAG 2.2 AA accessibility audit
terminos --completions bash             # Generate bash/zsh/fish/powershell completions
```

---

## Packaging & Architecture

- [`packaging/apt/`](./packaging/apt) — Debian `.deb` builder (`build-deb.sh`) & APT repo helper
- [`packaging/pacman/`](./packaging/pacman) — Arch `PKGBUILD`, `.SRCINFO`, and `[terminos]` repo helper
- [`packaging/winget/`](./packaging/winget) — WinGet 1.6 manifests (`Parthasdey.Terminos.*.yaml`) and [notes](./packaging/winget-README.md)
- [`packaging/windows/`](./packaging/windows) — Native WinForms GUI installer (`TerminosSetup.cs`), `install.ps1`, `uninstall.ps1`
- [`pages-site/`](./pages-site) — GitHub Pages static web docs (`index.html`, `slash-commands.html`, `releases.html`, `styles.css`)
- [`.github/workflows/release.yml`](./.github/workflows/release.yml) — Automated multi-OS release builds, APT/Arch repo publishing, and GitHub Pages deployment
- [`graphify-out/`](./graphify-out) — Repository knowledge graph and interactive call-flow diagrams (`graph.html`, `terminos-callflow.html`, `GRAPH_REPORT.md`)

---

## Security & Rate-Limit Guarantees

- **Hidden API Key Input & `chmod 600` Storage**: `terminos` disables terminal echo when reading API keys, refuses symlinked credential/config paths, scrubs secrets (`AIza*`, `sk-ant-*`, `sk-*`, `ghp_*`, `Bearer *`) before logging or prompting, and stores keys with `0600` permissions in `~/.config/terminos/credentials`.
- **Built-in `PreToolUse` Guardrails**: Blocks automated writes to `.env`, `.git/config`, and `credentials`, blocks hardcoded secret literals, and blocks destructive remote git commands (`git push --force`).
- **Subagent Rate-Limit Protection**: Enforces a shared `10 RPM` default cap (`/rate-limit [N]`) across main and nested subagent tabs so background research never blows through provider quotas.
