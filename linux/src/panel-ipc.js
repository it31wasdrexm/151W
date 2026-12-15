// Команды, которые вызывает панель (ui/). Сайты сервисов вызвать их не могут:
// у них нет preload, а каждый запрос проверяется на отправителя.

const { ipcMain } = require("electron");

const { findService, publicServiceList } = require("./services");

function registerPanelIpc(tabs) {
  const fromPanel = (event) => event.sender === tabs.panelContents;

  ipcMain.handle("list-services", (event) => {
    if (!fromPanel(event)) {
      throw new Error("запрос не от панели");
    }
    return publicServiceList();
  });

  ipcMain.handle("open-tab", (event, serviceId) => {
    if (!fromPanel(event)) {
      throw new Error("запрос не от панели");
    }
    const service = typeof serviceId === "string" ? findService(serviceId) : null;
    if (!service) {
      throw new Error(`неизвестный сервис: ${serviceId}`);
    }
    tabs.show(service);
  });

  ipcMain.handle("show-home", (event) => {
    if (!fromPanel(event)) {
      throw new Error("запрос не от панели");
    }
    tabs.showHome();
  });
}

module.exports = { registerPanelIpc };
