# Building

You need [Rust](https://rustup.rs) 1.92 or newer.

**Linux** (Debian / Ubuntu) also needs:

```bash
sudo apt install build-essential pkg-config libssl-dev
```

**Windows** also needs Microsoft C++ Build Tools.

| Command | What it does |
|---|---|
| `cargo run` | run the debug version |
| `cargo test` | run the tests |
| `cargo fmt` | format the code |
| `cargo clippy --all-targets` | lint, must have no warnings |
| `cargo build --release` | build `target/release/w151` (`w151.exe` on Windows) |

**Less than 16 GB of RAM?** Add `-j 2` to the cargo commands and do not run two builds at once,
otherwise the system may run out of memory.

## Windows build on Linux

Needs `sudo apt install clang lld llvm nsis`, `cargo install cargo-xwin` and
`rustup target add x86_64-pc-windows-msvc`. The first build downloads the Windows SDK (about 1 GB).

| Command | What it does |
|---|---|
| `cargo clippy --target x86_64-pc-windows-msvc` | check the Windows code |
| `scripts/package-windows.sh` | build the installer into `dist/` |
