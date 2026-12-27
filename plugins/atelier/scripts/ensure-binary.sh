#!/usr/bin/env bash
# ensure-binary.sh — atelier CLI 바이너리 버전 확인 및 조건부 빌드/설치
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PLUGIN_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CLI_DIR="$PLUGIN_DIR/cli"
PLUGIN_JSON="$PLUGIN_DIR/.claude-plugin/plugin.json"
INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="atelier"
BINARY_PATH="$INSTALL_DIR/$BINARY_NAME"

# Returns: 0 if a == b, 1 if a > b, 2 if a < b
compare_semver() {
  local a="$1" b="$2"
  a="${a#v}"; b="${b#v}"

  local a_core="${a%%-*}" b_core="${b%%-*}"
  IFS='.' read -r a_major a_minor a_patch <<< "$a_core"
  IFS='.' read -r b_major b_minor b_patch <<< "$b_core"

  a_major=${a_major:-0}; a_minor=${a_minor:-0}; a_patch=${a_patch:-0}
  b_major=${b_major:-0}; b_minor=${b_minor:-0}; b_patch=${b_patch:-0}

  for field in major minor patch; do
    local va="a_$field" vb="b_$field"
    if (( ${!va} < ${!vb} )); then return 2; fi
    if (( ${!va} > ${!vb} )); then return 1; fi
  done
  return 0
}

if [ ! -f "$PLUGIN_JSON" ]; then
  echo "ERROR: plugin.json not found: $PLUGIN_JSON" >&2
  exit 1
fi

PLUGIN_VERSION=$(grep -o '"version"[[:space:]]*:[[:space:]]*"[^"]*"' "$PLUGIN_JSON" | head -1 | sed 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)"/\1/')

if [ -z "$PLUGIN_VERSION" ]; then
  echo "ERROR: Failed to read version from plugin.json" >&2
  exit 1
fi

INSTALLED_VERSION=""
if [ -x "$BINARY_PATH" ]; then
  INSTALLED_VERSION=$("$BINARY_PATH" --version 2>/dev/null | awk '{print $NF}' || echo "")
fi

ACTION=""
if [ -z "$INSTALLED_VERSION" ]; then
  ACTION="install"
  echo "atelier CLI not found. Installing v${PLUGIN_VERSION}..."
else
  set +e
  compare_semver "$INSTALLED_VERSION" "$PLUGIN_VERSION"
  CMP=$?
  set -e

  if [ "$CMP" -eq 2 ]; then
    ACTION="update"
    echo "atelier CLI outdated: v${INSTALLED_VERSION} → v${PLUGIN_VERSION}. Rebuilding..."
  else
    echo "atelier CLI is up to date (v${INSTALLED_VERSION})."
    exit 0
  fi
fi

if ! command -v cargo &> /dev/null; then
  echo "ERROR: Rust toolchain not found." >&2
  echo "Install from: https://rustup.rs/" >&2
  exit 1
fi

echo "Building atelier CLI..."
cargo build --release --manifest-path "$CLI_DIR/Cargo.toml"

mkdir -p "$INSTALL_DIR"
TMP_BINARY=$(mktemp "$INSTALL_DIR/.$BINARY_NAME.XXXXXX")
trap 'rm -f "$TMP_BINARY"' EXIT
cp "$CLI_DIR/target/release/$BINARY_NAME" "$TMP_BINARY"
chmod 755 "$TMP_BINARY"

if ! VERSION_OUTPUT=$("$TMP_BINARY" --version 2>/dev/null); then
  echo "ERROR: Installation verification failed." >&2
  exit 1
fi
NEW_VERSION=$(echo "$VERSION_OUTPUT" | awk '{print $NF}')
if [ "$NEW_VERSION" != "$PLUGIN_VERSION" ]; then
  echo "ERROR: Built binary is v${NEW_VERSION}, but plugin.json is v${PLUGIN_VERSION}." >&2
  exit 1
fi

# macOS 는 실행된 적 있는 바이너리를 제자리에서 덮어쓰면 캐시된 코드 서명과 어긋나 실행 시 SIGKILL 할 수 있다. mv 는 파일을 새 것으로 바꾼다.
mv -f "$TMP_BINARY" "$BINARY_PATH"

if [ "$ACTION" = "install" ]; then
  echo "atelier CLI installed successfully (v${NEW_VERSION})."
else
  echo "atelier CLI updated successfully: v${INSTALLED_VERSION} → v${NEW_VERSION}."
fi
