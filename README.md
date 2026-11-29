# Terminos

Secure, low-RAM Linux terminal agent written in Rust and powered by Gemini.

## Features
- **Direct Command Execution**: Translates natural-language requests into exact POSIX/bash commands and executes them directly without verbose filler.
- **Masculine Terminal Styling & Logo**: Steel-blue, slate, cyan, emerald, and amber palette (`NO_COLOR` respected).
- **Security Gate & `/access` Modes**:
  1. `Ask (Y/N)` *(default)*: Auto-executes normal commands; prompts `[y/N]` before high-risk or destructive operations (`rm -rf`, `sudo`, `dd`, `mkfs`, `curl | sh`, outside-CWD writes).
  2. `Auto Pilot`: Executes all commands directly without `[y/N]` prompts.
- **PTY Color & Interactive Tool Support**: Executes commands with a real PTY on interactive terminals so `git`, `bun`, `npm`, `vite`, `ls`, and `grep` preserve native colors and interactive prompts.
- **3 Curated Gemini Models (`/model`)**:
  1. `Gemini 3.5 Flash lite` (`gemini-3.5-flash-lite`) — Default (`15 RPM`, `250K TPM`)
  2. `Gemini 3.8 Flash` (`gemini-3.8-flash`) — (`5 RPM`, `250K TPM`)
  3. `Gemini 4 Hydrogen` (`gemini-4-hydrogen`) — (`5 RPM`, `250K TPM`)
- **Persistent Sliding-Window Rate Limiter**: Enforces per-model RPM and TPM across invocations (editable in `~/.config/terminos/config.json`).
- **Tiny Chunked SQLite FTS5 Memory**: Stores actions, compact outputs, errors, and auto-fixes in small bounded chunks (`<= 260` chars/chunk, `<= 1200` chars recalled) so week-old context stays searchable without bloating the prompt.
- **Auto-Fix Retry**: On non-zero exit code, attempts one AI-generated fix (including remaining steps) gated by safety checks and RPM/TPM limits.

## Installation

Supports Debian/Ubuntu (`apt-get`), Fedora/RHEL (`dnf`/`yum`), Arch (`pacman`), openSUSE (`zypper`), and Alpine (`apk`). Installs missing build dependencies and Rust (`rustup`) automatically, prompts for `sudo` password when needed, builds `terminos-core`, installs the `terminos` bash entrypoint, and securely stores your Gemini API key in `~/.config/terminos/credentials` (`0600`) across bash, zsh, and fish.

```bash
./install.sh
```

To uninstall:

```bash
./uninstall.sh
```

## Usage

```bash
terminos can you please make the 2 files bashfile.sh and hello.sh into executables
terminos please create an app over here using vite fine??
terminos /model
terminos /access
terminos /status
terminos /memory
terminos          # interactive mode with logo
```
