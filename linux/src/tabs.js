// Вкладки: панель (общий интерфейс ui/) и одна открытая вкладка сервиса.
// На главной панель занимает всё окно, а вкладка сервиса прячется, но музыка в ней играет.
// При переходе на другой сервис прошлая вкладка закрывается целиком, чтобы не занимать память.
// Вход сохраняется: cookie лежат в профиле, а не в странице.

const path = require("node:path");
const { app, WebContentsView } = require("electron");

const { protectPanelPage, protectServicePage } = require("./security");

/** То же число, что --bar-height в ui/style.css. */
const PANEL_HEIGHT = 44;
const PANEL_PRELOAD = path.join(__dirname, "preload.js");

/**
 * Общие настройки для всех страниц: без Node.js и в песочнице.
 * Проверка орфографии плееру не нужна, а словари занимают память.
 */
const SAFE_PREFERENCES = { contextIsolation: true, sandbox: true, nodeIntegration: false, spellcheck: false };

/** Интерфейс общий с Windows: при разработке лежит в корне проекта, в сборке — в resources. */
function panelPage() {
  const uiDir = app.isPackaged ? path.join(process.resourcesPath, "ui") : path.join(__dirname, "..", "..", "ui");
  return path.join(uiDir, "index.html");
}

class Tabs {
  constructor(window) {
    this.window = window;
    /** Открытая вкладка сервиса: { id, view } или null. */
    this.current = null;
    this.isHomeVisible = true;
    this.panel = this.createPanel();
    this.window.on("resize", () => this.fitToWindow());
    this.fitToWindow();
  }

  get panelContents() {
    return this.panel.webContents;
  }

  createPanel() {
    const panel = new WebContentsView({ webPreferences: { ...SAFE_PREFERENCES, preload: PANEL_PRELOAD } });
    protectPanelPage(panel.webContents);
    this.window.contentView.addChildView(panel);
    panel.webContents.loadFile(panelPage());
    return panel;
  }

  /** Открывает вкладку сервиса. Если открыт другой сервис, закрывает его. */
  show(service) {
    if (this.current?.id !== service.id) {
      this.closeCurrent();
      this.current = { id: service.id, view: this.createServiceView(service) };
    }
    this.current.view.setVisible(true);
    this.isHomeVisible = false;
    this.fitToWindow();
  }

  /** Главная на всё окно. Вкладка сервиса только прячется, музыка продолжает играть. */
  showHome() {
    this.current?.view.setVisible(false);
    this.isHomeVisible = true;
    this.fitToWindow();
  }

  closeCurrent() {
    if (!this.current) {
      return;
    }
    const { view } = this.current;
    this.window.contentView.removeChildView(view);
    view.webContents.close();
    this.current = null;
  }

  createServiceView(service) {
    const view = new WebContentsView({ webPreferences: SAFE_PREFERENCES });
    protectServicePage(view.webContents, service);
    this.window.contentView.addChildView(view);
    view.setBounds(this.serviceArea());
    // Если вкладку закрыли, пока она грузилась, загрузка прерывается: это не ошибка.
    view.webContents.loadURL(service.url).catch((error) => {
      if (!view.webContents.isDestroyed()) {
        console.error(`Не удалось открыть ${service.name}: ${error.message}`);
      }
    });
    return view;
  }

  fitToWindow() {
    const { width, height } = this.window.getContentBounds();
    const panelHeight = this.isHomeVisible ? height : PANEL_HEIGHT;
    this.panel.setBounds({ x: 0, y: 0, width, height: panelHeight });
    this.current?.view.setBounds(this.serviceArea());
  }

  serviceArea() {
    const { width, height } = this.window.getContentBounds();
    return { x: 0, y: PANEL_HEIGHT, width, height: Math.max(height - PANEL_HEIGHT, 0) };
  }
}

module.exports = { Tabs };
