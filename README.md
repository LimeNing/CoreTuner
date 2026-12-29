<div align="center">

<img src="docs/images/logo.png" width="96" alt="CoreTuner logo">

# CoreTuner

**Unpark your CPU cores in one click.**<br>
A tiny, fast Windows tray app that keeps every core awake — with a clean, modern interface.

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0891b2)
![Built with](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust-22c7d6)
![License](https://img.shields.io/badge/license-MIT-67e8f9)

<img src="docs/images/hero.png" alt="CoreTuner dashboard — actual app screenshot" width="100%">

</div>

---

## Why

Windows *parks* idle CPU cores (puts them into a deep sleep state) to save power. Waking a parked core
costs latency, which can show up as stutter in games and slower reaction in bursty workloads.
CoreTuner flips the hidden power-plan switch that controls this, shows you what every core is doing
right now, and keeps the setting in place.

> Unparking does not make a CPU faster by itself. It removes wake-up latency, and costs some power and heat.
> Measure before you believe anyone's FPS claims, including ours.

## What's new in 1.0.1

- **Renamed from Coreflow to CoreTuner**; version 1.0.1 and new app identity `com.coretuner.desktop`.
  Upstream attribution and license notices are unchanged.
- **Hybrid CPU scheduling**: on P/E/LPE CPUs the automatic policy now binds whitelisted games to the
  performance (P) cores and background-whitelisted processes to the efficiency (E/LPE) cores. The optional
  “avoid lowest physical core” switch applies to hybrid and uniform topologies (X3D keeps its large-L3 binding).
- **Whitelist & launcher improvements**: search only filters candidates; manual exe entry and the exe-file
  picker are the single add path; the built-in Launch button remembers scanned paths. A local program index
  (Start Menu / Desktop shortcuts, desktop exes, per-user Programs) is listed in the candidates and searched
  with Chinese, full pinyin, initials and separator-insensitive fuzzy matching; ticking a local program saves
  its full path, and launching an entry without a saved path lets you pick the exe (a differently named pick
  is added with its path and launched).
- **Dashboard records**: optional screen-update FPS and CPU-scheduling charts (memory-only, ~2 minutes; see Privacy).
- **Frosted-glass UI refresh**: translucent frosted cards/inputs/tiles, blue gradient pill actions, dark-glass
  title bar and full dark-theme parity. The previous theme is backed up under `backups/2026-12-29-flat-ui/`.

## Features

- **One-click unpark**, with a backup of your original values and a one-click restore.
- **Live per-core view**: usage, frequency and parked state for every logical core.
- **Guardian**: re-applies the setting if Windows or an OEM tool reverts it.
- **Per-process rules**: unpark only while `game.exe` (or anything you list) is running.
- **Tray app with a themed menu**, opens instantly and stays out of your way.
- **Light on resources**: about 2 MB of RAM and no measurable CPU while idle in the tray (measured on the author's machine).
- **Starts with Windows** (hidden in the tray) and can keep running in the background after you close the window.
- **Dark and light themes**, plus 6 languages: English, Español, Português, 中文, 日本語, 한국어.
- **Topology-aware CPU Set scheduling**: detects P/E/LPE, asymmetric-L3 (X3D), multi-L3 and uniform topologies; key-thread placement on top.
- **Whitelists & game launcher**: scan Steam/Epic/common folders and running apps, add exe files manually, isolate background processes, launch whitelisted games.
- **Local program index & fuzzy search**: Start Menu/Desktop shortcuts and local programs are listed with paths and searched by Chinese, pinyin (`wan'mei`), initials (`wm`) and subsequence.
- **Optional dashboard records**: screen-update FPS (DXGI desktop duplication + frame-change detection, *not* in-game render FPS) and CPU/scheduling state, kept in RAM only.
- **Frosted glass UI**: light/dark frosted surfaces, blue pill actions, dark glass title bar.
- **Command line** for scripts: `coretuner --on`, `--off`, `--status`.
- No telemetry, no network access, no administrator rights needed in our testing.

## Screenshots

| Dashboard (dark) | Dashboard (light) |
|---|---|
| <img src="docs/images/main-dark.png" alt="Dashboard, dark theme"> | <img src="docs/images/main-light.png" alt="Dashboard, light theme"> |

| Core binding | Process whitelist |
|---|---|
| <img src="docs/images/bind.png" alt="Core binding page"> | <img src="docs/images/whitelist.png" alt="Process whitelist page"> |

| Settings | Core monitor & records |
|---|---|
| <img src="docs/images/settings.png" alt="Settings panel"> | <img src="docs/images/hero.png" alt="CoreTuner dashboard"> |

Screenshots were captured from the real CoreTuner app on the author's machine.

## Design system

The CoreTuner 1.0.1 visual language — frosted glass surfaces, blue capsule actions, green switches,
dark frosted title bar — is documented in [DESIGN.md](DESIGN.md) using the
[Stitch DESIGN.md](https://stitch.withgoogle.com/docs/design-md/specification/) format (YAML token
frontmatter, design rationale, components, do's and don'ts, agent prompt templates). The Apple
analysis that supplied the original type/layout skeleton is kept in
[docs/references/design-md-apple.md](docs/references/design-md-apple.md).

## How it works

Windows exposes core parking as hidden settings of the active power plan (subgroup `SUB_PROCESSOR`):

| Setting | Alias | GUID | Value |
|---|---|---|---|
| Minimum parked cores | `CPMINCORES` | `0cc5b647-c1df-4637-891a-dec35c318583` | `100` disables parking |
| Same, second core class (hybrid CPUs) | `CPMINCORES1` | `0cc5b647-c1df-4637-891a-dec35c318584` | `100` disables parking |

CoreTuner reads and writes them through the Windows power API (`PowerReadACValueIndex`,
`PowerWriteACValueIndex` and their `DC` variants, then `PowerSetActiveScheme`), so no `powercfg` process is
spawned. Both the plugged-in and on-battery values are handled. Before the first change it stores your
original values in `%APPDATA%\unpark-cpu\backup.json`, one entry per power plan. The guardian never
"restores" a plan it has no backup for.

Live core data comes from the Windows performance counters (`Processor Information`:
`% Processor Utility`, `Processor Frequency`, `Parking Status`).

## Install

Download `CoreTuner_1.0.1_x64-setup.exe` from the [latest release](https://github.com/LimeNing/CoreTuner/releases/latest).
The installer is unsigned, so Windows SmartScreen may warn you the first time you run it.

### Upgrading from Coreflow v0.1.0

- Exit the old Coreflow app first (CoreTuner detects a running legacy instance and exits instead of starting a
  second guardian; it wakes the old window so you can close it).
- Run `CoreTuner_1.0.1_x64-setup.exe`. The new identifier (`com.coretuner.desktop`) means Windows treats it as a
  separate application; uninstall the old Coreflow entry when convenient.
- Settings in `%APPDATA%\unpark-cpu` (whitelists, game paths, policy, record switches) are reused. The old
  `Coreflow` autostart value is migrated to `CoreTuner` (pointing at this executable) on first launch.

### Build from source

**Requirements:** Windows 10/11 x64, [Rust](https://rustup.rs/) (stable) with the MSVC build tools, and the
WebView2 runtime (already part of Windows 11).

```bash
git clone https://github.com/LimeNing/CoreTuner
cd CoreTuner
cargo run --release
```

To build an installer (needs Node.js for the Tauri CLI):

```bash
npx @tauri-apps/cli@2 build --bundles nsis
```

## Command line

```text
coretuner --status    print the active plan and whether cores are unparked
coretuner --on        unpark all cores (the guardian keeps it that way)
coretuner --off       restore the values saved before the first change
```

## Settings

Open the gear icon in the title bar:

| Option | What it does |
|---|---|
| Guardian | Re-applies the unpark setting if it gets reverted (checked every 5 seconds) |
| Start with Windows | Launches hidden in the tray at sign-in |
| Keep running in background | On close, the app stays in the tray. If off, closing the window quits CoreTuner |
| Unpark while these processes run | Comma-separated executable names, e.g. `game.exe, render.exe` |
| Language / Theme | Auto follows your system |

Settings are stored in `%APPDATA%\unpark-cpu\config.json`.

## Limitations

- Windows only lets you choose a **percentage per core class**, not individual cores to park.
- On Windows 11 with hybrid CPUs (P/E cores) the OS scheduler has the last word. CoreTuner also writes
  `CPMINCORES1`, but this has **not been tested on a hybrid CPU**.
- Tested on Windows 11 with an AMD Ryzen 7 5700X only. Reports from other setups are welcome.
- On laptops, unparking raises power draw and temperature. Use it plugged in.
- Power plan changes, driver updates or OEM utilities can revert the setting. That is what the guardian is for.

## Translations

All strings live in [`ui/i18n.js`](ui/i18n.js). To add a language, copy one block, translate it and add it to `LANGS`.

## Project layout

```text
src/main.rs     app shell: tray, windows, commands, CLI
src/power.rs    power-plan read/write, backup and restore
src/guard.rs    config, per-process rules and the guardian loop
src/cpu.rs      live per-core data and memory trimming
ui/             HTML/CSS/JS front end (no build step)
DESIGN.md       design system: tokens, rationale, components, agent prompt templates
docs/references/  reference analyses (Apple design language that seeded the skeleton)
```

## Safety

CoreTuner only changes the two parking values above on your user's power plans, and keeps a backup next to
its settings. If anything looks off, press the switch again, run `coretuner --off`, or reset the plan with
`powercfg /restoredefaultschemes`. Use at your own risk.

## Privacy

CoreTuner has no telemetry and makes no network requests. The optional frame-rate recording (off by default)
uses DXGI desktop duplication to compare a fixed screen region for pixel changes; it only counts changed
frames and keeps about 2 minutes of numeric samples in memory — never screenshots. Settings live in
`%APPDATA%\unpark-cpu` on your machine. The local-program index reads Start Menu/Desktop shortcuts and
local executable metadata only in memory; nothing is uploaded or persisted.

## Name notice

CoreTuner is an independent project and is not affiliated with, endorsed by, or sponsored by any other
product or project using a similar name. “CoreTuner” has not been cleared as a trademark in every
jurisdiction; check name/trademark availability before commercial redistribution.

## License

[MIT](LICENSE). Third-party and upstream notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Attribution

CoreTuner is based on [VuloB1/coreflow](https://github.com/VuloB1/coreflow) by VuloB1 (upstream `main` at commit `1428cf7`), used under the MIT License.
Original copyright © 2026 VuloB1; this derivative adds topology-aware CPU Set scheduling, process whitelists,
auto-policy comparison, an Apple-style UI refresh and a single-instance lock. All original copyright and
permission notices are retained in [LICENSE](LICENSE).


Project branding was renamed from Coreflow to CoreTuner in v1.0.1; upstream attribution and the original repository URL remain unchanged.
