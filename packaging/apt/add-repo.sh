#!/usr/bin/env bash
set -euo pipefail

REPO_URL="${TERMINOS_APT_URL:-https://parthasdey2304.github.io/terminos/apt}"
LIST_FILE="/etc/apt/sources.list.d/terminos.list"
KEYRING_FILE="/usr/share/keyrings/terminos.gpg"

TMP_KEY="$(mktemp)"
trap 'rm -f "${TMP_KEY}"' EXIT

echo "Adding terminOS APT repository (${REPO_URL})..."

if curl -fsSL "${REPO_URL}/terminos.gpg.key" -o "${TMP_KEY}"; then
  sudo mkdir -p /usr/share/keyrings
  sudo gpg --dearmor --yes -o "${KEYRING_FILE}" "${TMP_KEY}"
  echo "deb [signed-by=${KEYRING_FILE}] ${REPO_URL} ./" | sudo tee "${LIST_FILE}" >/dev/null
  echo "Verified GPG key installed to ${KEYRING_FILE}."
elif [[ "${TERMINOS_ALLOW_UNSIGNED:-0}" == "1" ]]; then
  echo "deb [trusted=yes] ${REPO_URL} ./" | sudo tee "${LIST_FILE}" >/dev/null
  echo "Warning: GPG key download failed; configured with [trusted=yes] because TERMINOS_ALLOW_UNSIGNED=1." >&2
else
  echo "Error: failed to download GPG signing key from ${REPO_URL}/terminos.gpg.key." >&2
  echo "Refusing to configure an unauthenticated APT repository (set TERMINOS_ALLOW_UNSIGNED=1 to override)." >&2
  exit 1
fi

sudo apt-get update
echo "You can now install terminOS with: sudo apt install terminos -y"
