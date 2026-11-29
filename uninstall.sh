#!/usr/bin/env bash
set -euo pipefail

# Terminos Uninstallerr

STEEL='\033[1;38;5;33m'
CYAN='\033[1;38;5;39m'
EMERALD='\033[1;38;5;42m'
AMBER='\033[1;38;5;214m'
CRIMSON='\033[1;38;5;196m'
RESET='\033[0m'

if [[ -n "${NO_COLOR:-}" ]]; then
  STEEL='' CYAN='' EMERALD='' AMBER='' CRIMSON='' RESET=''
fi

PREFIX="/usr/local"
USE_SUDO=1
PURGE=0
ASSUME_YES=0

usage() {
  cat <<EOF
Terminos Uninstaller

Usage: ./uninstall.sh [OPTIONS]
  --prefix <dir>   Install prefix (default: /usr/local)
  --user           Uninstall from \$HOME/.local without sudo
  --no-sudo        Do not invoke sudo
  --purge          Also delete ~/.config/terminos and ~/.local/share/terminos
  -y, --yes        Skip confirmation prompts
  -h, --help       Show this help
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
    --purge)
      PURGE=1
      shift
      ;;
    -y|--yes)
      ASSUME_YES=1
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

run_priv() {
  if [[ "$(id -u)" -eq 0 ]]; then
    "$@"
  elif [[ "$USE_SUDO" -eq 1 ]]; then
    sudo "$@"
  else
    "$@"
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

printf '%bTerminos Uninstaller%b\n' "$STEEL" "$RESET"

BIN_DIR="$PREFIX/bin"
NEED_PRIV=0
for f in "$BIN_DIR/terminos" "$BIN_DIR/terminos-core"; do
  if [[ ( -e "$f" || -L "$f" ) && ! -w "$BIN_DIR" && "$(id -u)" -ne 0 ]]; then
    NEED_PRIV=1
  fi
done

if [[ "$NEED_PRIV" -eq 1 ]]; then
  if [[ "$USE_SUDO" -eq 0 ]]; then
    log_err "Root privileges required to remove binaries in $BIN_DIR."
    exit 1
  fi
  log_info "Administrator privileges required to remove binaries from $BIN_DIR:"
  sudo -v
fi

for f in "$BIN_DIR/terminos" "$BIN_DIR/terminos-core"; do
  if [[ -e "$f" || -L "$f" ]]; then
    if [[ "$NEED_PRIV" -eq 1 ]]; then
      run_priv rm -f "$f"
    else
      rm -f "$f"
    fi
    log_ok "Removed $f"
  fi
done

CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"

for rc_file in "$HOME/.bashrc" "$HOME/.zshrc"; do
  if [[ -f "$rc_file" ]]; then
    remove_marker_block "$rc_file"
    log_ok "Cleaned shell hook from $rc_file"
  fi
done

FISH_FILE="$CONFIG_HOME/fish/conf.d/terminos.fish"
if [[ -f "$FISH_FILE" ]]; then
  rm -f "$FISH_FILE"
  log_ok "Removed $FISH_FILE"
fi

CFG_DIR="$CONFIG_HOME/terminos"
DATA_DIR="$DATA_HOME/terminos"

if [[ -d "$CFG_DIR" || -d "$DATA_DIR" ]]; then
  if [[ "$PURGE" -eq 0 && "$ASSUME_YES" -eq 0 ]]; then
    printf 'Remove config (%s) and memory DB (%s)? [y/N]: ' "$CFG_DIR" "$DATA_DIR"
    IFS= read -r ans || ans="n"
    if [[ "${ans,,}" == "y" || "${ans,,}" == "yes" ]]; then
      PURGE=1
    fi
  fi

  if [[ "$PURGE" -eq 1 ]]; then
    rm -rf "$CFG_DIR" "$DATA_DIR"
    log_ok "Removed config and memory data directories."
  else
    log_warn "Kept config and memory data (use --purge to delete them)."
  fi
fi

log_ok "Terminos uninstalled cleanly."
