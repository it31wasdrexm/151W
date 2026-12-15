//! Linux: только чтобы проверять код (`cargo check`, `cargo clippy`) на машине разработчика.
//! Настоящая версия для Linux — на Electron, в папке `linux/` в корне проекта.

use tauri::Webview;

use super::MemoryMode;
use crate::error::Error;

pub fn set_memory_mode(_webview: &Webview, _mode: MemoryMode) -> Result<(), Error> {
    Ok(())
}
