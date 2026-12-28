# Coreflow v0.1.0

First public release — a tiny Windows tray app that keeps CPU cores awake, detects the CPU topology and binds whitelisted games / background apps to the right cores with CPU Sets.

## Highlights

- **One-click unpark** with backup of the original power-plan values and one-click restore.
- **Topology-aware scheduling** (`AsymmetricL3`, `TieredCores` P/E/LPE, `MultiL3`, `LargeL3Single`, `Uniform`, `Unknown`) — auto or custom core sets, optional avoid-core-0.
- **Process whitelist page** — auto-scan installed games (Steam / Epic / common library folders) and running apps, pick an exe with the native dialog, or type an exe name. Separate lists for game processes (high performance) and background processes (low power).
- **Auto policy comparison** — before/after core-tile preview with live state (active / waiting / battery paused / disabled).
- **Battery aware** — automatic unpark and binding pause when running on battery.
- **Apple-style UI** — action blue, white/parchment surfaces, hairline cards, 6 languages (EN / ES / PT / 中文 / 日本語 / 한국어), light and dark themes.
- **Single instance** — a second launch exits instead of opening another window/tray icon.
- **Guardian** — re-applies the setting if Windows or an OEM tool reverts it.
- **CLI** — `coreflow --on`, `--off`, `--status`, `--report`, `--scan`, `--scan-bg`.

## Install

Download `Coreflow-v0.1.0-win64.zip`, extract `coreflow.exe` and run it. Windows 10 / 11 x64.

## Notes

- Unparking removes wake-up latency and costs a little power/heat; measure before believing FPS claims.
- MIT License.
