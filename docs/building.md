# Building

## Linux

Needs Node.js 22+ and npm.

```bash
cd linux
npm install
```

One time, allow the Chromium sandbox (needed only for `npm start`, the `.deb` does it itself):

```bash
sudo chown root:root node_modules/electron/dist/chrome-sandbox
sudo chmod 4755 node_modules/electron/dist/chrome-sandbox
```

| Command | What it does |
|---|---|
| `npm start` | run the app |
| `npm run check` | syntax check of all JavaScript |
| `npm run dist` | build `dist/151W-<version>-linux-amd64.deb` |
| `sudo apt install ./dist/151W-*.deb` | install your build |

On first start Electron downloads Widevine into `~/.config/151W`.

**CPU without AVX2** (for example Intel 3rd gen): Electron's installer may crash with
"Illegal instruction" while unpacking. The archive is already downloaded, so unpack it by hand:

```bash
unzip -q ~/.cache/electron/*/electron-v*-linux-x64.zip -d node_modules/electron/dist
printf electron > node_modules/electron/path.txt
mv node_modules/electron/dist/electron.d.ts node_modules/electron/
```

## Windows

Needs [Rust](https://rustup.rs), Microsoft C++ Build Tools and the Tauri CLI
(`cargo install tauri-cli --version "^2"`). WebView2 is already part of Windows 10/11.

| Command (in `windows/src-tauri`) | What it does |
|---|---|
| `cargo tauri dev` | run the app |
| `cargo clippy` | lint |
| `cargo tauri build` | build `target/release/bundle/nsis/151W_<version>_x64-setup.exe` |

The Windows code can be checked on Linux too (`cargo clippy`), but not built into an installer.

## Memory

- Linux: `linux/scripts/measure-memory.sh` (running app) and `linux/scripts/compare-memory.sh`.
- Windows: `windows/scripts/measure-memory.ps1`.

Results go to [memory.md](memory.md).
