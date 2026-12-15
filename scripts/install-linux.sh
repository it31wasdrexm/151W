#!/usr/bin/env bash
# Installs or updates 151W from the latest GitHub release (Debian/Ubuntu, x86-64).
# The same command is used for the first install and for every update.
set -euo pipefail

REPO="it31wasdrexm/151W"
LATEST_RELEASE_API="https://api.github.com/repos/$REPO/releases/latest"

require() {
    command -v "$1" >/dev/null || { echo "151W installer needs '$1', please install it first." >&2; exit 1; }
}

require curl
require apt
require sudo

if [[ "$(dpkg --print-architecture)" != "amd64" ]]; then
    echo "151W is built for x86-64 (amd64) only for now." >&2
    exit 1
fi

deb_url="$(curl -fsSL "$LATEST_RELEASE_API" \
    | grep -o '"browser_download_url": *"[^"]*-linux-amd64\.deb"' \
    | grep -o 'https://[^"]*' \
    | head -n 1)"
if [[ -z "$deb_url" ]]; then
    echo "No .deb package found in the latest release of $REPO." >&2
    exit 1
fi

# apt reads the file as its own user, so the folder must be readable for it.
download_dir="$(mktemp -d)"
trap 'rm -rf "$download_dir"' EXIT
chmod 755 "$download_dir"
deb_file="$download_dir/$(basename "$deb_url")"

echo "Downloading $(basename "$deb_url")..."
curl -fL --progress-bar "$deb_url" -o "$deb_file"
chmod 644 "$deb_file"

echo "Installing (sudo will ask for your password)..."
sudo apt install -y "$deb_file"
echo "Done. Start 151W from the app menu or run: 151w"
