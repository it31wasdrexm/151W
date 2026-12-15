// Интерфейс лаунчера: главная с большими карточками и тонкая панель вкладок сверху.
// В режиме "home" страница занимает всё окно, в режиме "service" видна только панель.

/** Вид карточек. Сервис без записи здесь получит общую иконку и цвет. */
const LOOKS = {
  spotify: { icon: "icon-spotify", color: "#1ed760", text: "Music, podcasts and your library" },
  soundcloud: { icon: "icon-soundcloud", color: "#ff5500", text: "Tracks from independent artists" },
};
const DEFAULT_LOOK = { icon: "icon-music", color: "#a1a1aa", text: "" };

const tabsElement = document.querySelector(".tabs");
const cardsElement = document.getElementById("cards");
const statusElement = document.getElementById("status");

/** Какая вкладка сервиса открыта (её страница живёт, даже пока видна главная). */
let openServiceId = null;

function showStatus(text) {
  statusElement.textContent = text;
}

function svgIcon(iconId, className) {
  const namespace = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(namespace, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.classList.add(className);
  const use = document.createElementNS(namespace, "use");
  use.setAttribute("href", `#${iconId}`);
  svg.append(use);
  return svg;
}

function textElement(tag, className, text) {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

/** Помечает текущую вкладку на панели и открытую вкладку на главной. */
function render(mode) {
  document.body.dataset.mode = mode;
  const current = mode === "home" ? "home" : openServiceId;
  for (const tab of tabsElement.querySelectorAll(".tab")) {
    tab.classList.toggle("active", tab.dataset.target === current);
  }
  for (const card of cardsElement.querySelectorAll(".card")) {
    card.classList.toggle("is-open", card.dataset.target === openServiceId);
  }
}

async function openService(serviceId) {
  try {
    await window.bridge.openTab(serviceId);
    openServiceId = serviceId;
    render("service");
    showStatus("");
  } catch (error) {
    showStatus(`Could not open: ${error}`);
  }
}

async function showHome() {
  try {
    await window.bridge.showHome();
    render("home");
  } catch (error) {
    showStatus(`Could not go home: ${error}`);
  }
}

function addTab(service, look) {
  const tab = document.createElement("button");
  tab.className = "tab";
  tab.type = "button";
  tab.dataset.target = service.id;
  tab.style.setProperty("--accent", look.color);
  tab.append(svgIcon(look.icon, "tab-icon"), textElement("span", "", service.name));
  tab.addEventListener("click", () => openService(service.id));
  tabsElement.append(tab);
}

function addCard(service, look, number) {
  const card = document.createElement("button");
  card.className = "card";
  card.type = "button";
  card.dataset.target = service.id;
  card.style.setProperty("--accent", look.color);

  const badge = document.createElement("span");
  badge.className = "card-badge";
  badge.append(svgIcon(look.icon, "card-icon"));

  card.append(
    textElement("kbd", "card-key", String(number)),
    badge,
    textElement("span", "card-name", service.name),
    textElement("span", "card-text", look.text),
    textElement("span", "card-open", "Open now"),
  );
  card.addEventListener("click", () => openService(service.id));
  cardsElement.append(card);
}

/** На главной цифры 1, 2… открывают сервисы — не надо тянуться мышью. */
function listenToKeys(services) {
  document.addEventListener("keydown", (event) => {
    if (document.body.dataset.mode !== "home" || event.ctrlKey || event.altKey || event.metaKey) {
      return;
    }
    const service = services[Number(event.key) - 1];
    if (service) {
      openService(service.id);
    }
  });
}

async function init() {
  const services = await window.bridge.listServices();
  services.forEach((service, index) => {
    const look = LOOKS[service.id] ?? DEFAULT_LOOK;
    addTab(service, look);
    addCard(service, look, index + 1);
  });
  tabsElement.querySelector('[data-target="home"]').addEventListener("click", showHome);
  listenToKeys(services);
  render("home");
}

init().catch((error) => showStatus(`Error: ${error}`));
