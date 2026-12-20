<p align="center">
  <img src="assets/icon.png" width="96" alt="151W icon">
</p>

<h1 align="center">151W</h1>

<p align="center">
  A lightweight music player for slow PCs. Works with your Spotify Premium account.<br>
  Windows and Linux.
</p>

---

151W is a small native app written in Rust. There is no browser inside: it draws its own
window, asks the Spotify Web API for your library and plays music through
[Spotify Soloist](https://developer.spotify.com/documentation/soloist), a small official
player that runs in the background.

## Features

- Your playlists, followed artists and Liked Songs one click away
- Search for tracks, artists, albums and playlists
- Artist pages with tracks, albums and singles
- Like tracks, add them to the queue or to a playlist, remove them from your playlists
- Play, pause, skip, seek, volume, shuffle and repeat (the whole list or one track)
- Dark (pure black) and light themes
- Pin any playlist, album or artist to the top of the sidebar from its right-click menu
- Click an artist's name in any track list to open the artist
- Keeps playing when the window is closed: control it from the tray icon
- Updates itself: when a new release is out, press **Обновить** (**Update**) in Settings

## What you need

151W does not come with any keys: everyone uses their own.

- A **Spotify Premium** account
- A **Client ID** from the [Spotify Dashboard](https://developer.spotify.com/dashboard)
- A **Soloist API key** from [the same site](https://developer.spotify.com/dashboard/soloist)

## Install

Download the app from the [Releases](https://github.com/it31wasdrexm/151W/releases) page
(version 0.3.0 or newer), or [build it yourself](docs/building.md).

- **Linux** (Debian / Ubuntu): `sudo apt install ./151W-*-linux-amd64.deb`
- **Windows** (10 / 11, x64): run the `-setup.exe`. It does not ask for administrator rights.

Settings, pins and the login stay on the computer when you remove or update the app.
Newer versions are installed from Settings, without downloading the setup again.

## First start

1. Create an app in the [Spotify Dashboard](https://developer.spotify.com/dashboard) and add
   this Redirect URI: `http://127.0.0.1:8888/callback`
2. Create a [Soloist API key](https://developer.spotify.com/dashboard/soloist). Keep it private.
3. Start 151W, fill in the Client ID and the Soloist key, then press the login button.
   151W downloads Soloist (about 15 MB) from Spotify by itself.
4. Once only: open the Spotify app on a phone or PC in the same network, with the same account,
   and choose the device **151W (your computer name)**.

After that 151W works on its own.

The close button only closes the window. To turn 151W off, use **Выключить** (**Quit**) in the tray menu or
in the menu of your avatar.

> A Soloist build works for 90 days. When it expires, 151W downloads the new one.
> By using Soloist you accept the
> [Spotify Terms of Use](https://www.spotify.com/legal/end-user-agreement/).

The interface is in Russian or English: choose the language in Settings.

## Docs

- [How it works](docs/how-it-works.md)
- [Building](docs/building.md)
- [Releasing](docs/releasing.md)
- [Memory measurements](docs/memory.md)
- [Roadmap](docs/roadmap.md)

## Licenses
- [MIT LICENSE](LICENSE)

## Disclaimer

151W is an unofficial, non-commercial project and is not affiliated with Spotify.
It does not block ads or download music.
