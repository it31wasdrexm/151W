# Releasing

Releases are made by hand. Nothing is built automatically.

1. Set the new `version` in `Cargo.toml` and run `cargo build` to update `Cargo.lock`.
2. Check the code: `cargo clippy --all-targets` and `cargo test`.
3. Commit and push.
4. Build on Linux:
   ```bash
   scripts/package-linux.sh
   ```
   It puts the `.deb`, the `.tar.gz` and their checksums into `dist/`.
5. Build on Windows with `cargo build --release` and take `target\release\w151.exe`.
6. Create a release with the tag `v0.2.0` on the
   [Releases](https://github.com/it31wasdrexm/151W/releases) page and attach the files.

A Linux build runs only on systems with the same or a newer glibc than the one it was built on,
so build on the oldest system you want to support.

Never put Soloist, API keys or tokens into a release.
