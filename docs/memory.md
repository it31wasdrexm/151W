# Memory measurements

Measured on Linux as PSS (shared memory is split fairly between processes), in MB.

| Scenario | 151W | Soloist | Total |
|---|---|---|---|
| Library open, nothing playing (debug build, v0.2.0) | 52 | 53 | 105 |
| Music playing (release build) | | | |
| Windows, music playing | | | |

Optimizations of 2026-12-17, 151W without Soloist, the same test path with a mock server
(home, 180 steps of scrolling, home):

| | v0.2.0 at first | After |
|---|---|---|
| Private memory, MB | 15.5 | 8.4 |
| Live heap, MB (before the last round) | 8.0 | 4.4 |
| Start, ms of CPU | 260 | 120-240 |
| Scrolling, ms of CPU | 3000 | 2500 |
| Threads | 13-29 | 7 |

v0.3.0 on the same path, another measuring setup (tray included): private memory 9.8 -> 9.0 MB,
threads 12 -> 6, scrolling about the same.

Target: 80–100 MB on Linux, 100–150 MB on Windows.

How to measure on Linux while the app is running:

```bash
for name in w151 soloist; do
  for pid in $(pgrep -x "$name"); do
    echo "$name $(awk '/^Pss:/ {print int($2/1024)}' /proc/$pid/smaps_rollup) MB"
  done
done
```
