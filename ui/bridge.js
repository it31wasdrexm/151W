// Мост к приложению. Интерфейс один на обе системы, а команды у них разные:
// Linux (Electron) даёт window.launcher из preload.js, Windows (Tauri) — свой IPC.
// Глобальный window.__TAURI__ намеренно не включён, поэтому вызываем внутренний invoke.

function createBridge() {
  if (window.launcher) {
    return window.launcher;
  }
  const invoke = window.__TAURI_INTERNALS__?.invoke;
  if (invoke) {
    return {
      listServices: () => invoke("list_services"),
      openTab: (serviceId) => invoke("open_tab", { service: serviceId }),
      showHome: () => invoke("show_home"),
    };
  }
  throw new Error("приложение не подключило мост к интерфейсу");
}

window.bridge = createBridge();
