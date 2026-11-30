#!/usr/bin/env bash
set -euo pipefail

REPO_URL="${TERMINOS_ARCH_URL:-https://parthasdey2304.github.io/terminos/arch/\$arch}"
CONF="/etc/pacman.conf"

if ! grep -q '^\[terminos\]' "${CONF}"; then
  printf '\n[terminos]\nSigLevel = Optional TrustAll\nServer = %s\n' "${REPO_URL}" | sudo tee -a "${CONF}" >/dev/null
fi

sudo pacman -Sy --noconfirm terminos
