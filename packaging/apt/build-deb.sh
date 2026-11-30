#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"

VERSION="$(grep -m1 '^version = ' "${ROOT_DIR}/Cargo.toml" | sed -E 's/version = "(.*)"/\1/')"
ARCH="${DEB_ARCH:-$(dpkg --print-architecture 2>/dev/null || echo amd64)}"
BIN_PATH="${1:-${ROOT_DIR}/target/release/terminos-core}"
OUT_DIR="${2:-${ROOT_DIR}/dist}"

if [[ ! -x "${BIN_PATH}" ]]; then
    echo "Building release binary at ${BIN_PATH}..." >&2
    (cd "${ROOT_DIR}" && cargo build --release)
    BIN_PATH="${ROOT_DIR}/target/release/terminos-core"
fi

STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "${STAGE_DIR}"' EXIT

mkdir -p "${STAGE_DIR}/DEBIAN" \
         "${STAGE_DIR}/usr/bin" \
         "${STAGE_DIR}/usr/share/doc/terminos" \
         "${OUT_DIR}"
chmod 0755 "${STAGE_DIR}"

install -m 0755 "${BIN_PATH}" "${STAGE_DIR}/usr/bin/terminos-core"
install -m 0755 "${ROOT_DIR}/terminos" "${STAGE_DIR}/usr/bin/terminos"
install -m 0644 "${ROOT_DIR}/LICENSE" "${STAGE_DIR}/usr/share/doc/terminos/copyright"
install -m 0644 "${ROOT_DIR}/README.md" "${STAGE_DIR}/usr/share/doc/terminos/README.md"

INSTALLED_KB="$(du -sk "${STAGE_DIR}/usr" | awk '{print $1}')"

cat > "${STAGE_DIR}/DEBIAN/control" <<EOF
Package: terminos
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: bash, libc6
Installed-Size: ${INSTALLED_KB}
Maintainer: Partha Pratim Dey <parthasdey2304@users.noreply.github.com>
Homepage: https://github.com/parthasdey2304/terminos
Description: Secure, low-RAM cross-platform terminal agent powered by Gemini
 Terminos turns natural-language instructions into shell commands, detects
 existing system binaries before calling Gemini, keeps session output context
 inside an alt-screen TUI with mouse scrollback, slash/history Tab completion,
 SQLite FTS5 memory, and <50 MB peak RAM usage.
EOF

DEB_FILE="${OUT_DIR}/terminos_${VERSION}_${ARCH}.deb"
if command -v fakeroot >/dev/null 2>&1; then
    fakeroot dpkg-deb --build "${STAGE_DIR}" "${DEB_FILE}"
else
    dpkg-deb --root-owner-group --build "${STAGE_DIR}" "${DEB_FILE}"
fi

echo "Built Debian package: ${DEB_FILE}"
