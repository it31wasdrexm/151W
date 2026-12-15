# 151W for Linux (Electron)

Electron by castLabs: it has Widevine and AAC, which the Spotify website needs.
The interface is shared with Windows and lives in [`../ui`](../ui).

| File | Job |
|---|---|
| `src/main.js` | start, window, Widevine |
| `src/tabs.js` | panel and the one open service tab |
| `src/services.js` | list of services and their login pages |
| `src/security.js` | permissions, links, popups |
| `src/panel-ipc.js` | commands for the panel |
| `src/preload.js` | bridge for the panel only |
| `src/performance.js` | Chromium memory settings |
| `scripts/` | memory measurement |

Build and run: [docs/building.md](../docs/building.md).
