#!/bin/sh
set -eu

REPO="ram1234598766-dotcom/Astra-Programming-Lang"
RELEASE_API="https://api.github.com/repos/$REPO/releases/latest"
INSTALL_DIR="$HOME/.local/bin"
TMP_DIR="$(mktemp -d /tmp/astra-install.XXXXXX)"

cleanup() { rm -rf "$TMP_DIR"; }
trap cleanup EXIT HUP INT TERM

fail() {
  printf 'Astra installer: %s\n' "$1" >&2
  exit 1
}

command -v curl >/dev/null 2>&1 || fail "curl is required. Install curl and retry."

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux) PLATFORM="linux" ;;
  Darwin) PLATFORM="macos" ;;
  *) fail "Unsupported operating system: $OS. Supported systems are Linux and macOS." ;;
esac

case "$ARCH" in
  x86_64|amd64) CPU="x86_64" ;;
  arm64|aarch64)
    [ "$PLATFORM" = "macos" ] || fail "Linux ARM64 builds are not published yet."
    CPU="aarch64"
    ;;
  *) fail "Unsupported CPU architecture: $ARCH." ;;
esac

ASSET="astra-$PLATFORM-$CPU.tar.gz"
RELEASE_JSON="$TMP_DIR/release.json"
if ! curl -fsSL --retry 2 "$RELEASE_API" -o "$RELEASE_JSON"; then
  fail "No published Astra release is available yet. Installers become usable when a tested release is published."
fi

TAG="$(sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$RELEASE_JSON" | head -n 1)"
[ -n "$TAG" ] || fail "Could not read the latest release tag from GitHub."

BASE_URL="https://github.com/$REPO/releases/download/$TAG"
ARCHIVE="$TMP_DIR/$ASSET"
CHECKSUMS="$TMP_DIR/SHA256SUMS"

curl -fsSL --retry 2 "$BASE_URL/$ASSET" -o "$ARCHIVE" ||
  fail "The latest release does not contain $ASSET."
curl -fsSL --retry 2 "$BASE_URL/SHA256SUMS" -o "$CHECKSUMS" ||
  fail "The latest release is missing SHA256SUMS."

EXPECTED="$(awk -v file="$ASSET" '$2 == file || $2 == "*" file { print $1; exit }' "$CHECKSUMS")"
printf '%s' "$EXPECTED" | grep -Eq '^[A-Fa-f0-9]{64}$' ||
  fail "SHA256SUMS does not contain a valid checksum for $ASSET."

if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL="$(sha256sum "$ARCHIVE" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL="$(shasum -a 256 "$ARCHIVE" | awk '{print $1}')"
else
  fail "Neither sha256sum nor shasum is available to verify the download."
fi

[ "$(printf '%s' "$ACTUAL" | tr 'A-F' 'a-f')" = "$(printf '%s' "$EXPECTED" | tr 'A-F' 'a-f')" ] ||
  fail "Checksum verification failed. The downloaded archive was not installed."

mkdir -p "$TMP_DIR/extracted"
tar -xzf "$ARCHIVE" -C "$TMP_DIR/extracted" ||
  fail "Could not extract the verified Astra archive."

BINARY="$(find "$TMP_DIR/extracted" -type f -name astra -print | head -n 1)"
[ -n "$BINARY" ] || fail "The archive does not contain an 'astra' executable."

mkdir -p "$INSTALL_DIR"
cp "$BINARY" "$INSTALL_DIR/astra"
chmod 755 "$INSTALL_DIR/astra"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    SHELL_PATH="$(printenv SHELL 2>/dev/null || echo sh)"
    SHELL_NAME="$(basename "$SHELL_PATH")"
    case "$SHELL_NAME" in
      zsh) PROFILE="$HOME/.zprofile" ;;
      bash)
        if [ -f "$HOME/.bash_profile" ]; then PROFILE="$HOME/.bash_profile"; else PROFILE="$HOME/.bashrc"; fi
        ;;
      *) PROFILE="$HOME/.profile" ;;
    esac
    TOUCH_LINE='export PATH="$HOME/.local/bin:$PATH"'
    if [ ! -f "$PROFILE" ] || ! grep -Fq "$TOUCH_LINE" "$PROFILE"; then
      printf '\n%s\n' "$TOUCH_LINE" >> "$PROFILE"
    fi
    ;;
esac

printf 'Astra %s installed to %s/astra\n' "$TAG" "$INSTALL_DIR"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) printf 'Open a new terminal (or run: export PATH="$HOME/.local/bin:$PATH").\n' ;;
esac
