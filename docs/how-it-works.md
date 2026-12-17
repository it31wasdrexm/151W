# How it works

```mermaid
flowchart LR
  U([You]) --> A[151W window<br>Rust + iced]
  A -->|library, search, likes,<br>start playback| W[Spotify Web API]
  A <-->|pause, seek, volume, queue<br>WebSocket on 127.0.0.1| S[Soloist process]
  W -->|play on this device| S
  S --> O([Sound])
```

- **Window**: drawn by [iced](https://iced.rs) with software rendering (tiny-skia), so it needs
  no browser engine and no graphics card.
- **Web API**: a thin client in `src/spotify/`. It renews the token by itself and waits when
  Spotify answers `429`.
- **Soloist**: the official headless player. 151W starts it together with the app on a free
  local port and stops it when the window closes.

## Login

OAuth with PKCE, so there is no client secret. The browser opens the Spotify login page and
returns to `http://127.0.0.1:8888/callback`, where 151W listens only while you log in.

## Saving memory

- Only the visible rows of long lists exist, and lists load page by page.
- Covers are scaled down once and saved on disk. Only the ones on screen are in memory.
- While scrolling, rows keep their place in a ring (`src/ui/rows.rs`), so only new rows are laid out.
- The app has its own copy of Noto Sans without the hinting program, which took a third of the
  CPU time (`assets/build-text-font.py`).
- Icons are a 19 KB font (`assets/build-icons.py` draws it), not pictures.
- One HTTP client for everything and two worker threads instead of one per CPU core.
- The release build optimizes drawing code for speed and everything else for size.
- The library is cached on disk, so the app opens before Spotify answers.

## Artist tracks

Spotify removed the "top tracks" method in 2026, so the artist page searches for
`artist:"Name"` and keeps only the tracks that really belong to this artist.

## Where data is stored

| What | Linux | Windows |
|---|---|---|
| Login token, Soloist key | system keyring | Credential Manager |
| `settings.json`, `pins.json` | `~/.config/w151` | `%APPDATA%\w151` |
| Covers, library copy, Soloist cache | `~/.cache/w151` | `%LOCALAPPDATA%\w151\cache` |
| Soloist session | `~/.local/share/w151/soloist` | `%LOCALAPPDATA%\w151\soloist` |

Pins are local and are not synced with Spotify. Logging out removes the token and the library copy.

## Security

- Secrets are never written to files or logs.
- The login page is accepted only with the random `state` that 151W sent.
- Soloist is controlled through `127.0.0.1` only. Its key is passed on the command line, so other
  programs of the same user can see it while Soloist runs.
- Test server addresses (`W151_API_URL`, `W151_ACCOUNTS_URL`) work only in debug builds.

## Project layout

```
src/
  main.rs      window settings
  app.rs       app state, routes, messages
  browser.rs   opens links in your browser
  http.rs      the shared HTTP client
  runtime.rs   background threads
  features/    one module per screen or action (auth, home, search, player, ...)
  spotify/     Web API client and login
  soloist/     Soloist process and its WebSocket
  storage/     settings, pins, library cache, secrets
  ui/          theme, icons, popup menus, shared widgets, covers, long lists
assets/        app icon, text and icon fonts and the scripts that make them
scripts/       builds the Linux release
docs/          this documentation
```
