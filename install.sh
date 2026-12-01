#!/usr/bin/env bash
set -euo pipefail

# terminOS Cross-Distro Installer
# Supports Debian/Ubuntu (apt), Fedora/RHEL (dnf/yum), Arch (pacman), openSUSE (zypper), Alpine (apk)

STEEL='\033[1;38;5;33m'
CYAN='\033[1;38;5;39m'
SLATE='\033[38;5;244m'
EMERALD='\033[1;38;5;42m'
AMBER='\033[1;38;5;214m'
CRIMSON='\033[1;38;5;196m'
RESET='\033[0m'

if [[ -n "${NO_COLOR:-}" ]]; then
  STEEL='' CYAN='' SLATE='' EMERALD='' AMBER='' CRIMSON='' RESET=''
fi

PREFIX="/usr/local"
USE_SUDO=1
SKIP_DEPS=0
SKIP_KEY=0
PROVIDED_API_KEY=""
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
  cat <<EOF
terminOS Installer

Usage: ./install.sh [OPTIONS]
  --prefix <dir>      Install prefix (default: /usr/local)
  --user              Install to \$HOME/.local without sudo
  --no-sudo           Do not invoke sudo (fail if root permissions are required)
  --api-key <key>     Provide Gemini API key non-interactively
  --skip-deps         Skip system package dependency checks
  --skip-key          Skip interactive API key prompt
  -h, --help          Show this help
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)
      PREFIX="${2:?missing value for --prefix}"
      shift 2
      ;;
    --user)
      PREFIX="$HOME/.local"
      USE_SUDO=0
      shift
      ;;
    --no-sudo)
      USE_SUDO=0
      shift
      ;;
    --api-key)
      PROVIDED_API_KEY="${2:?missing value for --api-key}"
      shift 2
      ;;
    --skip-deps)
      SKIP_DEPS=1
      shift
      ;;
    --skip-key)
      SKIP_KEY=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      printf '%bUnknown option: %s%b\n' "$CRIMSON" "$1" "$RESET" >&2
      usage >&2
      exit 1
      ;;
  esac
done

log_info() { printf '%b▸%b %s\n' "$CYAN" "$RESET" "$1"; }
log_ok()   { printf '%b✓%b %s\n' "$EMERALD" "$RESET" "$1"; }
log_warn() { printf '%b!%b %s\n' "$AMBER" "$RESET" "$1"; }
log_err()  { printf '%b✗%b %s\n' "$CRIMSON" "$RESET" "$1" >&2; }

print_banner() {
  printf '%b' "$STEEL"
  cat <<'EOF'
 ████████╗███████╗██████╗ ███╗   ███╗██╗███╗   ██╗ ██████╗ ███████╗
 ╚══██╔══╝██╔════╝██╔══██╗████╗ ████║██║████╗  ██║██╔═══██╗██╔════╝
    ██║   █████╗  ██████╔╝██╔████╔██║██║██╔██╗ ██║██║   ██║███████╗
    ██║   ██╔══╝  ██╔══██╗██║╚██╔╝██║██║██║╚██╗██║██║   ██║╚════██║
    ██║   ███████╗██║  ██║██║ ╚═╝ ██║██║██║ ╚████║╚██████╔╝███████║
    ╚═╝   ╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚═╝╚═╝  ╚═══╝ ╚═════╝ ╚══════╝
EOF
  printf '%b %bterminOS Installer — Secure Low-RAM Linux Terminal Agent%b\n' "$RESET" "$SLATE" "$RESET"
  printf ' %bCreator : parthasdey2304 | %bhttps://github.com/parthasdey2304%b\n\n' "$SLATE" "$STEEL" "$RESET"
}

TARGET_USER=""
TARGET_HOME="$HOME"
if [[ "$(id -u)" -eq 0 && -n "${SUDO_USER:-}" && "${SUDO_USER}" != "root" ]]; then
  TARGET_USER="$SUDO_USER"
  if command -v getent >/dev/null 2>&1; then
    _pw_home="$(getent passwd "$TARGET_USER" | cut -d: -f6 || true)"
    if [[ -n "$_pw_home" ]]; then
      TARGET_HOME="$_pw_home"
    fi
  fi
  export HOME="$TARGET_HOME"
fi

run_priv() {
  if [[ "$(id -u)" -eq 0 ]]; then
    "$@"
  elif [[ "$USE_SUDO" -eq 1 ]]; then
    sudo "$@"
  else
    "$@"
  fi
}

run_as_target_user() {
  if [[ -n "$TARGET_USER" && "$(id -u)" -eq 0 ]] && command -v sudo >/dev/null 2>&1; then
    sudo -u "$TARGET_USER" -H "$@"
  else
    "$@"
  fi
}

chown_target_user() {
  if [[ -n "$TARGET_USER" && "$(id -u)" -eq 0 ]]; then
    chown -R "$TARGET_USER:" "$@" 2>/dev/null || chown -R "$TARGET_USER" "$@" 2>/dev/null || true
  fi
}

ensure_sudo_if_needed() {
  local need_priv="$1"
  if [[ "$need_priv" -eq 0 || "$(id -u)" -eq 0 ]]; then
    return 0
  fi
  if [[ "$USE_SUDO" -eq 0 ]]; then
    log_err "Root privileges required, but --no-sudo/--user was specified."
    exit 1
  fi
  if ! command -v sudo >/dev/null 2>&1; then
    log_err "sudo is required to install system packages or write to $PREFIX."
    exit 1
  fi
  log_info "Administrator privileges required — please enter your sudo password:"
  sudo -v
}

detect_distro_family() {
  local id="" id_like=""
  local os_release="${TERMINOS_OS_RELEASE_FILE:-/etc/os-release}"
  if [[ -r "$os_release" ]]; then
    # shellcheck disable=SC1090
    . "$os_release"
    id="${ID:-}"
    id_like="${ID_LIKE:-}"
  fi

  local combined="${id} ${id_like}"
  if [[ -z "${TERMINOS_OS_RELEASE_FILE:-}" ]]; then
    if command -v apt-get >/dev/null 2>&1; then
      printf 'debian\n'
      return
    elif command -v dnf >/dev/null 2>&1; then
      printf 'fedora\n'
      return
    elif command -v yum >/dev/null 2>&1; then
      printf 'yum\n'
      return
    elif command -v pacman >/dev/null 2>&1; then
      printf 'arch\n'
      return
    elif command -v zypper >/dev/null 2>&1; then
      printf 'suse\n'
      return
    elif command -v apk >/dev/null 2>&1; then
      printf 'alpine\n'
      return
    fi
  fi

  if [[ "$combined" =~ (debian|ubuntu|mint|pop|kali|raspbian) ]]; then
    printf 'debian\n'
  elif [[ "$id" == "centos" ]]; then
    printf 'yum\n'
  elif [[ "$combined" =~ (fedora|rhel|rocky|alma) ]]; then
    printf 'fedora\n'
  elif [[ "$combined" =~ (arch|manjaro|endeavouros|cachyos) ]]; then
    printf 'arch\n'
  elif [[ "$combined" =~ (suse|opensuse|sles) ]]; then
    printf 'suse\n'
  elif [[ "$combined" =~ alpine ]]; then
    printf 'alpine\n'
  else
    printf 'unknown\n'
  fi
}

deps_missing() {
  local cmd
  for cmd in curl make; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
      return 0
    fi
  done

  local c_compiler=""
  for cmd in cc gcc clang; do
    if command -v "$cmd" >/dev/null 2>&1; then
      c_compiler="$cmd"
      break
    fi
  done
  if [[ -z "$c_compiler" ]]; then
    return 0
  fi
  if ! printf '#include <stdio.h>\nint main(void){return 0;}\n' | "$c_compiler" -x c - -o /dev/null >/dev/null 2>&1; then
    return 0
  fi

  if ! command -v pkg-config >/dev/null 2>&1 && ! command -v pkgconf >/dev/null 2>&1; then
    return 0
  fi

  if [[ ! -f /etc/ssl/certs/ca-certificates.crt && ! -f /etc/pki/tls/certs/ca-bundle.crt && ! -f /etc/ssl/cert.pem ]]; then
    return 0
  fi

  return 1
}

install_system_deps() {
  if [[ "$SKIP_DEPS" -eq 1 ]]; then
    log_warn "Skipping system dependency installation (--skip-deps)."
    return 0
  fi

  if ! deps_missing; then
    log_ok "System build dependencies already satisfied."
    return 0
  fi

  local family
  family="$(detect_distro_family)"
  log_info "Detected Linux family: $family — installing missing build dependencies..."
  ensure_sudo_if_needed 1

  case "$family" in
    debian)
      run_priv apt-get update -qq
      run_priv env DEBIAN_FRONTEND=noninteractive apt-get install -y build-essential curl pkg-config ca-certificates sqlite3 libsqlite3-dev libssl-dev
      ;;
    fedora)
      run_priv dnf install -y --allowerasing gcc gcc-c++ make curl pkgconf-pkg-config ca-certificates sqlite sqlite-devel openssl-devel
      ;;
    yum)
      run_priv yum install -y gcc gcc-c++ make curl pkgconfig ca-certificates sqlite sqlite-devel openssl-devel
      ;;
    arch)
      run_priv pacman -Sy --noconfirm --needed base-devel curl pkgconf ca-certificates sqlite openssl
      ;;
    suse)
      run_priv zypper --non-interactive install -y gcc gcc-c++ make curl pkg-config ca-certificates sqlite3 sqlite3-devel libopenssl-devel
      ;;
    alpine)
      run_priv apk add --no-cache build-base curl pkgconf ca-certificates sqlite sqlite-dev openssl-dev bash
      ;;
    *)
      log_warn "Unrecognized distro/package manager. Please ensure gcc/cc, make, curl, pkg-config, ca-certificates, and sqlite3 are installed."
      ;;
  esac
  log_ok "System dependencies ready."
}

ensure_rust_installed() {
  if [[ -f "$HOME/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi

  if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1 \
    && rustc --version >/dev/null 2>&1 && cargo --version >/dev/null 2>&1; then
    log_ok "Rust toolchain found: $(rustc --version)"
    return 0
  fi

  if command -v rustup >/dev/null 2>&1; then
    log_info "Configuring default stable Rust toolchain via rustup..."
    run_as_target_user rustup toolchain install stable --profile minimal >/dev/null 2>&1 || run_as_target_user rustup default stable
    run_as_target_user rustup default stable >/dev/null 2>&1 || true
    if rustc --version >/dev/null 2>&1 && cargo --version >/dev/null 2>&1; then
      log_ok "Rust toolchain ready: $(rustc --version)"
      return 0
    fi
  fi

  log_info "Rust toolchain not found — installing via rustup..."
  run_as_target_user bash -c "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"

  if [[ -f "$HOME/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  else
    export PATH="$HOME/.cargo/bin:$PATH"
  fi

  if ! cargo --version >/dev/null 2>&1 || ! rustc --version >/dev/null 2>&1; then
    log_err "Rust installation completed but working cargo/rustc was not found on PATH."
    exit 1
  fi
  log_ok "Installed $(rustc --version)"
}

TARGET_DIR="$SCRIPT_DIR/target"

build_terminos() {
  local can_write_repo=1
  if ! run_as_target_user test -w "$SCRIPT_DIR"; then
    can_write_repo=0
  elif [[ -e "$SCRIPT_DIR/target" ]] && ! run_as_target_user test -w "$SCRIPT_DIR/target"; then
    can_write_repo=0
  fi

  local cargo_flags=()
  if [[ "$can_write_repo" -eq 0 ]]; then
    local cache_home="${XDG_CACHE_HOME:-$HOME/.cache}"
    TARGET_DIR="$cache_home/terminos-target"
    run_as_target_user mkdir -p "$TARGET_DIR"
    if [[ -f "$SCRIPT_DIR/Cargo.lock" ]]; then
      cargo_flags+=(--locked)
    fi
    log_warn "$SCRIPT_DIR is not writable — using build cache $TARGET_DIR"
  fi

  log_info "Building terminos-core (release profile)..."
  (cd "$SCRIPT_DIR" && run_as_target_user env "PATH=$PATH" "CARGO_TARGET_DIR=$TARGET_DIR" cargo build --release ${cargo_flags[@]+"${cargo_flags[@]}"})
  if [[ ! -x "$TARGET_DIR/release/terminos-core" ]]; then
    log_err "Build failed: $TARGET_DIR/release/terminos-core missing."
    exit 1
  fi
  log_ok "Built $TARGET_DIR/release/terminos-core."
}

install_binaries() {
  local bin_dir="$PREFIX/bin"
  local need_priv=0
  local probe_dir="$bin_dir"
  while [[ ! -e "$probe_dir" && "$probe_dir" != "/" ]]; do
    probe_dir="$(dirname "$probe_dir")"
  done
  if [[ ! -w "$probe_dir" ]]; then
    need_priv=1
  fi

  if [[ "$need_priv" -eq 1 ]]; then
    ensure_sudo_if_needed 1
    run_priv mkdir -p "$bin_dir"
    run_priv install -m 755 "$TARGET_DIR/release/terminos-core" "$bin_dir/terminos-core"
    run_priv install -m 755 "$SCRIPT_DIR/terminos" "$bin_dir/terminos"
  else
    mkdir -p "$bin_dir"
    install -m 755 "$TARGET_DIR/release/terminos-core" "$bin_dir/terminos-core"
    install -m 755 "$SCRIPT_DIR/terminos" "$bin_dir/terminos"
  fi

  log_ok "Installed $bin_dir/terminos and $bin_dir/terminos-core"
}

configure_credentials_and_shells() {
  local config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
  local cfg_dir="$config_home/terminos"
  local cred_file="$cfg_dir/credentials"
  local env_sh="$cfg_dir/env.sh"

  mkdir -p "$cfg_dir"
  chmod 700 "$cfg_dir"

  local api_key="$PROVIDED_API_KEY"
  if [[ -z "$api_key" && "$SKIP_KEY" -eq 0 ]]; then
    if [[ -r "$cred_file" ]]; then
      log_info "Existing credentials found at $cred_file."
      printf 'Enter Gemini API Key (hidden, Enter to keep existing): '
    else
      printf 'Enter Gemini API Key (hidden): '
    fi
    IFS= read -rs api_key || true
    printf '\n'
  fi

  if [[ -n "$api_key" ]]; then
    umask 077
    printf 'TERMINOS_GEMINI_API_KEY=%s\n' "$api_key" > "$cred_file"
    chmod 600 "$cred_file"
    log_ok "Saved masked Gemini API key to $cred_file (0600)."
  elif [[ -r "$cred_file" ]]; then
    chmod 600 "$cred_file"
    log_ok "Kept existing Gemini API key in $cred_file."
  else
    log_warn "No API key saved yet. Set GEMINI_API_KEY or re-run install.sh before executing tasks."
  fi

  local bin_dir="$PREFIX/bin"
  cat > "$env_sh" <<EOF
# Terminos shell environment
case ":\$PATH:" in
  *":$bin_dir:"*) ;;
  *) export PATH="$bin_dir:\$PATH" ;;
esac
if [ -r "$cred_file" ]; then
  while IFS='=' read -r _k _v || [ -n "\${_k:-}" ]; do
    case "\$_k" in
      TERMINOS_GEMINI_API_KEY|GEMINI_API_KEY)
        _v="\${_v#\"}"; _v="\${_v%\"}"; _v="\${_v#\'}"; _v="\${_v%\'}"
        if [ -n "\$_v" ]; then
          export TERMINOS_GEMINI_API_KEY="\$_v"
          export GEMINI_API_KEY="\$_v"
          break
        fi
        ;;
    esac
  done < "$cred_file"
fi
EOF
  chmod 600 "$env_sh"

  # Update bashrc / zshrc idempotently
  local rc_file
  for rc_file in "$HOME/.bashrc" "$HOME/.zshrc"; do
    local rc_name
    rc_name="$(basename "$rc_file")"
    if [[ "$rc_name" == ".bashrc" || -f "$rc_file" ]] || command -v zsh >/dev/null 2>&1; then
      touch "$rc_file"
      remove_marker_block "$rc_file"
      if [[ "$rc_name" == ".zshrc" ]]; then
        cat >> "$rc_file" <<EOF
# >>> terminos >>>
[ -r "$env_sh" ] && . "$env_sh"
alias terminos='noglob terminos'
# <<< terminos <<<
EOF
      else
        cat >> "$rc_file" <<EOF
# >>> terminos >>>
[ -r "$env_sh" ] && . "$env_sh"
# <<< terminos <<<
EOF
      fi
      chown_target_user "$rc_file"
      log_ok "Configured $rc_file"
    fi
  done

  chown_target_user "$cfg_dir"

  # Configure fish shell if installed or config directory exists
  if command -v fish >/dev/null 2>&1 || [[ -d "$config_home/fish" ]]; then
    local fish_conf_dir="$config_home/fish/conf.d"
    local fish_file="$fish_conf_dir/terminos.fish"
    mkdir -p "$fish_conf_dir"
    cat > "$fish_file" <<EOF
# >>> terminos >>>
if not contains "$bin_dir" \$PATH
    set -gx PATH "$bin_dir" \$PATH
end
if test -r "$cred_file"
    for _line in (cat "$cred_file")
        if string match -qr '^(TERMINOS_GEMINI_API_KEY|GEMINI_API_KEY)=' -- \$_line
            set -l _parts (string split -m 1 '=' -- \$_line)
            set -l _val (string trim -c '\'"' -- \$_parts[2])
            if test -n "\$_val"
                set -gx TERMINOS_GEMINI_API_KEY "\$_val"
                set -gx GEMINI_API_KEY "\$_val"
                break
            end
        end
    end
end
function _terminos_accept_line
    set -l _raw (commandline -b)
    if string match -rq '^\s*terminos\s+(.+)\$' -- "\$_raw"
        set -l _rest (string replace -r '^\s*terminos\s+' '' -- "\$_raw")
        set -l _trimmed (string trim -- "\$_rest")
        if test -n "\$_trimmed"
            if not string match -rq '^[-/\x27"]' -- "\$_trimmed"
                set -l _esc (string replace -a "'" "'\\\\''" -- "\$_trimmed")
                commandline -r "terminos '\$_esc'"
            end
        end
    end
    commandline -f execute
end
if status is-interactive
    bind \r _terminos_accept_line 2>/dev/null; or true
    bind \n _terminos_accept_line 2>/dev/null; or true
    bind -M insert \r _terminos_accept_line 2>/dev/null; or true
    bind -M insert \n _terminos_accept_line 2>/dev/null; or true
end
# <<< terminos <<<
EOF
    chmod 600 "$fish_file"
    chown_target_user "$config_home/fish"
    log_ok "Configured $fish_file"
  fi
}

remove_marker_block() {
  local target="$1"
  [[ ! -f "$target" ]] && return 0
  local tmp
  tmp="$(mktemp)"
  awk '
    /^# >>> terminos >>>$/ { skip=1; next }
    /^# <<< terminos <<<$/ { skip=0; next }
    !skip { print }
  ' "$target" > "$tmp"
  mv "$tmp" "$target"
}

main() {
  print_banner
  install_system_deps
  ensure_rust_installed
  build_terminos
  install_binaries
  configure_credentials_and_shells

  printf '\n%bterminOS installation complete.%b\n' "$EMERALD" "$RESET"
  printf 'Run %bterminos%b to launch interactive mode, or %bterminos "list files"%b for one-shot commands.\n' "$CYAN" "$RESET" "$CYAN" "$RESET"
}

main
