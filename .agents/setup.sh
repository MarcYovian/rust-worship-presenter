#!/usr/bin/env bash
set -euo pipefail

export DEBIAN_FRONTEND=noninteractive

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

PLAYWRIGHT_VERSION="1.66.1"
REQUIRED_NODE_MAJOR="24"

BASHRC="${HOME}/.bashrc"
mkdir -p "$(dirname "$BASHRC")"
touch "$BASHRC"
# Ensure non-interactive bash shells (loaded via BASH_ENV) execute PATH/NODE_PATH exports.
sed -i '/case \$- in/,/esac/d' "$BASHRC" 2>/dev/null || true

append_bashrc_line() {
  local line="$1"
  grep -qxF "$line" "$BASHRC" || echo "$line" >> "$BASHRC"
}

SUDO=""
if [ "$(id -u)" -ne 0 ] && command -v sudo >/dev/null 2>&1; then
  SUDO="sudo"
fi

# 1. Install missing Ubuntu/Debian system packages for Tauri v2 + Linux bundling.
if command -v apt-get >/dev/null 2>&1 && command -v dpkg-query >/dev/null 2>&1; then
  APT_PACKAGES=(
    build-essential
    pkg-config
    libssl-dev
    libsqlite3-dev
    libwebkit2gtk-4.1-dev
    libgtk-3-dev
    libxdo-dev
    libayatana-appindicator3-dev
    librsvg2-dev
    patchelf
    desktop-file-utils
    fakeroot
    squashfs-tools
    xvfb
  )
  MISSING_PACKAGES=()
  for pkg in "${APT_PACKAGES[@]}"; do
    status="$(dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null || true)"
    if [ "$status" != "install ok installed" ]; then
      MISSING_PACKAGES+=("$pkg")
    fi
  done
  if [ "${#MISSING_PACKAGES[@]}" -gt 0 ]; then
    echo "Installing missing system packages: ${MISSING_PACKAGES[*]}"
    ${SUDO:+$SUDO }env DEBIAN_FRONTEND=noninteractive apt-get update
    ${SUDO:+$SUDO }env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${MISSING_PACKAGES[@]}"
  else
    echo "All required system packages are already installed."
  fi
fi

# 2. Ensure Node.js 24+ is active (matching CI and Dockerfile.dev).
current_node_major() {
  if command -v node >/dev/null 2>&1; then
    node -p 'process.versions.node.split(".")[0]' 2>/dev/null || echo "0"
  else
    echo "0"
  fi
}

NODE_MAJOR="$(current_node_major)"
if [ "$NODE_MAJOR" -lt "$REQUIRED_NODE_MAJOR" ]; then
  NVM_SCRIPT=""
  for candidate in "${NVM_DIR:-}" "${HOME}/.nvm" "/opt/nvm"; do
    if [ -n "$candidate" ] && [ -s "${candidate}/nvm.sh" ]; then
      NVM_SCRIPT="${candidate}/nvm.sh"
      export NVM_DIR="$candidate"
      break
    fi
  done

  if [ -n "$NVM_SCRIPT" ]; then
    echo "Activating Node.js ${REQUIRED_NODE_MAJOR} via nvm (${NVM_DIR})..."
    set +u
    unset npm_config_prefix
    # shellcheck disable=SC1090
    . "$NVM_SCRIPT"
    nvm install "$REQUIRED_NODE_MAJOR" --no-progress
    nvm alias default "$REQUIRED_NODE_MAJOR"
    nvm use "$REQUIRED_NODE_MAJOR"
    set -u
  fi
fi

NODE_MAJOR="$(current_node_major)"
if [ "$NODE_MAJOR" -lt "$REQUIRED_NODE_MAJOR" ]; then
  echo "ERROR: Node.js ${REQUIRED_NODE_MAJOR}+ is required, but found major version ${NODE_MAJOR}. Install Node.js ${REQUIRED_NODE_MAJOR}+ (e.g. via nvm) and re-run." >&2
  exit 1
fi

NODE_BIN_DIR="$(dirname "$(command -v node)")"
export PATH="${NODE_BIN_DIR}:${PATH}"
append_bashrc_line "export PATH=\"${NODE_BIN_DIR}:\$PATH\""

export APPIMAGE_EXTRACT_AND_RUN="1"
append_bashrc_line 'export APPIMAGE_EXTRACT_AND_RUN="1"'

# 3. Ensure Rust stable toolchain with rustfmt and clippy.
if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  for cargo_bin in "/opt/cargo/bin" "${CARGO_HOME:-$HOME/.cargo}/bin" "${HOME}/.cargo/bin"; do
    if [ -x "${cargo_bin}/cargo" ] && [ -x "${cargo_bin}/rustc" ]; then
      export PATH="${cargo_bin}:${PATH}"
      append_bashrc_line "export PATH=\"${cargo_bin}:\$PATH\""
      break
    fi
  done
fi

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  echo "Installing Rust stable toolchain (rustfmt, clippy)..."
  RUSTUP_INSTALL_BIN="${CARGO_HOME:-$HOME/.cargo}/bin"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --profile default --default-toolchain stable --component rustfmt,clippy
  export PATH="${RUSTUP_INSTALL_BIN}:${PATH}"
  append_bashrc_line "export PATH=\"${RUSTUP_INSTALL_BIN}:\$PATH\""
fi

if command -v rustup >/dev/null 2>&1; then
  rustfmt --version >/dev/null 2>&1 || rustup component add rustfmt
  cargo clippy --version >/dev/null 2>&1 || rustup component add clippy
fi

# 4. Install frontend dependencies from lockfile.
echo "Installing frontend dependencies (npm ci)..."
npm ci --no-audit --no-fund

# 5. Prefetch locked Rust crates.
echo "Fetching Rust crates (cargo fetch --locked)..."
cargo fetch --manifest-path src-tauri/Cargo.toml --locked

# 6. Install Node Playwright + @playwright/test globally and persist NODE_PATH.
GLOBAL_NODE_MODULES="$(npm root -g)"
PW_BIN="${NODE_BIN_DIR}/playwright"

installed_pkg_version() {
  local pkg_json="$1"
  if [ -f "$pkg_json" ]; then
    node -e 'try { console.log(require(process.argv[1]).version || ""); } catch { console.log(""); }' "$pkg_json"
  else
    echo ""
  fi
}

PW_PKG_VER="$(installed_pkg_version "${GLOBAL_NODE_MODULES}/playwright/package.json")"
PW_TEST_PKG_VER="$(installed_pkg_version "${GLOBAL_NODE_MODULES}/@playwright/test/package.json")"

if [ ! -x "$PW_BIN" ] || [ "$PW_PKG_VER" != "$PLAYWRIGHT_VERSION" ] || [ "$PW_TEST_PKG_VER" != "$PLAYWRIGHT_VERSION" ]; then
  echo "Installing playwright@${PLAYWRIGHT_VERSION} and @playwright/test@${PLAYWRIGHT_VERSION} globally..."
  npm install -g --no-audit --no-fund "playwright@${PLAYWRIGHT_VERSION}" "@playwright/test@${PLAYWRIGHT_VERSION}"
  GLOBAL_NODE_MODULES="$(npm root -g)"
else
  echo "Playwright ${PLAYWRIGHT_VERSION} and @playwright/test@${PLAYWRIGHT_VERSION} are already installed."
fi

export NODE_PATH="$GLOBAL_NODE_MODULES"
append_bashrc_line "export NODE_PATH=\"${GLOBAL_NODE_MODULES}\""

# 7. Ensure Playwright Chromium binary and OS runtime libraries are present.
HAS_CHROMIUM=0
if NODE_PATH="$GLOBAL_NODE_MODULES" node -e 'const fs=require("fs"); const {chromium}=require("playwright"); process.exit(fs.existsSync(chromium.executablePath()) ? 0 : 1);' >/dev/null 2>&1; then
  HAS_CHROMIUM=1
fi

NEED_BROWSER_DEPS=0
if command -v apt-get >/dev/null 2>&1 && command -v ldconfig >/dev/null 2>&1; then
  for lib in libnss3.so libgbm.so.1 libatk-bridge-2.0.so.0 libasound.so.2 libcups.so.2; do
    if ! ldconfig -p 2>/dev/null | grep -q "$lib"; then
      NEED_BROWSER_DEPS=1
      break
    fi
  done
  if [ "$HAS_CHROMIUM" -eq 0 ]; then
    NEED_BROWSER_DEPS=1
  fi
fi

if [ "$NEED_BROWSER_DEPS" -eq 1 ]; then
  echo "Installing Playwright Chromium OS dependencies..."
  ${SUDO:+$SUDO }env "PATH=${NODE_BIN_DIR}:${PATH}" DEBIAN_FRONTEND=noninteractive "$PW_BIN" install-deps chromium
fi

if [ "$HAS_CHROMIUM" -eq 0 ]; then
  echo "Installing Playwright Chromium browser..."
  "$PW_BIN" install chromium
else
  echo "Playwright Chromium browser is already installed."
fi

echo "=== Environment Setup Ready ==="
echo "node: $(node -v)"
echo "npm: $(npm -v)"
echo "rustc: $(rustc --version)"
echo "cargo: $(cargo --version)"
echo "rustfmt: $(rustfmt --version)"
echo "clippy: $(cargo clippy --version)"
echo "playwright: $("$PW_BIN" --version)"
echo "NODE_PATH: ${NODE_PATH}"
