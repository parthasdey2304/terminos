#!/usr/bin/env bash
set -euo pipefail

REPO_URL="${TERMINOS_APT_URL:-https://parthasdey2304.github.io/terminos/apt}"
LIST_FILE="/etc/apt/sources.list.d/terminos.list"

echo "Adding Terminos APT repository (${REPO_URL})..."
echo "deb [trusted=yes] ${REPO_URL} ./" | sudo tee "${LIST_FILE}" >/dev/null
sudo apt-get update
echo "You can now install Terminos with: sudo apt install terminos -y"
