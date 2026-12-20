# Releasing

Releases are made by hand. Nothing is built automatically.

1. Set the new `version` in `Cargo.toml` and run `cargo build` to update `Cargo.lock`.
2. Check the code: `cargo clippy --all-targets` and `cargo test`.
3. Commit and push.
4. Build both versions on Linux, one after another:
   ```bash
   scripts/package-linux.sh
   scripts/package-windows.sh
   ```
   The `.deb`, the `.tar.gz`, the Windows setup and the checksums appear in `dist/`.
5. Install both and check them: login, sound, close button, tray.
6. Create a release with the tag `v0.5.0` on the
   [Releases](https://github.com/it31wasdrexm/151W/releases) page and attach the files,
   **the `.sha256` files too**: without them the app does not update itself.

A Linux build runs only on systems with the same or a newer glibc than the one it was built on,
so build on the oldest system you want to support.

Never put Soloist, API keys or tokens into a release.
