//! Windows (WebView2).

use tauri::Webview;
use tauri::webview::PlatformWebview;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
};
use windows_core::Interface;

use super::MemoryMode;
use crate::error::Error;

pub fn set_memory_mode(webview: &Webview, mode: MemoryMode) -> Result<(), Error> {
    let level = match mode {
        MemoryMode::Normal => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        MemoryMode::Low => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    };

    // with_webview выполняет код в главном потоке позже, поэтому ошибку можно только записать в лог.
    webview.with_webview(move |platform| {
        if let Err(err) = apply_memory_level(&platform, level) {
            eprintln!("Не удалось изменить режим памяти WebView2: {err}");
        }
    })?;
    Ok(())
}

/// В старых версиях WebView2 Runtime нет `ICoreWebView2_19`: тогда будет ошибка в логе, и всё.
fn apply_memory_level(
    platform: &PlatformWebview,
    level: COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL,
) -> windows_core::Result<()> {
    // SAFETY: контроллер живёт, пока живёт webview, а вызов идёт в главном потоке.
    let core = unsafe { platform.controller().CoreWebView2()? };
    let core = core.cast::<ICoreWebView2_19>()?;
    // SAFETY: обычный вызов COM-метода у живого объекта.
    unsafe { core.SetMemoryUsageTargetLevel(level) }
}
