# 151W for Windows (Tauri 2)

WebView2 has Widevine and AAC, so the Spotify website works out of the box.
The interface is shared with Linux and lives in [`../ui`](../ui).

| File | Job |
|---|---|
| `src-tauri/src/main.rs` | start and window |
| `src-tauri/src/tabs.rs` | panel and the one open service tab |
| `src-tauri/src/services.rs` | list of services |
| `src-tauri/src/commands.rs` | commands for the panel |
| `src-tauri/src/memory.rs` | WebView2 memory level for hidden pages |
| `src-tauri/src/platform/` | Windows code; `linux.rs` is a stub for `cargo check` |
| `src-tauri/capabilities/` | command permissions, panel only |
| `scripts/measure-memory.ps1` | memory measurement |

Build and run: [docs/building.md](../docs/building.md).
