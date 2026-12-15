#!/usr/bin/env bash
# Память запущенного лаунчера: главный процесс Electron и все его потомки.
# PSS честнее RSS: общие библиотеки делятся между процессами, а не считаются много раз.
# Для процессов в песочнице PSS закрыт, для них оценка (см. private_rss_kib).
set -euo pipefail

APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ELECTRON_BIN="$APP_DIR/node_modules/electron/dist/electron"

list_descendants() {
    local pid="$1"
    echo "$pid"
    for child in $(pgrep -P "$pid"); do
        list_descendants "$child"
    done
}

pss_kib() {
    awk '/^Pss:/ { print $2 }' "/proc/$1/smaps_rollup" 2>/dev/null
}

# Страницы в песочнице Chromium закрывают smaps_rollup. Тогда берём их собственную память
# (RssAnon + RssShmem) из /proc/PID/status: без общих библиотек, поэтому близко к PSS.
private_rss_kib() {
    awk '/^(RssAnon|RssShmem):/ { sum += $2 } END { print sum + 0 }' "/proc/$1/status" 2>/dev/null || echo 0
}

# Роль процесса Chromium: browser, renderer, gpu-process, utility (audio, network, cdm)…
process_role() {
    local args
    args="$(tr '\0' ' ' < "/proc/$1/cmdline" 2>/dev/null || true)"
    local role="browser"
    [[ "$args" =~ --type=([a-z-]+) ]] && role="${BASH_REMATCH[1]}"
    [[ "$args" =~ --utility-sub-type=([A-Za-z0-9_.]+) ]] && role="$role: ${BASH_REMATCH[1]##*.}"
    echo "$role"
}

MAIN_PID="$(pgrep -o -f -- "^$ELECTRON_BIN" || true)"
if [[ -z "$MAIN_PID" ]]; then
    echo "Лаунчер не запущен: сначала npm start" >&2
    exit 1
fi

total_kib=0
estimated=0
rows=""
for pid in $(list_descendants "$MAIN_PID"); do
    kib="$(pss_kib "$pid" || true)"
    mark=" "
    if [[ -z "$kib" ]]; then
        kib="$(private_rss_kib "$pid")"
        mark="≈"
        estimated=1
    fi
    total_kib=$((total_kib + kib))
    rows+="$(printf '%6d МБ %s %s' "$((kib / 1024))" "$mark" "$(process_role "$pid")")"$'\n'
done

printf '%s' "$rows" | sort -rn
echo "Итого: $((total_kib / 1024)) МБ"
if [[ "$estimated" == 1 ]]; then
    echo "≈ — процесс в песочнице: его PSS закрыт, показана его собственная память (RssAnon + RssShmem)."
fi
