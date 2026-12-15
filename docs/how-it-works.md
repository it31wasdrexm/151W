# How it works

151W is one window with two parts:

- **Panel**: a small local page from `ui/` (home screen and the top bar).
- **Service tab**: the real Spotify or SoundCloud website, below the bar.

```mermaid
flowchart TD
  P[Panel: ui/<br>home screen + top bar] -->|commands| A{App}
  A -->|Windows| T[Tauri 2 + WebView2]
  A -->|Linux| E[Electron + Chromium]
  T --> W[Service tab: website]
  E --> W
```

## Screens

- **Home** fills the whole window: two big cards, keys <kbd>1</kbd> and <kbd>2</kbd>.
  If a service is open, it keeps playing in the background.
- **Service**: a 44 px top bar with tabs and the website below it.

## One service at a time

```mermaid
stateDiagram-v2
  [*] --> Home
  Home --> Spotify: card or tab
  Home --> SoundCloud: card or tab
  Spotify --> Home: Home (keeps playing)
  SoundCloud --> Home: Home (keeps playing)
  Spotify --> SoundCloud: closes Spotify
  SoundCloud --> Spotify: closes SoundCloud
```

Switching to another service closes the previous one completely, so it uses no memory.
Your login is kept: cookies live in the app profile, not in the page.

## Why two different apps

The Spotify website plays only in a browser engine with **Widevine** (DRM) and the
**AAC** codec.

| Option on Linux | Result |
|---|---|
| WebKitGTK (Tauri on Linux) | no Widevine |
| librespot | Spotify no longer gives it audio keys |
| CEF / Tauri with CEF | Widevine works, but official builds have no AAC |
| Electron by castLabs | Widevine and AAC: works |

On Windows, WebView2 already has both, so the Windows version stays on Tauri.

## Security

- Service websites get no access to the app: on Windows the commands are allowed only
  for the panel (Tauri capabilities), on Linux only the panel has a preload script and
  every command checks its sender.
- On Linux websites run sandboxed, without Node.js, with a short list of permissions.
- Normal links open in your browser; only login pages open inside the app.
- 151W never reads or stores your passwords.

## Project layout

```
ui/        shared interface (home screen and top bar)
windows/   Windows app: Tauri 2 (src-tauri/), memory script
linux/     Linux app: Electron (src/), memory scripts
scripts/   install / update commands for users
assets/    app icon
docs/      this documentation
```
