#!/usr/bin/env bash
# Builds the Linux release: dist/151W-<version>-linux-amd64.deb and .tar.gz.
# Usage: scripts/package-linux.sh
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

JOBS="${JOBS:-2}" # more jobs need more memory
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
NAME="151W-$VERSION-linux-amd64"
BINARY="target/release/w151"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo build --release --locked -j "$JOBS"
mkdir -p dist

# The package keeps the name of the old Electron version, so it replaces that one.
package="$work/package"
install -Dm755 "$BINARY" "$package/usr/bin/151w"
install -Dm644 assets/icon.png "$package/usr/share/icons/hicolor/512x512/apps/151w.png"
install -Dm644 assets/text-font-license.txt "$package/usr/share/doc/151w/text-font-license.txt"

# The file name must match application_id in src/main.rs, or the window has no icon.
mkdir -p "$package/usr/share/applications"
cat >"$package/usr/share/applications/w151.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=151W
Comment=Lightweight music player
Exec=151w
Icon=151w
Categories=AudioVideo;Audio;Player;
StartupWMClass=w151
EOF

# dpkg-shlibdeps finds the libraries and versions the binary really needs.
mkdir -p "$work/debian" "$package/DEBIAN"
printf 'Source: 151w\n\nPackage: 151w\nArchitecture: amd64\n' >"$work/debian/control"
libraries="$(cd "$work" && dpkg-shlibdeps -O package/usr/bin/151w 2>/dev/null | sed 's/^shlibs:Depends=//')"
cat >"$package/DEBIAN/control" <<EOF
Package: 151w
Version: $VERSION
Architecture: amd64
Maintainer: it31wasdrexm <it31wasdrexm@users.noreply.github.com>
Section: sound
Priority: optional
Installed-Size: $(du -sk "$package/usr" | cut -f1)
Depends: $libraries, libxkbcommon0, xdg-utils
Recommends: gnome-keyring | kwalletmanager
Homepage: https://github.com/it31wasdrexm/151W
Description: Lightweight music player for slow PCs
 Works with a Spotify Premium account and Spotify Soloist.
EOF
dpkg-deb --root-owner-group --build "$package" "dist/$NAME.deb" >/dev/null

mkdir "$work/$NAME"
cp "$BINARY" "$work/$NAME/151w"
cp README.md assets/text-font-license.txt "$work/$NAME/"
tar -czf "dist/$NAME.tar.gz" -C "$work" --owner=0 --group=0 "$NAME"

(cd dist && sha256sum "$NAME.deb" "$NAME.tar.gz" | tee "$NAME.sha256")
