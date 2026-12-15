// Настройки Chromium для экономии памяти. Применять до app.whenReady().
// Каждую можно включить по имени, чтобы замерить отдельно (scripts/compare-memory.sh).

const { app } = require("electron");

/** Переменная окружения со списком настроек через запятую; "none" — без настроек. */
const TUNING_ENV = "W151_TUNING";

const TUNINGS = {
  "no-gpu": () => app.disableHardwareAcceleration(),
  "in-process-gpu": () => app.commandLine.appendSwitch("in-process-gpu"),
};

/**
 * Замеры 2026-12-15, Spotify играет: без настроек 717 МБ, no-gpu 623 МБ,
 * in-process-gpu поверх него ещё около −40 МБ. Другие флаги (low-end, js-small,
 * отключение функций и изоляции сайтов) дали меньше 30 МБ или ничего — убраны.
 */
const DEFAULT_TUNINGS = ["no-gpu", "in-process-gpu"];

function selectedTunings() {
  const fromEnv = process.env[TUNING_ENV];
  if (!fromEnv) {
    return DEFAULT_TUNINGS;
  }
  if (fromEnv === "none") {
    return [];
  }
  return fromEnv.split(",").map((name) => name.trim());
}

function applyTunings() {
  for (const name of selectedTunings()) {
    const apply = TUNINGS[name];
    if (apply) {
      apply();
    } else {
      console.error(`Неизвестная настройка памяти: ${name}`);
    }
  }
}

module.exports = { applyTunings };
