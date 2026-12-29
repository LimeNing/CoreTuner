# CoreTuner 1.0.1 — 用户测试通过后的 Git / Release 执行清单

> 当前状态：改动已写入工作区并完成构建、打包、实机验证，但**尚未提交 git、未推送、未打 tag、未发布 Release**（等待用户测试确认）。当前 `gh` token 失效（HTTP 401），发布前需先 `gh auth login`。远端当前为 `https://github.com/LimeNing/CoreTuner.git`，分支 `main`。

## 0. 发布前决策（阻塞项）
- [ ] 确认名称“CoreTuner”的可用性：存在同名项目/产品（GitHub `HaydenKraus/CoreTuner` 同类 Windows CPU 工具、学术 CoreTuner、App Store CoreTuner 调音器、Ashampoo Core Tuner）。评估是否坚持使用或改名；如改名，需要同步修改 Cargo/tauri/UI/README/发布包名并重新构建（详见法律复核 §14）。
- [ ] 决定是否把 GitHub 仓库从 `LimeNing/CoreTuner` 改名为 `CoreTuner`。改名后更新：
  - README 中 `git clone`、Release 链接、`cd` 目录名；
  - 本地 `git remote set-url origin https://github.com/LimeNing/CoreTuner.git`；
  - 仓库描述/About/Topics/社交预览图。
- [ ] 最终确认安装包是否需要代码签名（当前未签名，SmartScreen 会提示；签名需要证书与时间戳服务）。
- [ ] 安装包 SHA256 校验：`63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`（`CoreTuner_1.0.1_x64-setup.exe`）。若二次打包需重新计算并更新 `RELEASE_NOTES_v1.0.1.md`。

## 1. 本地最终检查（应已通过）
```powershell
cargo test
cargo clippy --release
cargo build --release
node --check ui/index.js; node --check ui/i18n.js; node --check ui/menu.js
```
- [ ] 17 tests / clippy clean / release build；`target/release/coretuner.exe`、`target/release/bundle/nsis/CoreTuner_1.0.1_x64-setup.exe` 存在。
- [ ] 旧版样式备份 `backups/2026-12-29-flat-ui/` 与旧 `C:\Users\12981\Desktop\Coreflow-preview` 保留。
- [ ] 用户实机测试通过（白名单添加/搜索、启动游戏、核心绑定 P/E、记录图表、浅/深色主题、托盘菜单绿白开关、图标）。

## 2. Git 提交与推送
```powershell
cd "C:\Users\12981\Desktop\CoreTuner code\CoreTuner"
git status --short
git diff --stat
git add -A
git commit -m "CoreTuner 1.0.1: rename, frosted glass UI, P/E scheduling, audit fixes"
git push origin main
```
- [ ] 确认 `backups/`、`docs/images/`、`RELEASE_NOTES_v1.0.1.md`、`docs/RELEASE_CHECKLIST_v1.0.1.md` 已纳入提交。
- [ ] 如仓库已改名，先 `git remote set-url origin <new-url>` 再 push。

## 3. Tag 与 GitHub Release
```powershell
git tag -a v1.0.1 -m "CoreTuner 1.0.1"
git push origin v1.0.1
gh auth login   # 当前 token 已失效（401）
gh release create v1.0.1 "target\release\bundle\nsis\CoreTuner_1.0.1_x64-setup.exe" --title "CoreTuner 1.0.1" --notes-file RELEASE_NOTES_v1.0.1.md
# 可选：gh release upload v1.0.1 "target\release\coretuner.exe" --clobber
```
- [ ] Release 资产上传成功；Release notes 使用 `RELEASE_NOTES_v1.0.1.md`。
- [ ] 在 Release 页面/README 标注 SHA256：`63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`。
- [ ] 安装包/可执行文件版本信息为 1.0.1，应用名 CoreTuner，图标为白底金色三层菱形。

## 4. GitHub 展示页同步
- [ ] 仓库 About：Description（如 “CoreTuner — CPU core parking, topology-aware CPU Set scheduling and whitelist tools for Windows”）、Topics（windows, rust, tauri, cpu-scheduling, cpu-affinity, core-parking, cpu-sets）、Homepage。
- [ ] 如改名仓库：更新 README `git clone https://github.com/LimeNing/CoreTuner`→新仓库地址、`Download ... latest release` 链接；`cd CoreTuner`→`cd CoreTuner`。
- [ ] 如不改名仓库：README 保留旧链接，并确认 README 的 "What's new in 1.0.1"、Upgrade from Coreflow、Privacy、Name notice 已显示。
- [ ] 设置仓库社交预览图（建议使用 `docs/images/hero.png`）。
- [ ] 旧版本 v0.1.0 Release 保留存档；新 Release 发布后检查 README 徽章/下载链接可用性。

## 5. 发布后验证
- [ ] 下载 Release 资产并校验 SHA256。
- [ ] 在干净/现有环境安装，确认旧 Coreflow 配置/自启迁移、安装包图标、卸载项、托盘图标。
- [ ] 更新 `docs/OPTIMIZATION_LOG.md` 发布记录（提交哈希、tag、Release URL）。
