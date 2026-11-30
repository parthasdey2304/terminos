<div align="center">

# Terminos

**Secure, low-RAM Linux terminal agent written in Rust and powered by Google Gemini.**

<p>
  <img src="https://img.shields.io/badge/Rust-1.99+-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/GNU%20Bash-Entrypoint-4EAA25?style=for-the-badge&logo=gnubash&logoColor=white" alt="Bash" />
  <img src="https://img.shields.io/badge/Linux-Debian%20%7C%20Fedora%20%7C%20Arch%20%7C%20openSUSE%20%7C%20Alpine-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Linux" />
  <img src="https://img.shields.io/badge/Google%20Gemini-Interactions%20API-8E75B2?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Google Gemini" />
  <img src="https://img.shields.io/badge/SQLite-FTS5%20Memory-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite FTS5" />
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-Apache--2.0-1f6feb?style=for-the-badge" alt="Apache 2.0 License" />
  </a>
</p>

<p>
  <img src="https://img.shields.io/badge/Release%20Binary-~2.9%20MB-0ea5e9?style=flat-square" alt="Binary Size" />
  <img src="https://img.shields.io/badge/Peak%20RSS-~4.2%20MB-10b981?style=flat-square" alt="Low RAM" />
  <img src="https://img.shields.io/badge/Shells-fish%20%7C%20bash%20%7C%20zsh-f59e0b?style=flat-square" alt="Supported Shells" />
</p>

</div>

---

## Overview

**Terminos** turns natural-language instructions directly into POSIX/bash commands and executes them in your terminal—without conversational clutter. Built with a stripped LTO Rust core (`terminos-core`) and a lightweight Bash entrypoint (`terminos`), it stays fast and memory-frugal while persisting compact, searchable long-term memory and strict per-model Gemini rate limits.

```bash
$ terminos can you please make the 2 files bashfile.sh and hello.sh into executables
chmod +x bashfile.sh
chmod +x hello.sh
```

---

## Tech Stack & Icons

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| ![Rust](https://img.shields.io/badge/-Rust-000000?style=flat-square&logo=rust&logoColor=white) | `terminos-core` (`opt-level = "z"`, LTO, stripped) | Low-RAM CLI engine, PTY runner, safety gate, rate limiter |
| ![Bash](https://img.shields.io/badge/-Bash-4EAA25?style=flat-square&logo=gnubash&logoColor=white) | `terminos`, `install.sh`, `uninstall.sh` | Cross-distro installer, masked key setup, shell wrapper |
| ![Gemini](https://img.shields.io/badge/-Gemini%20AI-8E75B2?style=flat-square&logo=googlegemini&logoColor=white) | `v1/interactions` (`response_format` JSON schema) | Structured command & auto-fix generation |
| ![SQLite](https://img.shields.io/badge/-SQLite%20FTS5-003B57?style=flat-square&logo=sqlite&logoColor=white) | Bundled SQLite + Porter tokenizer | Chunked long-term recall & persistent 60s RPM/TPM ledger |
| ![Shells](https://img.shields.io/badge/-fish%20%7C%20zsh%20%7C%20bash-1f2937?style=flat-square&logo=gnu&logoColor=white) | Shell integration | Enter-key prompt quoting in `fish`, `noglob` in `zsh`, env loading |

---

## Core Features

- **Zero-Prose Direct Execution**: Outputs the generated shell commands in bold masculine ANSI styling (`steel`, `cyan`, `slate`, `emerald`, `amber`, respecting `NO_COLOR`) and executes them directly.
- **Real PTY Color & Interactive Tools**: Runs commands inside a pseudo-terminal (`posix_openpt`) on interactive terminals so `git`, `bun`, `npm`, `vite`, `ls`, and `grep` preserve native colors and interactive prompts.
- **Unquoted Prompt Safety (`fish` / `zsh`)**: Handles unquoted special characters like `??`, `*`, `'`, and `$` smoothly (e.g., `terminos please create an app over here using vite fine??`) via shell integration in `fish` and `noglob` in `zsh`.
- **Two Permission Modes (`/access`)**:
  1. **Ask (`Y/N`)** *(default)* — Auto-executes normal workspace commands; prompts `[y/N]` for destructive, privileged, or outside-CWD commands (`rm -rf`, `sudo`, `dd`, `mkfs`, `curl | sh`, `find -delete`, `>|` outside CWD, etc.).
  2. **Auto Pilot** — Executes all generated commands directly without `[y/N]` prompts.
- **Tiny Chunked Long-Term Memory**: Records compact episodes (`action`, `output`, `error`, `fix`) in small bounded chunks (`<= 260` chars/chunk, up to `1200` chars recalled via FTS5) so weeks-old fixes and tool preferences stay searchable without inflating prompt tokens.
- **One-Shot Auto-Fix Retry**: On a non-zero exit code, passes the compact error and remaining unexecuted commands to Gemini for one safety-gated recovery attempt.
- **System & Git Awareness**: Injects a compact snapshot (`os`, `arch`, `cwd`, `git` branch/repo state, available tools like `git`/`bun`/`node`/`cargo`, and shallow directory entries) on each call.

---

## Curated Gemini Models (`/model`)

Only these 3 models are exposed by default, with persistent cross-process sliding-window rate enforcement (`60s` window in SQLite, editable in `~/.config/terminos/config.json`):

| # | Model Name | API Model ID | `thinking_level` | Default RPM | Default TPM |
| :---: | :--- | :--- | :---: | :---: | :---: |
| **1** | **Gemini 3.5 Flash lite** *(default)* | `gemini-3.5-flash-lite` | `minimal` | `15` | `250,000` |
| **2** | **Gemini 3.8 Flash** | `gemini-3.8-flash` | `low` | `5` | `250,000` |
| **3** | **Gemini 4 Hydrogen** | `gemini-4-hydrogen` | `low` | `5` | `250,000` |

---

## Cross-Distro Installation

`install.sh` automatically detects your Linux family (`apt-get` for Debian/Ubuntu, `dnf`/`yum` for Fedora/RHEL/CentOS, `pacman` for Arch/Manjaro, `zypper` for openSUSE, `apk` for Alpine), installs missing build dependencies and Rust (`rustup`) if needed, builds the release binary, prompts securely for your Gemini API key (masked input, stored at `~/.config/terminos/credentials` with `0600`), and configures `fish`, `bash`, and `zsh`.

```bash
git clone https://github.com/parthasdey2304/terminos.git
cd terminos
./install.sh
```

Useful installer flags:
```bash
./install.sh --user                     # Install to ~/.local/bin without sudo
./install.sh --skip-deps --skip-key     # Upgrade binaries/shell hooks while keeping saved key
```

Uninstall cleanly:
```bash
./uninstall.sh                          # Remove binaries & shell hooks (keep memory/config)
./uninstall.sh --purge                  # Also remove ~/.config/terminos and ~/.local/share/terminos
```

---

## Usage

```bash
# One-shot commands
terminos can you please make the 2 files bashfile.sh and hello.sh into executables
terminos please create an app over here using vite fine??

# Model & permission controls
terminos /model              # Switch between the 3 Gemini models (1-3)
terminos /access             # Switch between 1) Ask (Y/N) and 2) Auto Pilot

# Inspection & interactive REPL
terminos /status             # Active model, access mode, RPM/TPM usage, DB stats
terminos /memory [query]     # Inspect or search chunked long-term memory
terminos /clear              # Clear the terminal screen
terminos /clear-memory       # Clear stored memory chunks
terminos                     # Launch interactive mode with Terminos logo
```

---

## Architecture & Knowledge Graph

- Repository knowledge graph and call-flow diagrams are maintained in [`graphify-out/`](./graphify-out) (`graph.html`, `GRAPH_TREE.html`, `terminos-callflow.html`, `GRAPH_REPORT.md`).
- Automated verification suite: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`14` unit + `7` integration tests), and `bash -n install.sh uninstall.sh terminos`.

---

## License

Licensed under the [Apache License 2.0](./LICENSE).
