<p align="center">
  <img src="assets/icon.png" width="96" alt="151W icon">
</p>

<h1 align="center">151W</h1>

<p align="center">
  Spotify and SoundCloud in one lightweight window.<br>
  Windows and Linux.
</p>

---

151W is a small launcher for your music services. Open it, click a big card (or press
<kbd>1</kbd> / <kbd>2</kbd>) and you are in Spotify or SoundCloud: the real websites,
logged in with your own account. Only one service is open at a time, so the other one
does not waste memory.

## How it works

```mermaid
flowchart LR
  U([You]) --> H[Home screen<br>two big cards]
  H -->|1| S[Spotify website]
  H -->|2| C[SoundCloud website]
  S <-->|switching closes<br>the other service| C
  S -.Home.-> H
  C -.Home.-> H
```

| | Windows | Linux |
|---|---|---|
| App | Tauri 2 (Rust) | Electron (castLabs build with Widevine) |
| Web engine | WebView2 | Chromium |
| Interface | shared `ui/` | shared `ui/` |

More details: [how it works](docs/how-it-works.md).

## Install

**Linux** (Debian / Ubuntu, x86-64):

```bash
curl -fsSL https://raw.githubusercontent.com/it31wasdrexm/151W/main/scripts/install-linux.sh | bash
```

**Windows** (10 / 11, x64), in PowerShell:

```powershell
irm https://raw.githubusercontent.com/it31wasdrexm/151W/main/scripts/install-windows.ps1 | iex
```

**Update:** run the same command again. It always installs the latest release.

You can also download the `.deb` or the Windows `-setup.exe` by hand from the
[Releases](https://github.com/it31wasdrexm/151W/releases) page.

> You need a Spotify Premium account to play music in the Spotify web player.

## Build it yourself

See [building](docs/building.md). In short:

```bash
# Linux
cd linux && npm install && npm start

# Windows
cd windows/src-tauri && cargo tauri dev
```

## Docs

- [How it works](docs/how-it-works.md)
- [Building](docs/building.md)
- [Releasing](docs/releasing.md)
- [Roadmap](docs/roadmap.md)
- [Memory measurements](docs/memory.md)

## Disclaimer

151W is an unofficial project and is not affiliated with Spotify or SoundCloud.
It shows their own websites and does not block ads or download music.
