#!/usr/bin/env bash
# Builds the Windows release on Linux: dist/151W-<version>-windows-x64-setup.exe.
# Usage: scripts/package-windows.sh
# Needs: cargo-xwin, clang, lld, llvm, nsis.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

JOBS="${JOBS:-2}" # more jobs need more memory
TARGET="x86_64-pc-windows-msvc"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
SETUP="151W-$VERSION-windows-x64-setup.exe"

for tool in cargo-xwin llvm-rc makensis; do
    command -v "$tool" >/dev/null || { echo "Please install '$tool' first." >&2; exit 1; }
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Icon and version that Windows shows in Explorer.
cp assets/icon.ico "$work/icon.ico"
cat >"$work/app.rc" <<EOF
1 ICON "icon.ico"
1 VERSIONINFO
FILEVERSION ${VERSION//./,},0
PRODUCTVERSION ${VERSION//./,},0
{
  BLOCK "StringFileInfo"
  {
    BLOCK "040904b0"
    {
      VALUE "FileDescription", "151W"
      VALUE "ProductName", "151W"
      VALUE "FileVersion", "$VERSION"
      VALUE "ProductVersion", "$VERSION"
      VALUE "OriginalFilename", "151W.exe"
    }
  }
  BLOCK "VarFileInfo" { VALUE "Translation", 0x409, 1200 }
}
EOF
(cd "$work" && llvm-rc /FO app.res app.rc)

cargo xwin rustc --release --locked --target "$TARGET" -j "$JOBS" -- -C "link-arg=$work/app.res"

mkdir -p dist
makensis -V2 \
    "-DVERSION=$VERSION" \
    "-DAPP_EXE=$PWD/target/$TARGET/release/w151.exe" \
    "-DICON=$PWD/assets/icon.ico" \
    "-DFONT_LICENSE=$PWD/assets/text-font-license.txt" \
    "-DOUT_FILE=$PWD/dist/$SETUP" \
    scripts/installer.nsi

(cd dist && sha256sum "$SETUP" | tee "$SETUP.sha256")
