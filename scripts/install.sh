#!/usr/bin/env bash
# Whisper Ultra one-liner installer.
#   curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh
#
# Downloads the latest universal .dmg from GitHub Releases, mounts it,
# copies "Whisper Ultra.app" into /Applications, and ejects the volume.

set -euo pipefail

REPO="MPJHorner/WhisperUltra"
APP_NAME="Whisper Ultra"
TMP="$(mktemp -d -t whisper-ultra)"
trap 'rm -rf "$TMP"' EXIT

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: Whisper Ultra is macOS-only." >&2
  exit 1
fi

echo "==> Fetching latest release metadata"
META="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest")"
ASSET_URL="$(printf '%s' "$META" \
  | grep -Eo '"browser_download_url":\s*"[^"]+-universal\.dmg"' \
  | head -n1 \
  | sed -E 's/.*"(https[^"]+)".*/\1/')"

if [[ -z "${ASSET_URL:-}" ]]; then
  echo "error: could not find a universal .dmg in the latest release." >&2
  exit 1
fi

DMG="$TMP/whisper-ultra.dmg"
echo "==> Downloading ${ASSET_URL##*/}"
curl -fsSL "$ASSET_URL" -o "$DMG"

echo "==> Mounting"
MOUNT_DIR="$(hdiutil attach -nobrowse -mountrandom "$TMP" "$DMG" \
  | tail -n1 \
  | awk -F'\t' '{print $NF}')"

DEST="/Applications/${APP_NAME}.app"
if [[ -d "$DEST" ]]; then
  echo "==> Removing previous install at $DEST"
  rm -rf "$DEST"
fi

echo "==> Installing to $DEST"
cp -R "$MOUNT_DIR/${APP_NAME}.app" "$DEST"

echo "==> Ejecting"
hdiutil detach -quiet "$MOUNT_DIR"

xattr -dr com.apple.quarantine "$DEST" 2>/dev/null || true

echo
echo "Installed. Launch with:"
echo "  open \"$DEST\""
