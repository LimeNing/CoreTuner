# 样式与品牌回退备份

- 备份时间：2026-12-29，Coreflow v0.1.0 最终主题（改名 CoreTuner v1.0.1 之前）。
- 备份内容位于 `backups/2026-12-29-flat-ui/`：`apple.css`、`index.html`、`index.js`、`i18n.js`、`menu.html`、`menu.js`、`Cargo.toml`、`tauri.conf.json`、`README.md`。
- 回退方法：退出 CoreTuner，把 `backups/2026-12-29-flat-ui/` 下对应文件复制回项目原路径（`ui/`、根目录），然后执行 `cargo build --release` 和 `npx @tauri-apps/cli@2 build --bundles nsis` 重新构建、打包。
- 备份额外的命名历史：`coreflow` 为旧项目名；若回退，`Cargo.toml` 的 package 名仍是 `coreflow`，可执行文件为 `coreflow.exe`。
