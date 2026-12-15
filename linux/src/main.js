// Запуск: одно окно, Widevine для Spotify, панель и вкладки.

const { app, BaseWindow, components } = require("electron");

const { registerPanelIpc } = require("./panel-ipc");
const { applyTunings } = require("./performance");
const { limitPermissions } = require("./security");
const { Tabs } = require("./tabs");

const APP_TITLE = "151W";
/** Тот же цвет, что фон интерфейса (--bg в ui/style.css), чтобы окно не мигало белым. */
const BACKGROUND = "#0a0a0c";

/**
 * Сайты видят обычный Chrome: с «Electron» в User-Agent Spotify может
 * посчитать браузер неподдерживаемым.
 */
function useChromeUserAgent() {
  app.userAgentFallback = app.userAgentFallback
    .replace(/ Electron\/\S+/, "")
    .replace(new RegExp(` ${app.getName()}/\\S+`), "");
}

function createMainWindow() {
  const window = new BaseWindow({
    title: APP_TITLE,
    width: 1200,
    height: 800,
    minWidth: 600,
    minHeight: 400,
    backgroundColor: BACKGROUND,
  });
  const tabs = new Tabs(window);
  registerPanelIpc(tabs);
}

/**
 * Castlabs Electron сам скачивает Widevine при первом запуске. Без него Spotify не играет,
 * но SoundCloud работает, поэтому при ошибке приложение всё равно запускается.
 */
async function prepareWidevine() {
  try {
    await components.whenReady();
  } catch (error) {
    console.error(`Widevine недоступен, Spotify играть не будет: ${error.message}`);
  }
}

async function start() {
  await app.whenReady();
  limitPermissions();
  await prepareWidevine();
  createMainWindow();
}

function main() {
  // Второй экземпляр делил бы профиль с первым, поэтому просто выходим.
  if (!app.requestSingleInstanceLock()) {
    app.quit();
    return;
  }
  useChromeUserAgent();
  applyTunings();
  app.on("window-all-closed", () => app.quit());

  start().catch((error) => {
    console.error(`Не удалось запустить приложение: ${error.message}`);
    app.exit(1);
  });
}

main();
