//! Вкладки: панель (общий интерфейс ui/) и одна открытая вкладка сервиса.
//!
//! На главной панель занимает всё окно, а вкладка сервиса прячется, но музыка в ней играет.
//! При переходе на другой сервис прошлая вкладка закрывается целиком, чтобы не занимать память.
//! Вход сохраняется: cookie лежат в профиле WebView2, а не в странице.

use std::sync::{Mutex, PoisonError};

use tauri::{LogicalPosition, LogicalSize, Manager, Url, WebviewBuilder, WebviewUrl, Window};

use crate::error::Error;
use crate::memory;
use crate::services::{self, Service};

pub const PANEL_LABEL: &str = "panel";
/// То же число, что `--bar-height` в ui/style.css.
const PANEL_HEIGHT: f64 = 44.0;

#[derive(Clone, Copy)]
struct TabsSnapshot {
    /// Открытая вкладка сервиса (её страница живёт, даже пока видна главная).
    open: Option<&'static str>,
    is_home_visible: bool,
}

/// Состояние вкладок. Хранится в состоянии приложения (`app.manage`).
pub struct TabsState(Mutex<TabsSnapshot>);

impl Default for TabsState {
    fn default() -> Self {
        Self(Mutex::new(TabsSnapshot {
            open: None,
            is_home_visible: true,
        }))
    }
}

impl TabsState {
    fn get(&self) -> TabsSnapshot {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set(&self, snapshot: TabsSnapshot) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = snapshot;
    }
}

impl TabsSnapshot {
    /// Вкладка сервиса, которую сейчас видно: на главной её не видно.
    fn visible_tab(self) -> Option<&'static str> {
        if self.is_home_visible {
            None
        } else {
            self.open
        }
    }
}

/// Панель создаётся сразу на всё окно: приложение открывается на главной.
pub fn create_panel(window: &Window) -> Result<(), Error> {
    let panel = WebviewBuilder::new(PANEL_LABEL, WebviewUrl::App("index.html".into()));
    window.add_child(panel, LogicalPosition::new(0.0, 0.0), content_size(window)?)?;
    Ok(())
}

/// Открывает вкладку сервиса. Если открыт другой сервис, закрывает его.
pub fn show(window: &Window, service: &'static Service) -> Result<(), Error> {
    match window.get_webview(service.id) {
        Some(webview) => webview.show()?,
        None => {
            close_all_except(window, service.id)?;
            create_service_tab(window, service)?;
        }
    }

    let snapshot = TabsSnapshot {
        open: Some(service.id),
        is_home_visible: false,
    };
    apply(window, snapshot)
}

/// Главная на всё окно. Вкладка сервиса только прячется, музыка продолжает играть.
pub fn show_home(window: &Window) -> Result<(), Error> {
    let state = window.state::<TabsState>().get();
    if let Some(webview) = state.open.and_then(|id| window.get_webview(id)) {
        webview.hide()?;
    }

    let snapshot = TabsSnapshot {
        is_home_visible: true,
        ..state
    };
    apply(window, snapshot)
}

/// Вызывается при любом изменении размера окна, в том числе при сворачивании.
pub fn on_window_resized(window: &Window) -> Result<(), Error> {
    let state = window.state::<TabsState>().get();
    if !window.is_minimized()? {
        fit_to_window(window, state)?;
    }
    memory::update(window, state.visible_tab())
}

fn apply(window: &Window, snapshot: TabsSnapshot) -> Result<(), Error> {
    window.state::<TabsState>().set(snapshot);
    fit_to_window(window, snapshot)?;
    memory::update(window, snapshot.visible_tab())
}

/// Подгоняет панель и вкладки под размер окна и текущий режим.
fn fit_to_window(window: &Window, state: TabsSnapshot) -> Result<(), Error> {
    let window_size = content_size(window)?;

    if let Some(panel) = window.get_webview(PANEL_LABEL) {
        let panel_height = if state.is_home_visible {
            window_size.height
        } else {
            PANEL_HEIGHT
        };
        panel.set_size(LogicalSize::new(window_size.width, panel_height))?;
    }
    if let Some(webview) = state.open.and_then(|id| window.get_webview(id)) {
        webview.set_size(service_area(window_size))?;
    }
    Ok(())
}

fn create_service_tab(window: &Window, service: &Service) -> Result<(), Error> {
    let url = Url::parse(service.url).map_err(|_| Error::InvalidUrl(service.url))?;
    let webview = WebviewBuilder::new(service.id, WebviewUrl::External(url));

    window.add_child(
        webview,
        LogicalPosition::new(0.0, PANEL_HEIGHT),
        service_area(content_size(window)?),
    )?;
    Ok(())
}

fn close_all_except(window: &Window, kept_id: &str) -> Result<(), Error> {
    let others = services::ALL.iter().filter(|s| s.id != kept_id);

    for service in others {
        if let Some(webview) = window.get_webview(service.id) {
            webview.close()?;
        }
    }
    Ok(())
}

fn content_size(window: &Window) -> Result<LogicalSize<f64>, Error> {
    let scale = window.scale_factor()?;
    Ok(window.inner_size()?.to_logical(scale))
}

fn service_area(window_size: LogicalSize<f64>) -> LogicalSize<f64> {
    let height = (window_size.height - PANEL_HEIGHT).max(0.0);
    LogicalSize::new(window_size.width, height)
}
