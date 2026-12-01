#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"

DEFAULT_BIN="${ROOT_DIR}/target/release/terminos-core"
BIN_PATH="${1:-${DEFAULT_BIN}}"
RAW_OUT_DIR="${2:-${ROOT_DIR}/dist}"

if [[ -n "${1:-}" ]]; then
    BIN_DIR="$(cd "$(dirname "${BIN_PATH}")" 2>/dev/null && pwd || true)"
    ABS_BIN="${BIN_DIR}/$(basename "${BIN_PATH}")"
    if [[ "${ABS_BIN}" != "${DEFAULT_BIN}" ]]; then
        echo "Error: cargo-deb packages ${DEFAULT_BIN}; custom binary paths (${BIN_PATH}) are not supported." >&2
        exit 1
    fi
fi

mkdir -p "${RAW_OUT_DIR}"
OUT_DIR="$(cd "${RAW_OUT_DIR}" && pwd)"

if ! cargo deb --version >/dev/null 2>&1; then
    echo "Installing cargo-deb..." >&2
    cargo install cargo-deb --locked
fi

CARGO_DEB_ARGS=(--no-strip -o "${OUT_DIR}")
if [[ -x "${DEFAULT_BIN}" ]]; then
    CARGO_DEB_ARGS+=(--no-build)
fi

(cd "${ROOT_DIR}" && cargo deb "${CARGO_DEB_ARGS[@]}")

DEB_FILE="$(ls -t "${OUT_DIR}"/terminos_*.deb 2>/dev/null | head -n1 || true)"
if [[ -z "${DEB_FILE}" ]]; then
    echo "Error: cargo deb did not produce a .deb file in ${OUT_DIR}" >&2
    exit 1
fi

echo "Built Debian package via cargo-deb: ${DEB_FILE}"
dpkg-deb --info "${DEB_FILE}"
dpkg-deb --contents "${DEB_FILE}"
