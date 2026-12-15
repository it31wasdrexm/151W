#!/usr/bin/env bash
# Сравнивает память лаунчера с разными настройками из src/performance.js.
# Для каждого варианта: запуск, ты включаешь музыку, ожидание, замер, закрытие.
#
# Использование:
#   ./scripts/compare-memory.sh                     # все варианты
#   ./scripts/compare-memory.sh none no-gpu         # только эти (через пробел)
set -euo pipefail

APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ELECTRON_BIN="$APP_DIR/node_modules/electron/dist/electron"
MEASURE="$APP_DIR/scripts/measure-memory.sh"
RESULTS="$APP_DIR/scripts/memory-results.txt"

SETTLE_SECONDS=30
DEFAULT_VARIANTS=(none no-gpu no-gpu,in-process-gpu)

if pgrep -f -- "^$ELECTRON_BIN" >/dev/null; then
    echo "Сначала закрой лаунчер." >&2
    exit 1
fi

variants=("$@")
[[ ${#variants[@]} -eq 0 ]] && variants=("${DEFAULT_VARIANTS[@]}")

CLOSE_TIMEOUT_SECONDS=15

# Ждём, пока закроются и дочерние процессы: иначе следующий запуск падает на GPU-процессе.
stop_app() {
    local pid="$1"
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    for _ in $(seq "$CLOSE_TIMEOUT_SECONDS"); do
        pgrep -f -- "^$ELECTRON_BIN" >/dev/null || return 0
        sleep 1
    done
    echo "Процессы лаунчера не закрылись за ${CLOSE_TIMEOUT_SECONDS} с, закрываю принудительно." >&2
    pkill -KILL -f -- "^$ELECTRON_BIN" || true
}

measure_variant() {
    local variant="$1"
    echo
    echo "===== $variant ====="
    W151_TUNING="$variant" "$ELECTRON_BIN" "$APP_DIR" >/dev/null 2>&1 &
    local pid=$!

    read -r -p "Открой Spotify, включи трек и нажми Enter… "
    echo "Жду ${SETTLE_SECONDS} с, пока память устоится…"
    sleep "$SETTLE_SECONDS"
    local report
    report="$("$MEASURE")"
    echo "$report"

    local played
    read -r -p "Музыка играла без сбоев? (y/n) " played
    stop_app "$pid"

    local total
    total="$(grep -o 'Итого: [0-9]* МБ' <<<"$report")"
    printf '%-28s %-16s играло: %s\n' "$variant" "$total" "$played" >> "$RESULTS"
}

echo "--- $(date '+%Y-%m-%d %H:%M') ---" >> "$RESULTS"
for variant in "${variants[@]}"; do
    measure_variant "$variant"
done

echo
echo "===== Сводка (сохранена в $RESULTS) ====="
tail -n "$((${#variants[@]} + 1))" "$RESULTS"
