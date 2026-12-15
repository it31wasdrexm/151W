// Мост только для панели: три команды и ничего больше. Сайтам сервисов preload не подключается.

const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("launcher", {
  listServices: () => ipcRenderer.invoke("list-services"),
  openTab: (serviceId) => ipcRenderer.invoke("open-tab", serviceId),
  showHome: () => ipcRenderer.invoke("show-home"),
});
