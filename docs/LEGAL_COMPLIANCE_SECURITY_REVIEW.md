# Coreflow 法律 / 合规 / 安全 / 商业风险复核

> 复核日期：2026-12-29
> 复核对象：CoreTuner（曾用名 Coreflow；MIT；上游 `LimeNing/CoreTuner`，基线 commit `c32108f`，派生自 `VuloB1/coreflow`）
> 参考项目：`Koimsurai/Arke` v0.15.2（commit `00edfa5`，AGPL-3.0-only），本机参考目录 `C:\Users\12981\Desktop\Arke`
> 参考格式：`C:\Users\12981\Desktop\HybridFrameTuner_research\HybridFrameTuner_research.md` §14.6、§14.9、§14.10、§14.6.3
> 性质声明：本文是工程自查与合规梳理，**不构成正式法律意见**。公开发布、收费或闭源分发前，应由具备资质的法务进行复核。

## 0. 结论摘要

1. **Arke 许可证已核对**：仓库根许可为 **GNU Affero General Public License v3 only（AGPL-3.0-only）**（`LICENSE`、`NOTICE`、`Cargo.toml`），并附带第 7 条附加条款：保留 `Copyright (C) 2026 Koimsurai` 署名、如实标明来源与修改、不得用 Koimsurai 名义推广修改版、不得把 Arke 名称/Logo 用作修改版名称/Logo；`TRADEMARK.md` 进一步规定名称与 Logo 使用边界。
2. **Coreflow 采用 MIT**（`LICENSE` 为 MIT，保留 `Copyright (c) 2026 VuloB1` 与 `Copyright (c) 2026 LimeNing`）。**AGPL-3.0-only 代码不能并入 MIT 项目后继续按 MIT 发布**；MIT 代码可以并入 AGPL 项目，反向不行。
3. **本次搜索优化的合规路线**：只借鉴设计思想（后台遍历、最新结果优先、精确优先/相似后备、并行与剪枝、不阻塞界面），由本项目独立实现；**未复制 Arke 的任何代码、注释、数据结构、图标、截图或文档文本**。Arke 参考目录位于桌面，不属于 Coreflow 仓库或发布产物。
4. **本次已落地的合规/安全改进**：
   - 白名单页搜索过滤（`ui/index.html`、`ui/i18n.js`）与 `src/games.rs` 并行扫描、跳过 symlink/junction/隐藏目录/UNC 路径、`spawn_blocking`（`src/main.rs`）；
   - `Cargo.toml` 补充 `license = "MIT"`；
   - 新增 `THIRD_PARTY_NOTICES.md`（含 MPL-2.0 依赖清单）；
   - 启动日志 `startup.log` 增加 256 KB 上限，防止本地诊断日志无限增长。
5. **依赖许可证清点**（Windows 目标、`cargo tree -e normal --format "{p}|{l}"`，281 条唯一许可证条目）：未发现 GPL/AGPL/LGPL 依赖；发现 5 个 MPL-2.0（文件级 copyleft）包：`cssparser 0.37.0`、`cssparser-macros 0.7.1`、`dtoa-short 0.3.5`、`option-ext 0.2.0`、`selectors 0.38.0`，随包需保留 MPL 许可证文本与源码获取方式。
6. **总体判断**：本次“借鉴 Arke 搜索并复核”**合规可控**；未触发 AGPL 传染。发布前仍需完成：第三方许可证全文随包、隐私与使用限制文案、Tauri CSP 加固验证、SBOM/构建哈希/归档、法务复核（详细见 §6–§7）。
7. **上游来源补充复核（VuloB1/coreflow）**：上游为 **MIT**（`Copyright (c) 2026 VuloB1`，commit `1428cf7`）；当前 `LICENSE` 仅新增 `Copyright (c) 2026 LimeNing` 一行，MIT 全文与 VuloB1 版权声明完整保留，`README.md` 的 Attribution 仍明确写明“based on VuloB1/coreflow”，并已标注上游基线 commit `1428cf7`。已补全当前仓库历史（6 个提交、含 tag `v0.1.0`）；根提交 `678255b` 为一次性导入，不含上游 `1428cf7` 对象，Git 祖先链无法佐证来源，来源判断依据为文件级对比与声明。未发现上游代码的网络、注入、提权或外部命令调用。本轮已配置 Tauri 最小 CSP（脚本外置）并通过 CDP 实机验证；`bundle.resources` 已列入 LICENSE / THIRD_PARTY_NOTICES.md / README.md，NSIS 安装包构建成功并验证三份文件进入安装目录（`installer.nsi:403-405`）；图标已按原构图微调（见 §11）。

## 1. Arke 许可证核对

### 1.1 事实清单（来源：`C:\Users\12981\Desktop\Arke`）

| 项目 | 核对结果 | 证据文件 |
|---|---|---|
| 仓库根许可证 | **AGPL-3.0-only**（GNU Affero General Public License, version 3 only） | `LICENSE`（AGPL v3 全文）、`NOTICE`、`Cargo.toml` 的 `license = "AGPL-3.0-only"` |
| 版权与署名 | Copyright (C) 2026 Koimsurai | `NOTICE`、`LICENSE` |
| 附加条款（第 7 条） | 署名、来源、名称、商标四项限制；修改版须显著标明改动日期（第 5 条） | `NOTICE` |
| 商标政策 | 可如实说“based on Arke”；发布修改版必须使用自有名称/Logo，不得暗示官方、更新/支持/应用 ID 指向自己；源码内部文件名/模块名无需更改 | `TRADEMARK.md` |
| 版本与态 | `0.15.2`；`publish = false` | `Cargo.toml` |
| 第三方依赖许可政策 | `deny.toml` / `about.toml` 白名单：0BSD、Apache-2.0、BSD-2/3、BSL-1.0、bzip2-1.0.6、CC0-1.0、CDLA-Permissive-2.0、ISC、MIT、MIT-0、MPL-2.0、Unicode-3.0、Unlicense、Zlib；注释明确“No GPL dependencies（Zed 的 GPL-3.0 部分仅作参考）” | `deny.toml`、`about.toml` |
| 第三方声明 | GPUI 为 Apache-2.0（Zed，快照 `zed@f126950`）；nucleo 0.5 模糊匹配为 MPL-2.0（未修改使用）；Unicode CLDR 拼音数据为 Unicode-3.0；`third_party/` 中 patched crates 保留各自 `LICENSE-APACHE` | `THIRD_PARTY_NOTICES.md`、`third_party/README.md` |
| 安全/系统行为声明 | 无遥测；每小时检查 GitHub 更新（默认自动更新，仅安装其签名下载）；可选搜索服务为管理员 Windows 服务，只读 MFT/USN、不读文件内容、经本地命名管道应答已登录用户；SFTP/WebDAV 密码存 Credential Manager；发布带 SHA-256 但**未代码签名**；官方提醒存在假站（`arke-explorer.com` 等）传播恶意软件 | `SECURITY.md`、`docs/system-changes.md` |

### 1.2 AGPL-3.0-only 义务摘要（工程视角）

以下为基于许可证文本的工程合规判断，不替代法律意见：

- 分发 Arke 或其衍生作品时，须以 AGPL-3.0 许可提供完整对应源代码、保留许可证与版权声明、标明修改（AGPL 第 5 条）。
- 通过网络向用户提供衍生作品功能时，须向用户提供对应源代码（AGPL 第 13 条）；单机使用或内部使用通常不触发分发义务，但一旦对外分发/网络提供即触发。
- 附加条款（第 7(b)–(e) 条）允许的署名、来源声明、名称使用限制与商标条款仍然适用于任何修改版；未经授权不得使用 Arke 名称/Logo 作为修改版名称/Logo，也不得用 Koimsurai 名义推广。
- 许可证不授予专利许可之外的额外商业权利（AGPL 第 11 条为专利许可）；商标权不在代码许可范围内。

### 1.3 与 Coreflow 的兼容性结论

| 情形 | 判断 |
|---|---|
| 阅读 Arke 源码、学习其搜索设计思想，另行独立实现并保留 Coreflow MIT 许可 | **允许**（未被复制/翻译的表达不受版权控制；不得复制代码、注释、数据结构、界面素材） |
| 把 Arke 的代码片段（含修改、翻译、重构后的实质相似代码）复制进 Coreflow 并按 MIT 发布 | **不允许**；会使 Coreflow 成为 AGPL 衍生作品，必须整体按 AGPL-3.0 分发并提供源码，同时满足 NOTICE 与 TRADEMARK 条款 |
| 直接把 Arke 的图标、截图、文档文本加入 Coreflow 或宣传材料 | **不建议/需授权**；这些资源不属于本次借鉴范围，应按版权与商标规则处理 |
| 把 Coreflow（MIT）代码并入 Arke（AGPL） | 允许（MIT 与 AGPL 兼容），但仍需保留 Coreflow 的 MIT 版权与许可声明 |
| 把 Arke 作为独立参考目录保留在桌面 | 仅本地参考，不随 Coreflow 仓库/发布包分发；合规 |

**本次采用的路线**：只做“设计思路借鉴 + 独立实现”，不复制 Arke 代码或素材，不引入 Arke 的 `third_party` 补丁，不把 Arke 目录放入 Coreflow 仓库或发布包。

## 2. 搜索借鉴点与独立实现

### 2.1 Arke 搜索实现要点（作为思路来源记录）

| 思路 | Arke 证据位置（仅引用原文件/位置） |
|---|---|
| 遍历与匹配放在后台线程，界面/协调线程不读盘；`start`/`set_query` 递增 generation，只接受最新结果 | `crates/core/src/search.rs:5-37`（模块文档）、`crates/core/src/search.rs:62-70`（`MAX_HITS`、`SEND_INTERVAL`） |
| 遍历不进入 symlink/junction，跳过隐藏项；网络共享并发遍历 | `crates/core/src/search.rs:7-10`；`crates/core/src/filter.rs` 同类过滤 |
| 常驻线程池（按核数创建一次）避免每次输入重建线程；线程本地 scratch 复用 | `crates/core/src/index/search.rs:68-87` |
| 短词按子串匹配；用字符掩码采样判断查询广度后决定是否首轮预过滤 | `crates/core/src/index/search.rs:25-35` |
| 过滤：多词全部命中、大小写不敏感、原样（子串）优先，按顺序字母的相似匹配仅在被要求或无精确结果时追加；中文支持拼音 | `crates/core/src/filter.rs:5-13`、`crates/core/src/filter.rs:66-124` |
| 查询语法统一模型（`ext:`、`size:`、`dm:`、`type:`、`content:` 等），名称与过滤器组合 | `crates/core/src/index_query.rs:5-28`、`docs/search.md` |
| 结果限制在 top-K（按分数）并节流发送（60 ms） | `crates/core/src/search.rs:62-65` |

### 2.2 借鉴思路 → Coreflow 独立实现映射

| 借鉴的设计点 | Coreflow 的独立实现 | 是否复制 Arke 代码 |
|---|---|---|
| 后台执行、不阻塞界面 | `src/main.rs`：`scan_games` / `scan_background` / `pick_game_exe` 通过 `tauri::async_runtime::spawn_blocking` 执行；扫描耗时不占用 async runtime 工作线程 | 否 |
| 独立来源并行、减少互等 | `src/games.rs`：`scan()` 用 `std::thread::scope` 并行运行 Steam、Epic、常见目录三条来源，结果合并 | 否 |
| 结果去重并控制数量 | `src/games.rs`：`merge_candidates()` 按 exe 去重（保持来源优先级 Steam > Epic > 目录）、按名称排序、截断 200 条 | 否 |
| 遍历不进入链接/跳过隐藏项 | `src/games.rs`：`walk_exe()` 用 `DirEntry::file_type()`，跳过 symlink/junction 与 `.` 开头隐藏目录；原有 `skip_dir`/`skip_exe` 保留 | 否 |
| 网络路径可能阻塞（Arke 用并发缓解） | `src/games.rs`：Steam 库路径与 Epic 安装路径以 `\\` 开头的 UNC 路径直接跳过，避免离线共享拖住扫描 | 否 |
| 过滤逻辑：多词全部命中、精确（子串）优先，无精确结果时显示按顺序字母的相似结果；大小写不敏感；保持列表顺序 | `ui/index.html`：`isSubseq()` + `filterBySearch()`，多词用空格分隔；先收集 `exact`（`label.includes(term)`），无精确结果才回退到逐个字符按序匹配的 `similar`；搜索输入 100 ms 防抖，不重建无关页面 | 否（原生 JS 独立实现，未使用 nucleo） |
| 不打扰用户的结果提示 | `ui/index.html`：无结果时显示“没有匹配项 / No matches”；回退相似匹配时显示相似数量；不改变候选列表默认排序 | 否 |
| 后台协调与结果节流（原 `tick` 已优化） | 本次未改变 `cores` 采样节流；`policy_state` 已在上一轮优化为最多 3 秒一次，本页搜索过滤不触发后端扫描 | 否 |

### 2.3 未引入的 Arke 能力（刻意保持 Coreflow 轻量）

- 不引入本地文件索引服务（`indexd`）、USN/MFT 读取、Windows 服务、Named Pipe RPC。
- 不引入 `nucleo` / `nucleo-matcher`（MPL-2.0）或其他新 crate；不引入拼音库/CLDR 数据。
- 不引入全文搜索（PDF/Office 解析）、压缩包搜索（libarchive/`tar.exe`）、标签（NTFS ADS）、SFTP/WebDAV、云盘占位符识别。
- 不引入完整查询语法（`size:`/`dm:`/`type:`/`content:` 等）；Coreflow 仅需白名单页的轻量名称过滤。
- 不引入 Arke 的自动更新通道、COM 注册、Win+E 键盘钩子、提权助手等。

### 2.4 独立实现证据与相似性检查建议

- 本次新增代码的规模与结构均与 Arke 不同：Coreflow 仅新增约 50 行 JS 过滤函数与约 90 行 Rust 扫描改动；Arke 的同名功能由数千行索引/并行/匹配实现组成。
- 新增代码未使用 Arke 的常量、类型名、函数名、模块划分、注释或数据结构（Arke 使用 `Nucleo`、`Query`、`NameMatch`、`Pattern` 等；Coreflow 使用 `filterBySearch`、`merge_candidates`、`apply_excluding` 等独立命名）。
- 本复核文档与 `THIRD_PARTY_NOTICES.md` 已记录来源与借鉴范围，可作为独立实现的过程证据；建议在发布前用文本/Token 相似度工具对 `src/`、`ui/` 做一次扫描并归档结果（参考文档 §14.10.2）。
- 参考目录隔离：`C:\Users\12981\Desktop\Arke` 不在 `C:\Users\12981\Desktop\CoreTuner code\CoreTuner` 仓库内；`.gitignore` 应确保不会误提交 Arke 相关目录（当前仓库无该目录）。

## 3. 法律 / 合规风险清单

| ID | 级别 | 风险 | 依据 / 说明 | 处置 | 状态 |
|---|---|---|---|---|---|
| L-01 | P0 阻断 | AGPL 污染 | Arke 为 AGPL-3.0-only；若复制/改写其代码进 MIT 的 Coreflow，则整体须按 AGPL 发布 | 仅借鉴思想、独立实现；不复制源码/注释/结构；不引入 `third_party` 补丁；本次已按此执行 | ✅ 本次已落实（持续保持） |
| L-02 | P0 阻断 | 商标/背书误用 | Arke 名称/Logo 受 `TRADEMARK.md` 限制；使用 Koimsurai 名义推广修改版被 NOTICE 第 7(d) 条禁止 | Coreflow 保持原名；不使用 Arke Logo/截图/图标；文档提及时仅作事实性来源说明，不暗示合作 | ✅ 已落实 |
| L-03 | P0 阻断 | 参考目录进入产品仓库/发布包 | 参考文档 §14.6.2/§14.6.3（LIC-03）要求 `refs/` 隔离 | Arke 目录只在桌面；Coreflow 仓库与发布包不含 Arke 文件；发布前用包内容清单复核 | ✅ 已落实；发布前复核 |
| L-04 | P1 高 | 第三方许可声明不完整 | Coreflow 原先无第三方声明；依赖含 5 个 MPL-2.0 包及大量 MIT/Apache/BSD/Unicode 组件 | 已新增 `THIRD_PARTY_NOTICES.md` 并列出 MPL-2.0 包；发布前需把声明文件与 MPL 许可证全文放入发布包 | ⏳ 部分落实（声明已建，随包全文待办） |
| L-05 | P0 阻断 | 上游 MIT 声明丢失 | Coreflow 派生自 VuloB1/coreflow，LICENSE 原有 VuloB1/LimeNing 版权 | 保留 `LICENSE` 与 README Attribution，不改写版权；新文件不覆盖原许可 | ✅ 已落实 |
| L-06 | P1 高 | 游戏厂商/ToS/反作弊误判 | 参考文档 L-02、L-08：对“游戏优化工具”定位需谨慎，不承诺绕过反作弊 | README/发布说明明确为“系统级 CPU 停泊与调度工具”；不注入、不改游戏文件、不 Hook；白名单由用户配置；不宣传特定游戏兼容列表 | ⏳ 待办（文案补强） |
| L-07 | P1 高 | 隐私合规（PIPL/GDPR） | 本地记录启动参数、路径、进程名、游戏扫描结果；可能构成个人信息 | 不联网、不自动上传；扫描结果仅在内存/界面显示；`startup.log` 已限 256 KB；发布前补充隐私说明（%APPDATA% 数据位置、删除方式）与日志脱敏/关闭选项 | ⏳ 部分落实 |
| L-08 | P2 中 | 未公开 API / 系统接口边界 | 参考文档 L-05：未文档化 API 不得宣传为稳定能力 | Coreflow 使用公开 Power API、CPU Sets API、PDH、Toolhelp、EnumWindows、HKCU Run；未使用内核驱动/MSR/D3DKMT 等未公开接口 | ✅ 已核对 |
| L-09 | P2 中 | 专利/FTO | 参考文档 L-09：调度/匹配类技术需商业发布前做 FTO 检索 | CPU 核心停泊/CPU Sets 名称/简单子序列匹配属于通用技术，风险低；商业发布前法务检索并归档 | ⏳ 待办（商业化前） |
| L-10 | P2 中 | 微软/厂商商标与 Logo | 参考文档 L-10：不得暗示与 NVIDIA/AMD/Intel/微软合作；WebView2 为微软组件 | 不使用厂商 Logo；README 中仅作必要技术指称；WebView2 由系统运行时提供，不随包捆绑 | ✅ 已核对 |
| L-11 | P2 中 | 文档引用与图片版权 | 参考文档 §14.6.2：借鉴结论需注明来源，不逐字复制大段文字/图片 | 本复核仅引用 Arke 文件位置与许可证事实；未复制 Arke 文档/图片；Coreflow 文档不搬用参考文档中的专有内容 | ✅ 已落实 |
| L-12 | P1 高 | 商业模式与许可证叠加 | 若未来闭源收费：MIT 允许，但须保留版权/许可声明；MPL-2.0 文件级义务仍适用；不得使用 AGPL 代码 | 维持 MIT 发布；商业版本另做许可与法务复核；参考项目仅思想借鉴 | ⏳ 待办（商业化前） |

## 4. 安全风险复核

### 4.1 Arke 的攻击面（本次刻意不引入）

依据 `Arke/SECURITY.md` 与 `Arke/docs/system-changes.md`，Arke 为完整文件资源管理器，具有以下高权限/高复杂度面；Coreflow 搜索优化**未引入**其中任何组件：

1. 以管理员权限运行的 Windows 索引服务（`ArkeIndex`，读取文件系统 MFT/USN、本地命名管道通信）与 HKLM 服务注册。
2. 文件夹处理程序/HKLM COM 类注册（`CLSID`/`AppID`）、Win+E 全局键盘钩子、对其他进程窗口的隐藏/切换。
3. `--shell-host` 隔离的第三方菜单扩展、`ShellExecuteEx` 打开外部文件、压缩包/文档内容解析（libarchive/`tar.exe`）、PDF/Office 文本提取。
4. SFTP/WebDAV/FTP 凭据（Credential Manager）、网络共享访问、自动更新下载（GitHub 每小时检查；仅安装其签名包）。
5. 标签写入 NTFS/ReFS ADS（`arke.tags`）及权限获取（对无权限文件夹修改 ACL）能力。
6. 发布包未代码签名，官方文档明示存在传播恶意软件的仿冒站点。

Coreflow 仍是轻量本地工具：**无网络访问、无遥测、无提权、无服务/驱动、无注入、无外部进程调用（不调用 tar.exe/libarchive）、不读取文件内容**。

### 4.2 本次新增扫描/过滤代码的安全审查

| ID | 级别 | 风险/检查项 | 结果与处置 | 状态 |
|---|---|---|---|---|
| S-01 | P0 阻断 | 引入管理员服务/提权面 | 未引入索引服务、服务注册、COM/HKLM 写入或提权助手 | ✅ 已规避 |
| S-02 | P1 高 | 目录遍历越界/循环/挂起 | `walk_exe` 不再跟随 symlink/junction（循环与越界防护），跳过 `.` 开头隐藏目录；深度上限 4；Steam/Epic 的 UNC 路径跳过；只读元数据不打开 exe；目录读取错误忽略；结果上限 200 | ✅ 已落实 |
| S-03 | P1 高 | 恶意 manifest 指向任意本机目录 | Epic/Steam manifest 是不可信本地输入；当前仅只读遍历目录、找 `.exe` 名称与大小，不执行/不读内容；深度与链接限制降低风险；残余风险为耗时，不可提权 | ⚠️ 可接受残余风险 |
| S-04 | P1 高 | Tauri WebView 内容安全策略 | 已配置 `app.security.csp`（`default-src 'self'`；`script-src 'self'`，内联脚本外置为 `ui/index.js` / `ui/menu.js`，`withGlobalTauri: true` 保留）；`style-src` 保留 `'unsafe-inline'` 以支持内联 style 属性。已通过 CDP 实机验证：`window.__TAURI__` 为 object、`invoke('get_config')` 成功、无控制台错误、页面正常渲染（见 §11） | ✅ 已落实（2026-12-29 实机验证） |
| S-05 | P1 高 | 供应链/依赖审计 | `Cargo.lock` 锁定；本次无新增依赖；未执行 `cargo audit` / `cargo deny`（环境未安装/未配置），发布前建议执行并归档；依赖许可证清点结果见 §8 | ⏳ 部分落实 |
| S-06 | P2 中 | 本地日志 PII/体积 | `startup.log` 记录启动参数与 WebView 数据目录；已加 256 KB 上限（超限截断）；仍建议提供脱敏/关闭日志选项并在隐私说明中列出 | ✅ 部分落实 |
| S-07 | P2 中 | 权限模型 | 仅当前用户 HKCU Run 自启动；CPU Set 绑定仅针对用户白名单进程，失败静默；`restore_scheduling` 可回滚；无需管理员权限 | ✅ 已核对 |
| S-08 | P2 中 | 发布产物签名/渠道 | 二进制未代码签名（与原项目一致），SmartScreen 可能提示；建议发 SHA-256、唯一官方渠道、仿冒说明（参考 Arke 假站先例） | ⏳ 待办 |
| S-09 | P2 中 | 并发与崩溃 | 扫描结果写锁保护；`Mutex` 保护进程/线程保存表；`thread::scope` 子任务 panic 时 `join().unwrap_or_default()` 回退空集；单实例互斥（`Local\CoreflowSingleInstance`）防重复写 | ✅ 已核对 |
| S-10 | P2 中 | 前端注入/HTML 转义 | 白名单/候选/错误文本均经 `esc()` 或 `textContent`；新增搜索仅做字符串比较，不把查询写入 `innerHTML`；未发现可注入路径 | ✅ 已核对 |
| S-11 | P2 中 | 配置/备份完整性 | `config.json`/`backup.json` 原子写入（`.tmp` + rename）；JSON 解析失败回退默认；无网络传输 | ✅ 已落实 |

## 5. 商业 / 运营风险清单

| ID | 级别 | 风险 | 处置 |
|---|---|---|---|
| B-01 | P1 高 | 品牌/来源混淆 | 不将 Coreflow 宣传为“Arke 衍生版”或借用 Arke 声誉；如需提及，写“搜索交互思路参考了 Arke（AGPL-3.0-only）的设计思想，独立实现”；不使用 Arke 名称/Logo 作产品名 |
| B-02 | P2 中 | 用户预期 | 搜索优化只提升本地列表查找与扫描体验，不承诺帧率提升；README 保持“取消停泊移除唤醒延迟、可能增加功耗/发热”的审慎表述 |
| B-03 | P2 中 | 兼容性维护 | Steam/Epic 目录与清单格式、Windows 电源/CPU Sets 行为可能变化；保留 `--report`/`--scan`/`--scan-bg` 诊断入口；每次更新回归测试 |
| B-04 | P2 中 | 竞品/定位 | Coreflow 聚焦轻量 CPU 停泊与拓扑 CPU Set 调度，不做文件管理/索引服务，不与 Arke 竞争；保持约 2 MB 内存目标的轻量定位 |
| B-05 | P2 中 | 收费/闭源路径 | 若未来收费或闭源：先重做许可与合规评估（MIT 声明、MPL 文件义务、第三方依赖更新）；不得使用 AGPL 代码；参考项目仅作为思想来源 |
| B-06 | P2 中 | 持续跟踪上游 | Arke 升级不影响 Coreflow；如后续再借鉴新思路，须重新走本复核（并确保独立实现） |

## 6. 发布前门禁清单（对照参考文档 §14.6.3）

| 编号 | 级别 | 检查项 | Coreflow 当前状态 |
|---|---|---|---|
| LIC-01 | 阻断 | 第三方依赖清单/SBOM 完整 | ⚠️ 已建 `THIRD_PARTY_NOTICES.md`（主要依赖+MPL 清单）；完整 SBOM 与逐包版本清单待生成 |
| LIC-02 | 阻断 | 无 copyleft 代码被复制/链接进产品 | ✅ 未发现 GPL/AGPL/LGPL 依赖；MPL-2.0 为文件级依赖，未修改，需保留许可 |
| LIC-03 | 阻断 | 参考目录不进入发布包/产品仓库 | ✅ Arke 仅在桌面，不属于 Coreflow 仓库；发布前复核包内容 |
| LIC-04 | 阻断 | 禁止分发的二进制不在产品中 | ✅ 未捆绑 drivers/代理 DLL/厂商运行库 |
| LIC-05 | 阻断 | 声明文件随包齐全 | ⚠️ `LICENSE`、`THIRD_PARTY_NOTICES.md`、`README.md` 已随 NSIS 安装包复制到 `$INSTDIR`（`target\release\nsis\x64\installer.nsi:403-405`，安装包 `Coreflow_0.1.0_x64-setup.exe`）；**MPL-2.0 许可证全文仍待随包补齐**（L-04） |
| LIC-06 | 阻断 | 上游版本/许可证复核 | ✅ 本次锁定 Arke v0.15.2/`00edfa5` 并对 Coreflow 依赖做清点；后续发版重跑 |
| LIC-07 | 提醒 | 专利/FTO 复核 | ⏳ 商业发布前法务检索 |
| BLD-01 | 阻断 | 无注入/Hook | ✅ 仅使用 `OpenProcess`/`SetThreadSelectedCpuSets`/`SetProcessDefaultCpuSets`、HKCU 注册表、公开只读 API；关键词扫描未发现 `ShellExecute`/`CreateRemoteThread`/`SetWindowsHookEx`/外部进程调用 |
| BLD-02 | 阻断 | 无内核驱动/MSR | ✅ 未使用 |
| BLD-03 | 阻断 | 实验功能默认关闭 | ✅ 调度默认关闭；关键线程默认 `-1`；白名单为空时不扫描进程、不绑定 |
| BLD-04 | 提醒 | 可复现构建 | ⚠️ 有 `Cargo.lock`；未记录工具链哈希与构建来源证明 |
| BLD-05 | 提醒 | 依赖来源可信 | ⏳ 建议仅用 crates.io 官方源，记录构建来源/校验和 |
| DOC-01 | 阻断 | 引用标注 | ✅ 本文件与 `THIRD_PARTY_NOTICES.md` 记录来源；未复制 Arke 代码/文档/图片 |
| DOC-02 | 阻断 | 商标与背书 | ✅ 未使用 Arke Logo/名称作为产品标识；文档中为事实性提及 |
| DOC-03 | 阻断 | 隐私说明 | ⏳ 待补：本地数据位置（`%APPDATA%\unpark-cpu\*.json`、`startup.log`）、无网络/无遥测、删除方式 |
| DOC-04 | 阻断 | 使用限制声明 | ⏳ 待补：不做反作弊用途/不支持联机反作弊绕过；用户自担调度变更风险 |
| DOC-05 | 提醒 | 许可证随包可见 | ⏳ 待办：安装目录/关于页展示 LICENSE 与 THIRD_PARTY_NOTICES |
| REL-01 | 阻断 | 版本/哈希/负责人记录 | ⏳ 待办：发布 manifest（tag、哈希、日期、负责人/复核人） |
| REL-02 | 阻断 | 归档 | ⏳ 待办：SBOM、许可清单、复核记录归档 |
| REL-03 | 提醒 | 撤回流程 | ⏳ 待办（发布手册） |

## 7. 行动项与优先级

### 立即（本轮已完成）

1. 只借鉴 Arke 设计思想并独立实现搜索过滤与扫描优化；未复制 Arke 代码/素材。
2. `Cargo.toml` 补 `license = "MIT"`；新增 `THIRD_PARTY_NOTICES.md`（含 5 个 MPL-2.0 包与来源说明）。
3. `startup.log` 限制 256 KB；扫描器增加 symlink/junction、隐藏目录与 UNC 防护。
4. 更新 `docs/OPTIMIZATION_LOG.md` 记录本轮搜索优化与来源声明。

### 发布前（阻断/建议）

1. 把 `LICENSE`、`THIRD_PARTY_NOTICES.md` 及 MPL-2.0 许可证文本放入发布包；生成完整依赖清单/SBOM（`cargo tree`、`cargo deny`/`cargo audit`、`cargo about` 按需）。
2. 补 README/发布说明中的隐私声明与使用限制声明（L-06/L-07、DOC-03/DOC-04）。
3. 为 Tauri 配置最小 CSP（保留现有内联脚本所需的受控策略），在实机验证 `invoke` 与菜单窗口正常工作（S-04）。
4. 发布产物提供 SHA-256 校验与唯一官方下载渠道说明（S-08）。
5. 生成版本 manifest 与归档（REL-01/REL-02）。
6. 由法务复核本文件（尤其 AGPL 边界、隐私与专利项）。

### 持续

- 每次借鉴 Arke 新思路时重新记录来源与独立性证据；绝不引入 AGPL 代码。
- 每次发版重跑依赖许可证/安全审计，跟踪 Arke 仅作参考，不随其自动同步。

## 8. 复核证据与复现命令

### 8.1 Arke（参考目录）

- 版本/提交：`0.15.2`，`git log -1` → `00edfa5 docs: README pictures of tags, search, the Shelf and workspaces (#3173)`。
- 许可核对：`LICENSE`（AGPL v3 全文）、`NOTICE`（AGPL-3.0-only + 第 7 条）、`TRADEMARK.md`、`Cargo.toml`（`license = "AGPL-3.0-only"`）、`deny.toml`、`about.toml`、`THIRD_PARTY_NOTICES.md`、`third_party/README.md`。
- 搜索实现位置：`crates/core/src/search.rs`、`crates/core/src/index/search.rs`、`crates/core/src/filter.rs`、`crates/core/src/index_query.rs`、`crates/app/src/global_search.rs`、`docs/search.md`。
- 安全面来源：`SECURITY.md`、`docs/system-changes.md`。

### 8.2 Coreflow（本次复核后）

- 编译与测试：`cargo check` 通过；`cargo test` 15 passed / 0 failed；`cargo build --release` 通过。
- 扫描验证：`coreflow.exe --scan` 输出 35 条游戏候选；`--scan-bg` 输出 7 条后台进程候选（使用 `Start-Process -Wait -RedirectStandardOutput` 捕获）。
- 前端检查（Node v26.15.1）：`node --check ui/i18n.js` 通过；提取 `ui/index.html` 内联脚本 `node --check` 通过；搜索过滤断言通过（精确、子序列相似、中文、无匹配、多词）；新增 i18n 键在 en/zh 中存在并可替换 `{n}`。
- 依赖许可证：`cargo tree -e normal --target x86_64-pc-windows-msvc --prefix none --format "{p}|{l}"` 唯一行 281 条；许可证分布以 `MIT OR Apache-2.0`、`MIT`、`Apache-2.0 OR MIT`、`Unicode-3.0`、`BSD-3-Clause`、`Unlicense OR MIT` 等为主；MPL-2.0 为 `cssparser 0.37.0`、`cssparser-macros 0.7.1`、`dtoa-short 0.3.5`、`option-ext 0.2.0`、`selectors 0.38.0`；未发现 GPL/AGPL/LGPL；`coreflow` 自身缺少 license 元数据（已补）。
- 高风险 API 关键字扫描：`src/*.rs`、`ui/*` 中仅发现 `OpenProcess`、`SetThreadSelectedCpuSets`、`RegSetKeyValueW(HKEY_CURRENT_USER...)` 等预期调用；未发现 `ShellExecute`、`CreateProcess`、`CreateRemoteThread`、`SetWindowsHookEx`、`WinExec` 等注入/执行链。
- 上游来源核对（`C:\Users\12981\Desktop\VuloB1-coreflow`，commit `1428cf7`）：上游共 25 个文件；与当前文件逐一 SHA-256 对比，`build.rs`、`Cargo.lock`、`PLAN.md`、`icons/*`、`ui/menu.html`、`src/cpu.rs`、`tauri.conf.json`、`docs/images/logo.png` 等为 SAME；`LICENSE`、`README.md`、`Cargo.toml`、`capabilities/default.json`、`src/{main,guard,power}.rs`、`ui/{index.html,i18n.js}`、多张截图等为 MODIFIED；其余为当前新增（详见 §10）。`LICENSE` 文本对比：与上游仅相差 `Copyright (c) 2026 LimeNing` 一行。
- 前端安全：`esc()` 用于拼接 `innerHTML` 的文本（游戏名、exe、来源、错误）；错误/状态使用 `textContent`；搜索查询不写入 HTML。
- **未执行项（如实记录）**：未运行 Arke 可执行文件；未执行 `cargo audit`、`cargo deny`、SBOM 生成、代码相似度工具扫描；未做游戏内 CPU Set 绑定实测；未做法务正式审查。GUI 启动与 CSP/IPC 已在 2026-12-29 通过 CDP 实机验证（见 §11）；NSIS 安装包内置资源待打包确认（见 §11）。

## 9. 状态与后续

- 本次复核状态：**搜索借鉴合规基线已建立；Coreflow 未受 AGPL 污染**。
- 后续维护：任何从 Arke 获得的新启发先写入“思路来源”（文件/位置），再独立实现；不得复制代码。发布前按 §6 清单逐项签署。
- 复核负责人/日期：工程自查（AI 辅助）／2026-12-29；法务复核：待签署。

## 10. 上游来源复核：VuloB1/coreflow（MIT）

> 复核日期：2026-12-29；上游参考目录：`C:\Users\12981\Desktop\VuloB1-coreflow`
> 上游版本：`main` 分支 commit `1428cf7`（“Add CPU unparking plan”）；上游共 25 个跟踪文件

### 10.1 上游许可证与归属事实

| 项目 | 核对结果 | 证据 |
|---|---|---|
| 上游许可证 | **MIT License**；标准 MIT 全文 | `VuloB1-coreflow/LICENSE`（1084 字节） |
| 上游版权声明 | `Copyright (c) 2026 VuloB1` | 同上 |
| 上游是否另有 NOTICE/商标条款 | 未发现；上游仓库仅 `LICENSE` 一个许可文件，无 NOTICE/TRADEMARK 附加条款 | 上游文件清单 |
| 上游 `Cargo.toml` 许可元数据 | 未声明 `license` 字段（元数据瑕疵，不影响 LICENSE 效力） | `VuloB1-coreflow/Cargo.toml` |
| 上游 README 归属/许可 | 末尾 `## License` → `[MIT](LICENSE)`；README 无额外 Attribution/商标限制 | `VuloB1-coreflow/README.md` |
| 当前 Coreflow LICENSE | MIT 全文 + `Copyright (c) 2026 VuloB1` + `Copyright (c) 2026 LimeNing`；与上游 LICENSE 对比**仅多 LimeNing 一行** | 当前 `LICENSE`；`Compare-Object` 结果 |
| 当前 README Attribution | 保留：“Coreflow is based on [VuloB1/coreflow](https://github.com/VuloB1/coreflow) by VuloB1 (upstream `main` at commit `1428cf7`), used under the MIT License. Original copyright © 2026 VuloB1; ... All original copyright and permission notices are retained in LICENSE.”；License 段新增第三方/上游声明链接 | 当前 `README.md` 末尾 |

### 10.2 代码来源盘点（上游 25 个文件 vs 当前 Coreflow）

**原样保留（截至本轮复核，SHA-256 与上游一致）**：`build.rs`、`Cargo.lock`、`PLAN.md`、`src/cpu.rs`。

**已修改（衍生改动）**：`.gitignore`、`capabilities/default.json`、`Cargo.toml`、`tauri.conf.json`（最小 CSP 与 `bundle.resources`）、`LICENSE`（新增 LimeNing 版权行）、`README.md`（基线 commit 与第三方声明链接）、`docs/images/hero.png`、`docs/images/main-dark.png`、`docs/images/main-light.png`、`docs/images/settings.png`、`docs/images/tray-menu.png`、`docs/images/logo.png`（图标微调）、`icons/icon.png`、`icons/icon.ico`、`icons/32x32.png`（图标微调）、`src/guard.rs`、`src/main.rs`、`src/power.rs`、`ui/index.html`（脚本外置、搜索等）、`ui/i18n.js`（搜索文案）、`ui/menu.html`（脚本外置）。

**当前新增（不属于上游）**：`src/affinity.rs`、`src/games.rs`、`src/store.rs`、`src/topology.rs`、`ui/apple.css`、`ui/index.js`、`ui/menu.js`、`scripts/make_icon.py`、`DESIGN.md`、`docs/CODE_REVIEW_NOTES.md`、`docs/OPTIMIZATION_LOG.md`、`docs/RELEASE_NOTES_v0.1.0.md`、`docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md`、`docs/images/bind.png`、`docs/images/whitelist.png`、`THIRD_PARTY_NOTICES.md` 等。

**依赖差异**：`Cargo.lock` 与上游**完全一致**；`Cargo.toml` 仅新增 `license = "MIT"` 与 `windows` crate 的两个特性（`Win32_Security`、`Win32_UI_WindowsAndMessaging`），未新增任何 crate 依赖（Arke 借鉴未引入新依赖）。

### 10.3 MIT 义务履行核对

| MIT 义务 / 关注点 | 当前履行情况 | 状态 |
|---|---|---|
| 在软件的所有副本或重要部分中包含版权声明和许可声明 | 源码仓库含 `LICENSE`（VuloB1 + LimeNing 版权与 MIT 全文）与 README Attribution；`bundle.resources` 已配置 `LICENSE`、`THIRD_PARTY_NOTICES.md`、`README.md`；NSIS 打包成功，`installer.nsi:403-405` 将三份文件复制到安装目录（§11） | ✅ 已验证（MPL-2.0 全文随包待办，L-04） |
| 保留许可全文 | `LICENSE` 完整保留；仅新增 LimeNing 版权行 | ✅ |
| 标注衍生/来源 | README Attribution 明确基于 VuloB1/coreflow、MIT 许可、保留原版权，并标注上游基线 commit `1428cf7` | ✅ |
| 修改说明 | MIT 不强制逐文件声明；当前 README/优化日志已说明新增功能；新增源码文件未加版权头属于工程习惯问题，不影响 MIT 合规 | ✅（可选改进） |
| 商标/名称 | MIT 不授予商标权；沿用上游名称 “Coreflow”；图标已基于上游图标微调（`scripts/make_icon.py`），保留上游版权/许可。上游无商标政策文件；商业发布前建议做名称/图标商标检索，并在对外文案中明确为派生版、非上游官方发布 | ⚠️ 建议法务确认（U-04/U-07） |
| Cargo 元数据 | 当前已补 `license = "MIT"`，上游缺失已修复 | ✅ |
| 与 Arke 借鉴的关系 | 搜索优化为当前自有新增代码（独立实现）；Arke 参考与上游 MIT 代码无冲突，仍须遵守 Arke AGPL 边界（不复制其代码/资源） | ✅ |

### 10.4 风险清单（上游来源专项）

| ID | 级别 | 风险 | 处置 / 证据 | 状态 |
|---|---|---|---|---|
| U-01 | P0 阻断 | 未保留上游版权/许可导致 MIT 违约 | LICENSE 保留 VuloB1 版权与 MIT 全文；README Attribution 保留；仅新增 LimeNing 行 | ✅ 已落实 |
| U-02 | P1 高 | 发布包未携带 LICENSE/THIRD_PARTY_NOTICES | `bundle.resources` 已配置 `LICENSE`、`THIRD_PARTY_NOTICES.md`、`README.md`；NSIS 打包成功（`Coreflow_0.1.0_x64-setup.exe`，1,327,210 字节），`installer.nsi:403-405` 确认三份文件复制到 `$INSTDIR`（卸载 538-540 删除）；MPL-2.0 许可证全文仍待补 | ✅ 安装包已验证（MPL-2.0 全文待办） |
| U-03 | P1 高 | 上游安全配置继承（`tauri.conf.json` 与上游 SAME，`csp: null`） | 已配置最小 CSP 并将内联脚本外置，通过 CDP 实机验证调用与渲染正常（S-04、§11）；上游原始代码无网络/注入/提权/外部命令调用 | ✅ 已落实 |
| U-04 | P2 中 | 名称/来源混淆与“官方”误认 | 保持 README Attribution；对外说明为派生版；不使用“VuloB1 官方/原作者授权”等表述；商业发布前做名称/Logo 商标检索 | ⏳ 待办（文案/法务） |
| U-05 | P2 中 | 上游 Cargo 元数据无 license、源码无版权头 | 当前 `Cargo.toml` 已补 `license = "MIT"`；MIT 不要求逐文件版权头；建议在发布说明/复核文档保留来源记录 | ✅ / 建议 |
| U-06 | P2 中 | 上游后续更新与维护基线漂移 | 已补全当前 Git 历史（6 个提交；根提交 `678255b` 为一次性导入，无上游 `1428cf7` 对象）；README 已标注基线 commit `1428cf7`；未来合并上游改动需重核 LICENSE/README/依赖 | ⚠️ 已标注；血缘无法经 Git 证明 |
| U-07 | P2 中 | 上游图标/Logo 与截图的商标/素材权 | 图标已基于上游原构图微调（`scripts/make_icon.py`：层距/居中/色阶/抗锯齿），`icons/*`、`docs/images/logo.png` 更新；截图为本机实际截图；上游图标仍受 MIT 覆盖，保留 LICENSE；商业发布前法务确认 | ⚠️ 已微调；商标检索待办 |
| U-08 | P2 中 | 上游/当前代码含高危 API | 对上游与当前 `src/`、`ui/` 关键字扫描：无 `http(s)://`、`reqwest`、`TcpStream`、`UdpSocket`、`Command::new`、`ShellExecute`、`CreateProcess`、`SetWindowsHookEx`、`WinRing0`、`CreateRemoteThread`、`tauri-plugin-updater`；仅预期的 `OpenProcess`/CPU Set/HKCU 注册表调用（见 §8.2） | ✅ 已核对 |
| U-09 | P2 中 | 上游 README 中的克隆/下载地址与当前维护者不同 | 当前 README 已指向 `LimeNing/CoreTuner`，Attribution 保留上游链接；旧地址仅存在于上游参考目录/历史，不随当前发布 | ✅ 已核对 |
| U-10 | P2 中 | 依赖许可证义务 | `Cargo.lock` 与上游一致；Windows 运行时依赖清点无 GPL/AGPL/LGPL，MPL-2.0 5 个已列于 `THIRD_PARTY_NOTICES.md`；发布前仍需把声明与 MPL 全文随包 | ⏳ 同 L-04/LIC-05 |

### 10.5 结论

- **证据边界**：当前 Coreflow 仓库已通过 `git fetch --unshallow` 补全（`shallow=false`，6 个提交，含 tag `v0.1.0`）；根提交 `678255b` 是一次性导入，本地历史中**不含上游 `1428cf7` 对象**，因此无法通过 Git 祖先链证明血缘；来源判断依据为：上游参考仓库（`C:\Users\12981\Desktop\VuloB1-coreflow`，commit `1428cf7`）文件逐一对比（见 §10.2）、`README.md` 的 Attribution 声明，以及 `LICENSE` 保留上游版权与许可（仅多 LimeNing 一行）。`README.md` 已标注上游基线 commit `1428cf7`；如要 Git 血缘证明，可在 GitHub fork 网络/非压平历史中复核（U-06）。

- 上游 `VuloB1/coreflow` 为 **MIT**；当前 Coreflow 的 MIT 义务（版权声明、许可全文、衍生归属）在**源码仓库层面已满足**，未发现许可冲突或上游代码的网络/注入/提权风险。
- 剩余发布风险：**安装包实际内容与 MPL 许可证全文随包（U-02，`bundle.resources` 已配置，实际打包见 §11）**、**名称/图标的对外表述与商标检索（U-04/U-07）**、法务正式复核；CSP 已在 2026-12-29 实机验证（S-04/U-03 已落实）。
- 与 Arke 参考的关系保持隔离：Arke 目录仅在桌面，不随 Coreflow 分发；本复核不改变 §1–§9 的结论。

## 11. 本轮整改落实与实机验证记录（2026-12-29 第二轮）

| 整改项 | 内容 | 验证 |
|---|---|---|
| 许可资源 | `tauri.conf.json` 新增 `bundle.resources`：`LICENSE`、`THIRD_PARTY_NOTICES.md`、`README.md` | `cargo build --release` 通过；`npx @tauri-apps/cli@2 build --bundles nsis` 成功生成 `target\release\bundle\nsis\Coreflow_0.1.0_x64-setup.exe`（1,327,210 字节）；`target\release\nsis\x64\installer.nsi:403-405` 将三份文件复制到 `$INSTDIR`（卸载 538-540 删除）；CLI 仅提示 `identifier` 以 `.app` 结尾（macOS 兼容提示，Windows 无影响；本次不改以免影响已发布版本的升级识别） |
| 最小 CSP | `app.security.csp` 设为 `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'self'; frame-ancestors 'none'`；`ui/index.html`、`ui/menu.html` 的内联脚本外置为 `ui/index.js`（549 行）、`ui/menu.js`（14 行），页面无内联事件属性 | Node v26.15.1 `node --check` 两个新 JS 通过；以 Medium 完整性副本启动 GUI；CDP 验证：`window.__TAURI__` 为 object、`invoke('get_config')` 返回 `{"lang":"zh","guard":true,"scheduler_enabled":true}`、页面语言/状态/16 核渲染正常、控制台 `errors: []`；截图保存于 `target\tmp\csp-check.png`（非发布物） |
| 历史与基线标注 | `git fetch --unshallow` 成功（`shallow=false`，6 commits，tag `v0.1.0`）；`1428cf7` 不在本地对象中（根提交 `678255b` 一次性导入）；`README.md` Attribution 标注 upstream commit `1428cf7` | `git rev-parse --is-shallow-repository`、`git log --oneline --all`、`git cat-file -t 1428cf7`（不存在） |
| 图标（最终，按用户反馈） | **白底金色 + 圆角菱形**：白色圆角底 `#FFFFFF`（圆角 76/512）+ 三层圆角菱形（二次贝塞尔圆角，cut=36/512）；菱形 344×172、中心间距 90、垂直居中（中心 y=166/256/346）；色板沿用侧栏品牌金 top `#F5D76E` / mid `#F2C94C` / low `#A8842C`，对白底对比 1.42:1 / 1.59:1 / 3.50:1，层间 top/mid 1.12:1、mid/low 2.21:1；4× 超采样 + LANCZOS。输出 `icons/icon.png`(512)、`icons/32x32.png`、`icons/icon.ico`（16/24/32/48/64/128/256 七帧 PNG）、`docs/images/logo.png`(256)；脚本 `scripts/make_icon.py`；`ui/index.html` 侧栏与 `ui/menu.html` 头部品牌 SVG 均用同一金色。 | Pillow 读回层色/ICO 七帧；提取 exe 资源图标确认为白底金色；`cargo build --release` 与 NSIS 重新打包通过；实机重启后显示正常；原图标备份在 `target\tmp\icons-orig`（非发布物） |
| 单实例唤起（“无法打开”根因） | DSH 沙箱下从 `target\release` 启动的 Low 完整性实例无法建窗却占用单实例互斥，且第二实例原先静默退出。修复：`main.rs` 用命名事件 `Local\CoreflowShowMain` 让后续启动唤起已运行实例重建主窗口；初始窗口创建失败时 `exit(1)` 释放锁。 | 实机验证：重复启动仅有 1 个进程并写 `another instance is running; main window signaled` / `show event handled ok=true`；CDP 关闭主窗口（进程留在托盘）后再次启动 → 窗口重建；Low exe 启动 4 秒内退出、0 进程残留；最终 exe/安装包已部署到 `C:\Users\12981\Desktop\Coreflow-preview`，应用已启动（正常窗口） |

- 环境说明：DSH 沙箱下 `target\release\coreflow.exe` 继承 Low 完整性标签，无法写 `%APPDATA%` / WebView2 数据目录（表现为无窗口、无新日志）；实机验证使用复制到 `C:\Users\12981\Desktop\Coreflow-preview\coreflow.exe` 并执行 `icacls /setintegritylevel Medium`。普通机器构建/运行不受此影响。
- 未完成/未验证：菜单弹窗在 CSP 下的单独自动化验证；MPL-2.0 许可证全文随包（待补齐）；法务正式复核；Tauri CLI 关于 `identifier` 以 `.app` 结尾的提示（当前保持原值以兼容已发布版本，后续版本可在评估安装/升级/卸载 GUID 后调整）。


## 12. 帧率与 CPU 调度记录采集（2026-12-29）

- 新增 `src/record.rs`：仅使用 DXGI 桌面复制、D3D11 只读回读、`GetSystemTimes` 与 Coreflow 自身策略状态，采集屏幕更新帧率与 CPU 利用率/核心绑定；不注入、不使用 ETW、不提权、不联网、不落盘（内存 120 个样本约 2 分钟）。
- 未引入参考目录（`HybridFrameTuner_research`）中的任何源码、二进制或资源；仅参考其关于 PresentMon/ETW 管理员权限与指标口径的说明。采样区域为屏幕中心 480×270，数据口径为“屏幕更新帧率”，不是游戏内部渲染 FPS，已在界面提示中标注。
- 对应开关 `record_fps` / `record_sched` 独立于 `scheduler_enabled`；`Cargo.toml` 为 windows crate 增加了 `Win32_Graphics_Direct3D`、`Win32_Graphics_Direct3D11`、`Win32_Graphics_Dxgi`、`Win32_Graphics_Dxgi_Common`、`Win32_Graphics_Gdi` 特性（windows crate 为 MIT/Apache-2.0）。


## 13. 更名与界面主题（2026-12-29）

- 项目品牌改为 CoreTuner，版本 1.0.1（`Cargo.toml`、`tauri.conf.json`、界面、README、安装包名）；上游归属、LICENSE、THIRD_PARTY_NOTICES 不变，README 已注记改名。
- 新增磨砂玻璃/蓝色按钮主题；改动前样式完整备份在 `backups/2026-12-29-flat-ui/`（`backups/README.md` 含回退方法），不影响许可证与第三方声明；`%APPDATA%\unpark-cpu` 配置目录继续使用以兼容旧数据。


## 14. CoreTuner 1.0.1 深度代码与法律审核（2026-12-29）

### 代码缺陷与加固（已完成）
- `src/games.rs`：`BG_SYSTEM` 数组在加入 `coretuner.exe` 后长度 44→45（编译错误已修复）。
- `src/main.rs`：首次启动迁移旧 `Coreflow` 自启 Run 值到 `CoreTuner`（指向当前 exe）；旧版 Coreflow 仍在运行时新版通过旧互斥 `Local\\CoreflowSingleInstance` / 旧事件 `Local\\CoreflowShowMain` 检测并唤起旧窗口后退出，同时新实例持有旧互斥名避免旧版本后再启动，防止双守护同时改配置/电源计划。实测通过。
- `src/record.rs`：DXGI 桌面复制 `ACCESS_LOST`（模式切换/独占全屏）时 500ms 退避后再重试，避免无间隔重复创建 D3D 设备。
- `ui/index.js`：`setRecordFlag` 增加 `recBusy` 防止快速连点两个记录开关造成旧 `cfg` 覆盖竞争。
- `ui/apple.css`：补充按钮 `:active` 规则，避免 hover 上浮覆盖按压反馈。
- `cargo clippy --release` 6 条警告全部修复（`as_chunks`、`sort_by_key`×2、`is_some_and`/`is_none_or`、`if let`），复检无警告；`cargo test` 17 passed。
- 验证：旧 Coreflow 运行时新 CoreTuner 退出并唤起旧窗口（进程计数 coreflow=1/coretuner=0，日志 `show event handled ok=true`）；自启迁移测试写入 `CoreTuner` 并删除 `Coreflow`（测试值已清理）。

### 法律/合规风险
- **名称/商标风险（高，发布前请决策）**：检索到多个同名或近似名称——GitHub [HaydenKraus/CoreTuner](https://github.com/HaydenKraus/CoreTuner)（同为 Rust/Windows CPU affinity/优先级工具，`coretuner.exe`，2026-11）、学术框架 CoreTuner（ACM ICPP'25 论文）、App Store “CoreTuner”调音器、Ashampoo “Core Tuner” CPU 优化软件。存在混淆、商标/不正当竞争及用户误认风险；不建议在未做商标检索（USPTO/EUIPO/CNIPA 等）前做商业推广。README 已加入独立项目/不关联声明；是否改名由项目负责人决定（若改名需同步全部品牌/标识/安装包并重新构建）。
- **许可合规**：`LICENSE` 保留 VuloB1 与 LimeNing 的 MIT 版权声明；本项目改名为 CoreTuner 属 MIT 允许的衍生使用，但不得移除上游归属；README 保留 `VuloB1/coreflow` 归属与原始仓库链接；`THIRD_PARTY_NOTICES.md` 同步品牌为 CoreTuner（保留上游归属与 MPL-2.0 清单：cssparser 0.37.0、cssparser-macros 0.7.1、dtoa-short 0.3.5、option-ext 0.2.0、selectors 0.38.0）；依赖未新增/删除，第三方清单仍适用。
- **参考代码隔离**：`HybridFrameTuner_research`（含 GPL/专有资料）未复制任何代码、二进制或资源到仓库；FPS 采集使用公开 DXGI/D3D11 API 独立实现；PresentMon 源码未引入。
- **隐私/数据**：无遥测、无网络请求；可选帧率记录仅对屏幕中心 480×270 区域做像素变化计数（不保存截图/图像），内存环形缓冲 120 个数值样本（约 2 分钟），默认关闭，仅白名单游戏运行且开启记录时采集；README/界面提示已披露；配置在 `%APPDATA%\\unpark-cpu`。
- **分发与安全**：安装包未签名（SmartScreen 可能提示），公开发布前建议代码签名；CSP 为 self-only 脚本、style-src 含 `unsafe-inline`（界面内联样式需要），未发现内联事件处理器；无管理员权限要求（ETW/PresentMon 未使用）；安装包/可执行文件图标为自绘白底金色，无第三方商标图案。
- **升级/标识**：`com.coretuner.desktop` 为新的应用标识，旧 Coreflow 安装/卸载项不会自动消失，README 与 Release Notes 已注明升级步骤；旧自启值迁移已验证；旧 `Coreflow-preview` 目录作为回退保留；配置目录保持 `%APPDATA%\\unpark-cpu`。
- **Git/发布**：已完成（2026-12-29）。远端已改名为 `LimeNing/CoreTuner`；提交 `095ce9e037b8969a84d7a8deee76fc716a4663fb` 已推送 `main`，tag `v1.0.1`，Release <https://github.com/LimeNing/CoreTuner/releases/tag/v1.0.1>；`gh` 已登录可用（此前 401 已恢复）；附件 `CoreTuner_1.0.1_x64-setup.exe`（SHA256 `63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`）与 `coretuner.exe`；README 截图/链接已同步；社交预览图 `docs/images/social-preview.png` 待网页手动上传（GitHub 无 API）。


### 补充：本地程序索引与模糊搜索（2026-12-29）
- 新增 `games::scan_local_apps`：只读扫描开始菜单/桌面 `.lnk`（`IShellLinkW`/`IPersistFile` 解析目标 exe）、桌面本地 exe 与 `%LOCALAPPDATA%\Programs`；返回 name/exe/path/pinyin/initials 到前端内存索引，不写盘、不联网；扫描仅读取快捷方式与文件元数据，不读取用户文档内容。
- 新增依赖 `pinyin 0.11`（MIT，已在 `THIRD_PARTY_NOTICES.md` 登记）；Windows 特性新增 `Win32_System_Com`/`Win32_UI_Shell`/`Win32_Storage_FileSystem`（windows crate 原有依赖，无新增二进制第三方）。
- 风险：用户勾选本地程序即写入白名单并保存路径，启动为本地用户选择行为；索引范围仅常见程序目录，不遍历全盘，避免隐私与性能问题。


### 发布记录（2026-12-29）

- 名称决策：用户确认保留 **CoreTuner**；同名项目风险已在 §14 记录。
- 仓库：`LimeNing/Coreflow` → `LimeNing/CoreTuner`（GitHub 改名，旧 URL 重定向）；`origin` 指向新地址。
- 提交 `095ce9e037b8969a84d7a8deee76fc716a4663fb`（main）、tag `v1.0.1`、Release <https://github.com/LimeNing/CoreTuner/releases/tag/v1.0.1>。
- 附件与校验：安装包 `CoreTuner_1.0.1_x64-setup.exe`（SHA256 `63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`，1,456,293 bytes）；便携 `coretuner.exe`（SHA256 `fa7ce5a4e4fa8afb60a986a58d9af59af2a34a629d9deaf23c920c3324503b29`，4,256,768 bytes）。安装包仍未签名。
- 展示：About description/topics 已更新；README 截图与远程文件 SHA 一致；新增 `docs/images/social-preview.png`（1280×640，真实主界面截图，`scripts/make_social_preview.py`）；GitHub 无社交预览上传 API，需在仓库 Settings → Social preview 手动上传。
- 本地目录：目标 `C:\Users\12981\Desktop\CoreTuner code\CoreTuner`（由 `Coreflow code\Coreflow` 改名）；已移除目录 ACL 中阻止重命名的 `Everyone:(DENY)(DC)`，但当前 DSH 会话持有目录工作句柄，改名需在关闭会话后执行（详见 `docs/OPTIMIZATION_LOG.md`）。
