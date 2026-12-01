#!/usr/bin/env bash
set -euo pipefail

REPO_URL="${TERMINOS_APT_URL:-https://parthasdey2304.github.io/terminos/apt}"
LIST_FILE="/etc/apt/sources.list.d/terminos.list"
KEYRING_FILE="/usr/share/keyrings/terminos.gpg"

echo "Adding terminOS APT repository (${REPO_URL})..."

if curl -fsSL "${REPO_URL}/terminos.gpg.key" -o /tmp/terminos.gpg.key 2>/dev/null; then
  sudo mkdir -p /usr/share/keyrings
  sudo gpg --dearmor --yes -o "${KEYRING_FILE}" /tmp/terminos.gpg.key
  rm -f /tmp/terminos.gpg.key
  echo "deb [signed-by=${KEYRING_FILE}] ${REPO_URL} ./" | sudo tee "${LIST_FILE}" >/dev/null
  echo "Verified GPG key installed to ${KEYRING_FILE}."
else
  rm -f /tmp/terminos.gpg.key
  echo "deb [trusted=yes] ${REPO_URL} ./" | sudo tee "${LIST_FILE}" >/dev/null
  echo "Warning: GPG key not found at ${REPO_URL}/terminos.gpg.key; configured with [trusted=yes]."
fi

sudo apt-get update
echo "You can now install terminOS with: sudo apt install terminos -y"
