# CoreTuner 1.0.1

**English summary** · Renamed from Coreflow to CoreTuner, v1.0.1. New hybrid scheduling (game -> P cores, background -> E/LPE cores), whitelist/launcher improvements, optional dashboard records, and a frosted-glass UI with blue pill actions. Upgrade-safe config and autostart migration.

## 中文要点

- 项目由 Coreflow 更名为 **CoreTuner**，版本 **1.0.1**（新应用标识 `com.coretuner.desktop`）。
- 混合架构（P/E/LPE）：游戏 → 性能核（P），后台白名单 → 能效核（E/LPE）；“避开最低编号物理核”支持混合与均一拓扑。
- 白名单：搜索框只筛选；手动输入与“选择 exe 文件…”为唯一添加入口；内置启动游戏并记住路径。
- 本地程序索引与模糊搜索：列出开始菜单/桌面快捷方式与本地程序（含路径），支持中文、全拼（`wan'mei`）、首字母（`wm`）与子序列匹配；勾选自动保存路径，缺少路径时启动可选择 exe 并自动加入。
- 控制台新增可选的帧率记录与 CPU 调度记录图表（仅内存、约 2 分钟；帧率为屏幕更新率，非游戏内部渲染 FPS）。
- 磨砂玻璃主题 + 蓝色胶囊按钮 + 深色磨砂顶栏，浅/深色同步适配；旧版样式备份于 `backups/2026-12-29-flat-ui/`。
- 兼容：配置目录 `%APPDATA%\unpark-cpu` 复用；旧 `Coreflow` 自启项首次启动自动迁移为 `CoreTuner`；旧版运行时新版会退出并唤起旧窗口，避免双守护同时操作。

## Upgrade / install

1. Exit the old Coreflow app (tray → 退出). CoreTuner will not run a second guardian while the legacy instance is active.
2. Run `CoreTuner_1.0.1_x64-setup.exe` (current-user install, including installer icon).
3. Uninstall the old Coreflow entry when convenient; the two use different app identifiers.
4. Whitelist, game paths, policy and record switches are preserved. Old autostart value is migrated automatically.

## Assets

- `CoreTuner_1.0.1_x64-setup.exe` — installer (unsigned; SmartScreen may warn)
- SHA256: `63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`

## Verification

- `cargo test`: 17 passed; `cargo clippy --release`: clean.
- Legacy-instance bridge test: CoreTuner exits while old Coreflow is running and wakes the old window.
- Autostart migration test: `Coreflow` Run value replaced by `CoreTuner` pointing at `coretuner.exe` (test values cleaned after verification).
- UI verified in light and dark themes (brand `CoreTuner v1.0.1`, frosted cards/title bar, blue pill actions, config preserved with 35 games).

## Known limitations

- Frame-rate recording is **screen update rate** via DXGI desktop duplication + frame-change detection (480x270 centered region); it is not in-game render FPS. Static scenes may read 0; exclusive fullscreen/protected content may show no data.
- The installer is unsigned; sign with a code-signing certificate before wider distribution.
- The GitHub repository is now `LimeNing/CoreTuner` (`https://github.com/LimeNing/CoreTuner`). Old `LimeNing/Coreflow` URLs redirect to the new name.
- See `docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md` §14: there are unrelated existing projects named “CoreTuner” (including a Rust Windows CPU tool on GitHub); confirm name/trademark availability before public/commercial release.
