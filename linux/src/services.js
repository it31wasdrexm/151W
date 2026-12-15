// Список музыкальных сервисов. Новый сервис = одна запись в SERVICES.

/**
 * authHosts: адреса страниц входа. Только им разрешено открываться
 * всплывающим окном внутри приложения, остальные ссылки уходят в обычный браузер.
 */
const SERVICES = [
  {
    id: "spotify",
    name: "Spotify",
    url: "https://open.spotify.com",
    authHosts: ["accounts.spotify.com", "challenge.spotify.com", "accounts.google.com", "appleid.apple.com", "www.facebook.com"],
  },
  {
    id: "soundcloud",
    name: "SoundCloud",
    url: "https://soundcloud.com",
    authHosts: ["secure.soundcloud.com", "accounts.google.com", "appleid.apple.com", "www.facebook.com"],
  },
];

function findService(id) {
  return SERVICES.find((service) => service.id === id) ?? null;
}

/** То, что видит панель: без служебных полей. */
function publicServiceList() {
  return SERVICES.map(({ id, name }) => ({ id, name }));
}

module.exports = { findService, publicServiceList };
