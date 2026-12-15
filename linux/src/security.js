// Правила для страниц: сайты сервисов не получают доступа к приложению и лишних разрешений.

const { session, shell } = require("electron");

/** Что разрешаем сайтам. Всё остальное (камера, геолокация, уведомления…) запрещено. */
const ALLOWED_PERMISSIONS = new Set(["mediaKeySystem", "fullscreen", "clipboard-sanitized-write"]);
const EXTERNAL_PROTOCOLS = new Set(["https:", "http:"]);

function limitPermissions() {
  session.defaultSession.setPermissionRequestHandler((_contents, permission, callback) => {
    callback(ALLOWED_PERMISSIONS.has(permission));
  });
  session.defaultSession.setPermissionCheckHandler((_contents, permission) => ALLOWED_PERMISSIONS.has(permission));
}

function parseUrl(text) {
  try {
    return new URL(text);
  } catch {
    return null;
  }
}

/** Обычные ссылки открываем в системном браузере, а не в приложении. */
function openExternally(text) {
  const url = parseUrl(text);
  if (url && EXTERNAL_PROTOCOLS.has(url.protocol)) {
    shell.openExternal(url.toString()).catch((error) => console.error(`Не удалось открыть ссылку: ${error.message}`));
  }
}

/** Всплывающие окна входа остаются в приложении, иначе вход не вернётся во вкладку. */
function protectServicePage(contents, service) {
  contents.setWindowOpenHandler(({ url }) => {
    const host = parseUrl(url)?.host;
    if (host && service.authHosts.includes(host)) {
      return { action: "allow" };
    }
    openExternally(url);
    return { action: "deny" };
  });
}

/** Панель — локальная страница: никуда не уходит и окон не открывает. */
function protectPanelPage(contents) {
  contents.on("will-navigate", (event) => event.preventDefault());
  contents.setWindowOpenHandler(() => ({ action: "deny" }));
}

module.exports = { limitPermissions, protectServicePage, protectPanelPage };
