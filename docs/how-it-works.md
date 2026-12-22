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
- **Soloist**: the official headless player. 151W starts it on a free local port and stops it
  when you turn 151W off.

## Installing Soloist

Spotify does not allow anyone else to redistribute Soloist, so it is not in our releases. After
login 151W downloads it from `soloist-builds.spotifycdn.com`, unpacks it with the system `tar`,
checks that it starts, and only then puts it in place of the old copy. The same happens when a build
expires (exit code 10). Spotify publishes no checksums, so the protection is HTTPS.

## Updates

When Settings open, 151W asks the GitHub API once for the latest release. If it is newer, the
**Update** button downloads the file for this system and the matching `.sha256` file from the same
release, checks the SHA-256 and only then installs it. Files are taken only from
`github.com/it31wasdrexm/151W/releases/download/`.

- **Windows**: runs the setup with `/S`. It quits the app (`--quit`), installs into the same folder
  and starts the new version.
- **Linux, `.deb`** (the app is in `/usr`): `pkexec apt-get install` asks for the password in a window.
- **Linux, `.tar.gz`**: the program file is replaced in place.

On Linux the new version starts with `--replace`: it asks the old one to quit, waits, then opens.
Settings, pins and the login are not touched.

## In the background

Closing the window frees its memory, the music keeps playing. The window opens again from the tray
or by starting 151W once more: the second start only asks the running copy to show itself.
`151w --quit` turns the running copy off; the Windows installer uses it before an update.
If nobody is logged in, the close button turns the app off.

## Login

OAuth with PKCE, so there is no client secret. The browser opens the Spotify login page and
returns to `http://127.0.0.1:8888/callback`, where 151W listens only while you log in.

## Saving memory

- Only the visible rows of long lists exist, and lists load page by page.
- Covers are scaled down once and saved on disk. Only the ones on screen are in memory.
- While scrolling, rows keep their place in a ring (`src/ui/rows.rs`), so only new rows are laid out.
- The app has its own copy of Noto Sans (regular and bold) without the hinting program, which took a third of the
  CPU time (`assets/build-text-font.py`).
- Icons are a 19 KB font (`assets/build-icons.py` draws it), not pictures.
- One HTTP client for everything and one worker thread instead of one per CPU core.
- The release build optimizes drawing code for speed and everything else for size.
- The library is cached on disk, so the app opens before Spotify answers.
- When the window closes, the open page, the like marks and the cover list are dropped, and on
  Linux the freed memory goes back to the system (`malloc_trim`). The page loads again when the
  window opens.
- On Linux large buffers go straight back to the system, and there are at most two heaps instead of
  one per thread (`src/memory.rs`). Freed memory is also returned when a menu or Settings close.
- Covers are looked up by address without copying it, and loaded track pages are not copied.

## Glass panels

tiny-skia has no backdrop blur, so the glass look is built from cheap parts:

- Panels on the plain background are opaque: a fill, a border and highlights (`src/ui/glass.rs`).
  Large fills are split into tiles (`src/ui/tiles.rs`), because tiny-skia repaints every shape that
  touches the changed area as a whole, and that makes scrolling slow.
- Shadows of the light theme are small pictures for the corners and gradients for the sides
  (`src/ui/shadow.rs`).
- Menus and Settings lie over other content, so they show a blurred picture of the window
  (`src/ui/backdrop.rs`). It is made once, when they open, and freed when they close.
- The page always ends above the player and fades out there with one gradient strip, so nothing
  has to be drawn or blurred under the player.
- Settings → Glass → Off leaves flat panels: no highlights, shadows or blur.

## Artist tracks

Spotify removed the "top tracks" method in 2026, so the artist page searches for
`artist:"Name"` and keeps only the tracks that really belong to this artist.

## Where data is stored

| What | Linux | Windows |
|---|---|---|
| Login token, Soloist key | system keyring | Credential Manager |
| `settings.json`, `pins.json` | `~/.config/w151` | `%APPDATA%\w151` |
| Covers, library copy, Soloist cache | `~/.cache/w151` | `%LOCALAPPDATA%\w151\cache` |
| Soloist program | `~/.local/share/w151/soloist-app` | `%LOCALAPPDATA%\w151\soloist-app` |
| Soloist session | `~/.local/share/w151/soloist` | `%LOCALAPPDATA%\w151\soloist` |

Removing the app does not touch any of this, so a new install continues where the old one stopped.
Pins are local and are not synced with Spotify. A pinned item is shown only in the pinned section of
the sidebar, and goes back to its list when you unpin it. Logging out removes the token and the library copy.

## Security

- Secrets are never written to files or logs.
- The login page is accepted only with the random `state` that 151W sent.
- Soloist is controlled through `127.0.0.1` only. Its key is passed on the command line, so other
  programs of the same user can see it while Soloist runs.
- Test server addresses (`W151_API_URL`, `W151_ACCOUNTS_URL`, `W151_SOLOIST_URL`) work only in debug builds.

## Project layout

```
src/
  main.rs      window settings
  memory.rs    gives freed memory back to the system
  i18n.rs      interface language (Russian or English)
  app.rs       app state, routes, messages
  browser.rs   opens links in your browser
  http.rs      the shared HTTP client
  instance.rs  one running copy per user
  runtime.rs   background threads
  features/    one module per screen or action (auth, home, search, player, ...)
  spotify/     Web API client and login
  soloist/     Soloist process and its WebSocket
  storage/     settings, pins, library cache, secrets
  tray/        tray icon for Linux and Windows
  updater/     updates the app from GitHub releases
  ui/          theme, icons, popup menus, shared widgets, covers, long lists
assets/        app icon, text and icon fonts and the scripts that make them
scripts/       build the Linux and Windows releases
docs/          this documentation
```
