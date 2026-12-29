# CoreTuner 1.0.1 — Git / Release 执行记录

> 状态：**已发布**（2026-12-29）。仓库 `LimeNing/CoreTuner`（由 `LimeNing/Coreflow` 改名）；提交 `095ce9e037b8969a84d7a8deee76fc716a4663fb`；tag `v1.0.1`；Release <https://github.com/LimeNing/CoreTuner/releases/tag/v1.0.1>；gh 已登录（keyring）可用。

## 0. 发布决策

- [x] 名称保留 `CoreTuner`（同名风险见 `docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md` §14；用户确认保留）。
- [x] GitHub 仓库改名 `LimeNing/Coreflow` → `LimeNing/CoreTuner`：README `git clone` / Release 链接 / `cd CoreTuner`、`git remote` 已同步；上游 `VuloB1/coreflow` 归属链接保留。
- [ ] 安装包是否代码签名：当前未签名，SmartScreen 会提示；本次发布未签名。
- [x] 安装包 SHA256：`63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`（`CoreTuner_1.0.1_x64-setup.exe`）。

## 1. 本地最终检查（已通过）

```powershell
cargo test
cargo clippy --release
cargo build --release
node --check ui/index.js; node --check ui/i18n.js; node --check ui/menu.js
```

- [x] 18 tests / clippy clean / release build；`target/release/coretuner.exe`、`target/release/bundle/nsis/CoreTuner_1.0.1_x64-setup.exe` 存在。
- [x] 旧版样式备份 `backups/2026-12-29-flat-ui/` 与旧 `C:\Users\12981\Desktop\Coreflow-preview` 保留。
- [x] 用户实机测试通过（白名单添加/搜索与置顶、本地程序模糊索引、启动游戏、核心绑定 P/E、记录图表、浅/深色主题、托盘菜单绿白开关、图标）。

## 2. Git 提交与推送（已完成）

```powershell
cd "C:\Users\12981\Desktop\CoreTuner code\CoreTuner"
git add -A
git commit -m "CoreTuner 1.0.1: rename, frosted glass UI, P/E scheduling, local app index, audit fixes"
git push origin main
```

- [x] 提交 `095ce9e037b8969a84d7a8deee76fc716a4663fb` 已推送 `origin/main`。
- [x] `backups/`、`docs/images/`、`RELEASE_NOTES_v1.0.1.md`、`docs/RELEASE_CHECKLIST_v1.0.1.md`、`DESIGN.md`、`docs/references/` 已纳入提交。
- [x] 仓库改名后 `git remote set-url origin https://github.com/LimeNing/CoreTuner.git` 并推送。

## 3. Tag 与 GitHub Release（已完成）

```powershell
git tag -a v1.0.1 -m "CoreTuner 1.0.1"
git push origin v1.0.1
gh release create v1.0.1 "target\release\bundle\nsis\CoreTuner_1.0.1_x64-setup.exe" "target\release\coretuner.exe" --title "CoreTuner 1.0.1" --notes-file RELEASE_NOTES_v1.0.1.md
```

- [x] tag `v1.0.1` 已推送；Release 已创建：<https://github.com/LimeNing/CoreTuner/releases/tag/v1.0.1>。
- [x] 附件：`CoreTuner_1.0.1_x64-setup.exe`（SHA256 `63CDA6CE…`）与 `coretuner.exe`（SHA256 `fa7ce5a4e4fa8afb60a986a58d9af59af2a34a629d9deaf23c920c3324503b29`）。
- [x] Release notes 使用 `RELEASE_NOTES_v1.0.1.md`。

## 4. GitHub 展示页同步

- [x] 仓库 About：Description `CoreTuner — CPU core parking, topology-aware P/E CPU Set scheduling and process whitelist tools for Windows`；Topics `windows, rust, tauri, cpu-scheduling, cpu-affinity, core-parking, cpu-sets`；默认分支 `main`。
- [x] README 链接、截图与 `cd CoreTuner` 已更新；远程 `docs/images/hero.png` 与本地 SHA 一致（`910cfb77…`）。
- [x] 旧版本 v0.1.0 Release 保留存档。
- [ ] 社交预览图（Social preview）：已准备 `docs/images/social-preview.png`（1280×640，由 `scripts/make_social_preview.py` 使用真实 `hero.png` 生成）。GitHub 未提供公开 REST/GraphQL API 上传该图，需在 <https://github.com/LimeNing/CoreTuner/settings> → Social preview 手动上传。

## 5. 本地目录改名

目标：`C:\Users\12981\Desktop\Coreflow code\Coreflow` → `C:\Users\12981\Desktop\CoreTuner code\CoreTuner`。

- [x] 目录 ACL 中的 `Everyone:(DENY)(DC)` 已移除（该拒绝项阻止重命名/删除子项）。
- [ ] 目录改名尚未完成：当前 DSH 会话/子进程持有工作目录句柄，需关闭当前会话后执行（见 `docs/OPTIMIZATION_LOG.md` 发布记录与回复中的一次性命令）。

## 6. 发布后验证

- [x] Release 资产 digest 与本地 SHA256 一致（安装包 `63CDA6CE…`）。
- [ ] 建议在干净/现有环境再安装一次，确认旧 Coreflow 配置/自启迁移、安装包图标、卸载项、托盘图标。
- [x] `docs/OPTIMIZATION_LOG.md` 已记录提交、tag 与 Release URL。
