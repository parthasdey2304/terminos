<div align="center">

# terminOS

**Secure, low-RAM cross-platform terminal agent for Linux and native Windows (no WSL required), written in Rust and powered by Google Gemini.**

<p>
  <img src="https://img.shields.io/badge/Rust-1.99+-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Linux-apt%20%7C%20pacman%20%7C%20dnf-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Linux" />
  <img src="https://img.shields.io/badge/Windows-Native%20%7C%20WinGet-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/Google%20Gemini-Interactions%20API-8E75B2?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Google Gemini" />
  <img src="https://img.shields.io/badge/SQLite-FTS5%20Memory-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite FTS5" />
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-1f6feb?style=for-the-badge" alt="Apache 2.0 License" />
  </a>
</p>

<p>
  <img src="https://img.shields.io/badge/Release%20Binary-~2.9%20MB-0ea5e9?style=flat-square" alt="Binary Size" />
  <img src="https://img.shields.io/badge/Peak%20RSS-%3C5%20MB%20(%3C50%20MB%20cap)-10b981?style=flat-square" alt="Low RAM" />
  <img src="https://img.shields.io/badge/Shells-bash%20%7C%20zsh%20%7C%20fish%20%7C%20PowerShell-f59e0b?style=flat-square" alt="Supported Shells" />
</p>

</div>

---

## Overview

**terminOS** opens an interactive full-screen workspace (`terminos`) that keeps the **terminOS** header pinned at the top, records every terminal command and output in live session context so Gemini can troubleshoot failures automatically, executes real OS commands directly without wasting API calls, and turns natural-language prompts into exact shell commands—or answers conversational questions directly in blue without unnecessary `echo` wrappers.

On **Windows**, terminOS runs **natively without WSL**: type familiar Linux commands (`ls`, `cat`, `grep`, `mkdir -p`, `rm -rf`, `find`, `head`, `tail`, `wc`, `du`, `which`, `pwd`, `df`, `ps`, `kill`, `export`, etc.) or plain English, and terminOS converts and runs them via native PowerShell.

---

## Tech Stack & Architecture

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| ![Rust](https://img.shields.io/badge/-Rust-000000?style=flat-square&logo=rust&logoColor=white) | `terminos-core` (`opt-level = "z"`, LTO, stripped) | Low-RAM CLI/TUI engine, PTY/console runner, safety gate, rate limiter |
| ![Linux](https://img.shields.io/badge/-POSIX%20%2F%20PTY-4EAA25?style=flat-square&logo=gnubash&logoColor=white) | `terminos`, `/usr/bin` & `/usr/sbin` scanner | Direct binary resolution (`bash`/`posix_openpt`) before calling Gemini |
| ![Windows](https://img.shields.io/badge/-Native%20Windows-0078D4?style=flat-square&logo=windows&logoColor=white) | `win_translate.rs`, VT Console + `TerminosSetup.cs` | Linux-to-PowerShell translation (no WSL) & WinForms GUI installer |
| ![Gemini](https://img.shields.io/badge/-Gemini%20AI-8E75B2?style=flat-square&logo=googlegemini&logoColor=white) | `v1/interactions` (`response_format` JSON schema) | Command synthesis, auto-fix recovery, and blue conversational replies |
| ![SQLite](https://img.shields.io/badge/-SQLite%20FTS5-003B57?style=flat-square&logo=sqlite&logoColor=white) | Bundled SQLite + Porter tokenizer | Chunked long-term recall, prompt history, and 60s RPM/TPM ledger |

---

## Key Features

- **Workspace Alt-Screen + Clean `Ctrl+C` Restore**: Launches inside the terminal's alternate screen buffer with the bold **terminOS** banner pinned at the top; pressing `Ctrl+C` or typing `/exit` restores your original terminal scrollback cleanly with zero leftover clutter.
- **Session-Aware Terminal Context**: Every command you run and its output/exit code inside terminOS are captured into a bounded in-memory session log and live scrollback so asking *"why did that fail?"* immediately sees what you ran.
- **Direct OS Command Check (No Unnecessary API Calls)**:
  - **Linux**: Checks shell builtins (`cd`, `export`, `echo`, etc.) and binaries in `/usr/bin`, `/usr/sbin`, `/bin`, `/sbin`, and `$PATH` before calling Gemini.
  - **Windows (Native, No WSL)**: Translates common Linux commands and pipelines (`ls -la`, `grep -rn`, `cat`, `head`, `tail`, `mkdir -p`, `rm -rf`, `find`, `wc -l`, `du -sh`, `which`, `ps`, `kill`, etc.) or runs Windows/PowerShell commands natively.
- **Smart Conversational Blue Replies (No Extra `echo` Code)**: Conversational messages like `hi` or questions are rendered directly as clean **blue** text without emitting pointless `echo "..."` commands, while action requests generate executable commands.
- **Trackpad & Mouse-Wheel Scrollback**: Supports SGR/X10 mouse wheel (`\x1b[?1000h\x1b[?1006h`) and `PgUp`/`PgDn` scrolling across full TUI output history while staying inside the pinned workspace.
- **Live `/` Slash-Command Autocomplete (`Tab`)**: Typing `/` shows matching commands inline below the prompt with ghost suffix completion; press `Tab` to complete or cycle matches cleanly.
- **Fish-Style History & Case-Insensitive File `Tab` Completion**: Displays compact dim ghost text (capped at 20 chars + `...`) from SQLite history, and completes files/folders **case-insensitively** (`learning` → `Learning/`) with a multi-column Fish-style directory grid on `Tab`.
- **Numbered `history` & `!N` Recall**: Run `history` (or `/history`) to list numbered entries — **green** for direct code/commands (`python main.py`, `bun create vite myapp`) and **blue** for Gemini prompts — and type `!34` + `Enter` to print and run entry #34.
- **VS Code-Style Mouse Hover Tooltips**: Pointing your mouse at any command keyword opens a compact ~40-col tooltip rectangle above it showing 1–2 lines of usage; moving the mouse onto the tooltip expands it with a syntax-colored example and sample output (using built-in docs or Gemini fallback).
- **Safe Screen vs. Memory Clearing (`/clear` vs `/clear-memory`)**: `/clear` clears only the visible terminal workspace while preserving your long-term SQLite memory; `/clear-memory` explicitly erases stored memory chunks.
- **Ultra-Low Memory Footprint (<50 MB RAM)**: Compiled with `opt-level = "z"`, full LTO, and stripped symbols (~2.97 MB binary, `< 15 MB` peak RSS even with 400+ ECC skills indexed via SQLite progressive disclosure).
- **Configurable 4-Mode OpenCode / Antigravity UI (`/ui`)**: Choose `opencode` (default bordered cards + bottom composer + status footer while preserving terminOS's top logo & top-to-bottom stream), `minimal`, `split` (live sidebar for Todos, ECC, MCPs, Modified Files), or `custom` declarative JSON themes (`/ui template <name>`).
- **Antigravity-Style Live Working Phase & AI Todo Checklist**: Displays active model phases (`[Getting info]`, `[Planning]`, `[Working]`, `[Security check]`, `[Commit to GitHub]`) and live todo badges (`{listed}`, `{working}`, `{done}`, `{security check}`, `{commit to GitHub}`, `{failed}`).
- **Multi-Provider Models & Per-Provider API Keys (`/model`, `/connect`)**: Supports Google Gemini, Anthropic Claude, OpenAI, OpenRouter, Ollama, and custom OpenAI-compatible endpoints with per-provider `0600` credentials and `/model add`.
- **Hybrid Agent Loop (`PLAN` vs `BUILD`)**: Direct shell commands execute instantaneously with zero API calls; natural language and `/workflows` run a multi-turn tool-calling agent (`read_file`, `write_file`, `edit_file`, `glob`, `grep`, `run_command`, `todo_write`, `load_skill`, `run_subagent`, `mcp_call`).
- **Pure-Rust ECC Auto-Discovery, Hooks & Lazy MCP Client**: Automatically indexes skills, rules, agents, and workflows from `.agents/`, `.claude/`, `.gemini/`, `~/.gemini/config/plugins/ecc/`, and `~/.config/terminos/` into SQLite; enforces native Rust `PreToolUse`/`PostToolUse` guardrails (`/hooks`); and connects to stdio/HTTP MCP servers lazily (`/mcp`).
- **Built-in TDD, Security Audit, A11y & Eval Harness**: Run `/plan`, `/orch-add-feature`, `/tdd`, `/build-fix`, `/code-review`, `/security-scan` (zero-skip audit), `/a11y-audit` (WCAG 2.2 AA), `/eval` (`pass@1`, `pass@k`, `pass^k`), and `/pr`.
- **Two Permission Modes (`/access`)**:
  1. **Ask (`Y/N`)** *(default)* — Auto-executes normal workspace commands; prompts `[y/N]` for destructive, privileged, or outside-CWD commands (`rm -rf`, `sudo`, `dd`, `mkfs`, `Remove-Item -Recurse -Force`, `diskpart`, `reg delete`, etc.).
  2. **Auto Pilot** — Executes all generated commands directly without `[y/N]` prompts.
- **Tiny Chunked Long-Term Memory & One-Shot Auto-Fix**: Persists compact FTS5 episodes (`<= 260` chars/chunk, up to `1200` chars recalled) and passes compact command errors back to Gemini for a single safety-gated recovery attempt.

---

## Curated Gemini Models (`/model`)

Only these 3 models are exposed by default, with persistent cross-process sliding-window rate enforcement (`60s` window in SQLite, editable in config):

| # | Model Name | API Model ID | `thinking_level` | Default RPM | Default TPM |
| :---: | :--- | :--- | :---: | :---: | :---: |
| **1** | **Gemini 3.5 Flash lite** *(default)* | `gemini-3.5-flash-lite` | `minimal` | `15` | `250,000` |
| **2** | **Gemini 3.8 Flash** | `gemini-3.8-flash` | `low` | `5` | `250,000` |
| **3** | **Gemini 4 Hydrogen** | `gemini-4-hydrogen` | `low` | `5` | `250,000` |

---

## Installation (`apt`, `pacman`, `winget`, Windows GUI, or Source)

### 1. Debian / Ubuntu (`apt`)

Add the GPG-signed APT repository and install `terminos`:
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

During `sudo apt install terminos -y`, the package displays the **terminOS** banner, creator attribution (`parthasdey2304`), and securely prompts (with hidden input) for your Gemini API key—saving it to `~/.config/terminos/credentials` (`chmod 600`), or prompting on first run if skipped.

Or build and install a local `.deb` using [`cargo-deb`](https://github.com/kornelski/cargo-deb):
```bash
./packaging/apt/build-deb.sh
sudo apt install ./dist/terminos_*.deb -y
```

### 2. Arch Linux / Manjaro (`pacman`)

Add the `[terminos]` repository and install via `pacman`:
```bash
curl -fsSL https://raw.githubusercontent.com/parthasdey2304/terminos/main/packaging/pacman/add-repo.sh | bash
sudo pacman -S terminos
```
Or build locally with [`packaging/pacman/PKGBUILD`](./packaging/pacman/PKGBUILD):
```bash
cd packaging/pacman && makepkg -si
```

### 3. Windows (`winget` & Native GUI Installer Dialog)

Install with `winget`:
```powershell
winget install terminos
```
Or run the native Windows GUI Setup Dialog (`terminos-setup-x64.exe` from Releases or [`packaging/windows/install.ps1`](./packaging/windows/install.ps1)):
- Choose custom install directory (`Browse...`, defaults to `%LOCALAPPDATA%\Terminos\bin`)
- Optionally enter & mask-save your Gemini API key (`%APPDATA%\terminos\credentials`)
- Toggle **Add to PATH**, **Desktop Shortcut**, and **Autostart when turning on Windows** (`HKCU\...\Run\Terminos`)
- Clean one-click **Uninstall** button (`winget uninstall terminos` or `packaging\windows\uninstall.ps1`)

```powershell
# Launch the interactive Windows Setup GUI from source
.\packaging\windows\install.ps1
```

### 4. Build from Source on Linux (`install.sh`)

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

## Usage & Slash Commands

```bash
# Interactive OpenCode-style workspace (alt-screen, mouse scroll, Tab suggestions)
terminos

# Direct Linux commands (also works natively on Windows without WSL!)
ls -la
grep -rn "fn main" src/

# Natural language prompts & one-shot execution
terminos can you please make the 2 files bashfile.sh and hello.sh into executables
```

| Command | Action |
| :--- | :--- |
| `/plan` / `/build` | Switch between read-only `PLAN` (Gate 1 approval) and `BUILD` mode (`Ctrl+P` toggles) |
| `/ui` | Switch UI layout (`opencode`, `minimal`, `split`, `custom <name>`, `template <name>`, `contrast`) |
| `/model` / `/connect` | Switch/add models across Gemini, Anthropic, OpenAI, OpenRouter, Ollama & save `0600` keys |
| `/access` | Toggle `Ask (Y/N)` vs `Auto Pilot` |
| `/plugin` / `/skill` / `/rule` / `/agent` / `/workflow` | Search, load, add, or toggle ECC plugins, skills, rules, subagents & workflows |
| `/hooks` / `/mcp` | Inspect/toggle lifecycle hooks and manage stdio/HTTP MCP servers |
| `/tdd` / `/build-fix` / `/code-review` / `/orch-add-feature` | Run ECC TDD, build verification, code review & feature pipelines |
| `/security-scan` / `/a11y-audit` / `/eval` / `/pr` | Zero-skip security audit, WCAG 2.2 AA check, `pass@k`/`pass^k` evals & PR flow |
| `/status` / `/compact` | Show active provider, model, ECC/MCP stats, or compact context |
| `/memory [query]` / `/history` | Inspect/search FTS5 memory or numbered history (`!N` recall) |
| `/clear` / `/clear-memory` | Clear visible screen workspace (keeps memory) or erase persisted memory |
| `/help` / `/exit` / `Ctrl+C` | Show help or exit workspace cleanly and restore original terminal screen |

---

## Packaging & Release Layout

- [`packaging/apt/`](./packaging/apt) — Debian `.deb` builder (`build-deb.sh`) & APT repo helper
- [`packaging/pacman/`](./packaging/pacman) — Arch `PKGBUILD`, `.SRCINFO`, and `[terminos]` repo helper
- [`packaging/winget/`](./packaging/winget) — WinGet 1.6 manifests (`Parthasdey.Terminos.*.yaml`) and [notes](./packaging/winget-README.md)
- [`packaging/windows/`](./packaging/windows) — Native WinForms GUI installer (`TerminosSetup.cs`), `install.ps1`, `uninstall.ps1`
- [`.github/workflows/release.yml`](./.github/workflows/release.yml) — Automated multi-OS release builds + APT/Arch repo publishing

---

## Architecture & Knowledge Graph

- Repository knowledge graph and call-flow diagrams are maintained in [`graphify-out/`](./graphify-out) (`graph.html`, `GRAPH_TREE.html`, `terminos-callflow.html`, `GRAPH_REPORT.md`).
- Automated verification suite: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `bash -n`, and `winget validate --manifest packaging\winget`.

---

## Security & Rate-Limit Guarantees

- **Hidden API Key Input & `chmod 600` Storage**: Both `debian/postinst` and `terminos` disable terminal echo when reading your Gemini API key, refuse symlinked credential paths, drop privileges when run under `sudo`, and store keys with `0600` permissions in `~/.config/terminos/credentials`.
- **Automatic Secret Redaction**: API keys, tokens, and `GEMINI_API_KEY` environment strings are redacted before session context is sent to Gemini or saved to SQLite.
- **Hard Rate-Limit Enforcement**: Persistent 60-second sliding-window RPM/TPM checks in SQLite ensure `terminos` stays strictly within your configured model limits (`15 RPM` / `250k TPM` for Gemini 3.5 Flash lite, `5 RPM` / `250k TPM` for Gemini 3.8 Flash and Gemini 4 Hydrogen).

---

## License

Licensed under the [Apache License 2.0](./LICENSE).
