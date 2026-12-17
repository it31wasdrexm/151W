# Building

You need [Rust](https://rustup.rs) 1.89 or newer.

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

To check the Windows code on Linux:

```bash
rustup target add x86_64-pc-windows-msvc
cargo clippy --target x86_64-pc-windows-msvc
```

This does not build an `.exe`: build that on Windows.
