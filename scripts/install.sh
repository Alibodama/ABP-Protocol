#!/usr/bin/env bash
set -euo pipefail

REPOSITORY="Alibodama/ABP-Protocol"
VERSION="${1:-latest}"
INSTALL_DIR="${ABP_INSTALL_DIR:-$HOME/.local/bin}"

case "$VERSION" in
  latest)
    RELEASE_BASE="https://github.com/$REPOSITORY/releases/latest/download"
    ;;
  v[0-9]*)
    RELEASE_BASE="https://github.com/$REPOSITORY/releases/download/$VERSION"
    ;;
  *)
    echo "Usage: $0 [latest|vX.Y.Z[-prerelease]]" >&2
    exit 2
    ;;
esac

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) ASSET="linux-x86_64" ;;
      aarch64|arm64) ASSET="linux-aarch64" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET="macos-arm64" ;;
      x86_64|amd64) ASSET="macos-x86_64" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported operating system: $OS (use install.ps1 on Windows)" >&2
    exit 1
    ;;
esac

ARCHIVE="abp-$ASSET.tar.gz"
CHECKSUM="$ARCHIVE.sha256"
TMP_DIR="$(mktemp -d)"

cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

download() {
  local name="$1"
  local destination="$2"
  curl --fail --silent --show-error --location --retry 3 \
    "$RELEASE_BASE/$name" --output "$destination"
}

echo "Downloading ABP release $VERSION ($ASSET)"
download "$ARCHIVE" "$TMP_DIR/$ARCHIVE"
download "$CHECKSUM" "$TMP_DIR/$CHECKSUM"

EXPECTED="$(awk 'NR == 1 { print $1 }' "$TMP_DIR/$CHECKSUM")"
if [[ ! "$EXPECTED" =~ ^[[:xdigit:]]{64}$ ]]; then
  echo "Release SHA-256 sidecar is malformed." >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL="$(sha256sum "$TMP_DIR/$ARCHIVE" | awk '{ print $1 }')"
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL="$(shasum -a 256 "$TMP_DIR/$ARCHIVE" | awk '{ print $1 }')"
else
  echo "A SHA-256 utility (sha256sum or shasum) is required." >&2
  exit 1
fi

EXPECTED_NORMALIZED="$(printf '%s' "$EXPECTED" | tr '[:upper:]' '[:lower:]')"
ACTUAL_NORMALIZED="$(printf '%s' "$ACTUAL" | tr '[:upper:]' '[:lower:]')"
if [[ "$EXPECTED_NORMALIZED" != "$ACTUAL_NORMALIZED" ]]; then
  echo "SHA-256 verification failed. Nothing was installed." >&2
  exit 1
fi

mkdir "$TMP_DIR/extracted"
tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR/extracted"

BINARIES=(abp-server abp-client abp-forward abp-socks abp-manager)
for binary in "${BINARIES[@]}"; do
  if [[ ! -f "$TMP_DIR/extracted/$binary" ]]; then
    echo "Release archive is missing $binary." >&2
    exit 1
  fi
done

mkdir -p "$INSTALL_DIR"
for binary in "${BINARIES[@]}"; do
  install -m 0755 "$TMP_DIR/extracted/$binary" "$INSTALL_DIR/$binary"
done

echo "ABP binaries installed in: $INSTALL_DIR"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add this directory to PATH: $INSTALL_DIR" ;;
esac

for binary in "${BINARIES[@]}"; do
  "$INSTALL_DIR/$binary" --version
done
