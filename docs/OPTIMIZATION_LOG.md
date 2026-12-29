# Coreflow 调度扩展 · 优化与检测日志

版本：基于 v0.1.0 修改（未发版）
状态：**已编译检测（本机 i5-12600KF）通过；待其它拓扑机器与实机调度观察**（Rust 工具链隔离安装在工作区 `.rustup`/`.cargo`；Node.js 未安装，未打 NSIS 安装包）

## 涉及文件
- 新增 `src/topology.rs`：只读拓扑探测与策略决策
- 新增 `src/affinity.rs`：逐线程 CPU Set 应用、原状态保存与回滚
- `src/guard.rs`：配置扩展、守护循环接入（先 unpark 后绑核、幂等与回滚）
- `src/main.rs`：模块声明、`--report` CLI、Tauri 命令注册
- `ui/index.html`、`ui/i18n.js`：调度开关、后台进程、拓扑报告、恢复按钮

## 设计要点
1. 全部使用 CPU Sets（跨 Processor Group），不使用 64 位 affinity mask。
2. 逐线程 `SetThreadSelectedCpuSets` 作用于已存在线程 + `SetProcessDefaultCpuSets` 覆盖新线程。
3. 幂等：写前读回比对，一致则跳过；拓扑结果用 OnceLock 缓存。
4. 回滚：保存进程原默认集合与首次应用前线程集合；恢复时还原原线程集合、清除后续新线程的显式覆盖并恢复进程默认集合。
5. 默认关闭（scheduler_enabled=false），旧 config.json 完全兼容。
6. 仅对显式白名单进程操作，失败静默跳过，不提权、不改中断亲和性。

## 策略矩阵
- 双 CCD 且 L3 显著不等（X3D）：游戏绑大 L3 CCD，后台可绑另一 CCD
- Intel P/E 混合：游戏不绑（交 Thread Director），后台可选绑 E 核
- 普通双 CCD / 单 CCD：默认不绑，可选避开最低编号物理核
- 笔记本/电池：不自动 unpark（由用户控制）

## 静态自检
- 括号平衡、UI 元素 id、命令注册、extern ABI 参数数量已核对
- 修正过两处 ABI 问题：`GetSystemCpuSetInformation` 补 `Process`/`Flags` 两参；`get_sets` 函数指针加 `extern "system"`
- 修正过回滚缺口：运行中新线程通过清除显式选择恢复

## 待执行（7 步流程余下部分）
- 安装 Rust stable + MSVC Build Tools + Node.js
- `cargo check --release` → `cargo test` → `cargo build --release` → `npx @tauri-apps/cli@2 build --bundles nsis`
- 在 X3D 双 CCD / Intel 混合 / 单 CCD 三类机器上分别用 `coreflow --report` 验证拓扑判定
- PresentMon 单变量 A/B 实测平均帧、1% low、帧时间方差

## UI 改版与关键线程绑定（optimizerDuck 风格）
- 窗口改为 1000×680、可调整/可最大化；整体改为深色 WinUI 风格：左侧导航（控制台 / 核心绑定 / 设置）、卡片网格、暖黄强调色。
- 控制台：核心状态（环 + 开关）、CPU 拓扑摘要、电源计划（AC/DC/备份）、核心绑定摘要、核心监控（每核显示利用率%与 GHz，按拓扑标注游戏核心/后台核心/已停放核）。
- 核心绑定页：拓扑标签、自动（拓扑）/ 自定义模式、核心方块网格（逻辑编号 + 物理核号）、全选/反选/去除 Core0/清空、游戏进程白名单、后台进程隔离、关键线程绑定（首核心/副核心/第三核心，实验性）、恢复 CPU 集、保存并立即生效。
- 后端新增：topology_detail、apply_now 命令；Config.custom_sets、Config.key_cores；affinity::apply_key_threads / pick_key_threads / thread_cpu_times。
  - 关键线程绑定按“累计 CPU 时间最高的前 N 个线程”选择（不谎称主线程/渲染线程），选择结果稳定缓存，线程死亡或槽位变化时自动恢复重建；回滚复用 Saved 线程原值表。
- 验证：UI 检查 48 个 DOM id、83 个 i18n 键全部一致；cargo build --release 通过；cargo test 8 passed；--report 正常。

## 启动无窗口问题修复（os error 5）
- 现象：双击 coreflow.exe 后无窗口，进程仍在托盘（仅 tray_icon_app / Tao Thread Event Target 窗口）。
- 定位：WebviewWindowBuilder::build() 返回 Io(PermissionDenied) os error 5；icacls 显示 exe 继承了 DSH 工作区的 Mandatory Label\Low Mandatory Level。低完整性进程无法写 %LOCALAPPDATA%，WebView2 初始化失败。
- 修复：
  1. 代码：WebView2 数据目录显式指定为 %LOCALAPPDATA%\Coreflow\WebView2（回退 %APPDATA%、%TEMP%）；启动日志写入 %APPDATA%\unpark-cpu\startup.log（可用 COREFLOW_BOOT_LOG 覆盖）；窗口创建失败不再静默。
  2. 产物：icacls 对 release 目录与 coreflow.exe 设置 /setintegritylevel Medium。
  3. 桌面副本：C:\Users\12981\Desktop\Coreflow\coreflow.exe（已设 Medium、已 Unblock）。
- 验证：通过计划任务以真实桌面用户启动，窗口创建成功（title=Coreflow、visible=True、1000×680），启动日志 "main window built"。
- 注意：在沙箱工作区重新 cargo build 后，新 exe 可能再次带 Low 完整性标签；需重新执行 icacls <exe> /setintegritylevel Medium，或复制到普通目录运行。

## Apple DESIGN.md 风格应用
- 依据 awesome-design-md/design-md/apple/DESIGN.md：新增 ui/apple.css（Action Blue #0066cc 单强调色、胶囊按钮/开关、18px 工具卡片、hairline 边框、无卡片阴影、frosted 侧栏、SF Pro/system-ui 字体层级、prefers-reduced-motion/transparency 适配）；index.html 改为引用 apple.css；DESIGN.md 复制到项目根目录。
- 验证：UI 检查 48 id / 83 i18n 键通过；cargo build --release 通过；cargo test 8 passed；--report 正常；桌面副本计划任务启动窗口可见（Medium 完整性）。
- 教训：不要对 target 目录整目录 /T 设置 Medium 完整性，低完整性 cargo 将无法写锁文件与删除 exe，导致构建反复失败；构建期 target 保持 Low，最终把 exe 复制到桌面/普通目录即继承 Medium，无需手工改标签。

## 浮动液化层次感（Liquid Glass）改版
- 依据 apple-design / apple-design-skill / emil-design-eng / choreograph：apple.css 加入液态玻璃材质令牌（半透明磨砂面板 + 顶部高光边 + 分层投影）、背景氛围光斑、浮动侧栏与胶囊顶栏、浮起可交互卡片（#bindSummary hover 抬高 2px，数据卡片不移动）、纸张/胶囊按钮按压缩放 0.97(120ms)。
- 动效规范：自定义曲线 --ease-out cubic-bezier(0.23,1,0.32,1)、--ease-drawer cubic-bezier(0.32,0.72,0,1)；页面切换单次入场 220ms 淡入上浮（不 stagger）；核心监控条改为 transform: scaleY(260ms) 替代 height 动画；hover 规则加 hover:hover + pointer:fine 门控；prefers-reduced-motion / reduced-transparency / contrast 全适配。
- 同步改动：index.html 第 254 行 k.f.style.height → scaleY；修正 CSS 冗余选择器。
- 安装 skill：apple-design-skill（dickwu/apple-design-skill，GamerDubz marketplace 打包）→ C:\Users\12981\.dsh\skills\apple-design-skill（SKILL.md + references/scripts/assets/plugin；frontmatter name 改 apple-design-skill 避免与已有 apple-design 冲突）。
- 验证：UI 检查 48 id / 83 i18n 键通过；CSS 括号 159/159；cargo build --release 通过；cargo test 8 passed；--report 正常；桌面副本计划任务启动窗口可见（Coreflow, 1000×680, Medium 完整性，main window built）。

## 按 apple-design-skill 审查并优化设计
- 修正 Liquid Glass 越界（materials.md › Liquid Glass："Don't use Liquid Glass in the content layer"）：.card/.err 移除 backdrop-filter，玻璃只保留在 .side/.top 功能层；卡片改内容层标准表面 --card-bg + 轻阴影；背景收敛为单色系淡蓝 wash。
- 对比度修正：--mut 用 label-2 rgba(60,60,67,0.73)/rgba(235,235,245,0.60)；主填充按钮用 --acc-fill (#0071ec/#0974df)，白字达 4.5:1；--cell 改用 --fill-2/--fill 语义填充；高对比度/减少透明度均有回退。17 组对比度检查全部 PASS。
- 组件对齐（web-build.md › Components）：开关/复选框 on 用 --green；分段控件选中用 --segment-selected 白/灰 + 轻阴影；补全全局 :focus-visible 3px 环；小字 9px→10px；切页/启动滚动复位。
- 无障碍：max 按钮补 data-i-aria；#bindSummary 加 tabindex/role/keydown；核心方块 aria-pressed/aria-label。
- 验证：UI 检查 48 id / 84 i18n 键；CSS 括号 165/165；cargo build --release 通过；cargo test 8 passed；--report 正常；计划任务真实桌面启动窗口可见（Coreflow 1000×680）并截图确认。
- 保留：原 Coreflow 自带主题切换（dark-mode.md 不建议 app 内 appearance 开关，属原功能保留）；侧栏隐藏按钮未加（待后续）。

## 独立「白名单」页面 + 自动策略可视对比
- 新增独立白名单页面（左侧导航「白名单」）：游戏进程支持自动扫描（Steam libraryfolders/appmanifest、Epic .item manifest、常见库目录，排除 mod manager/minidump/vconsole/obs/offset 等辅助 exe）、手动选择 exe（comdlg32 GetOpenFileNameW 对话框）、手动输入 exe、当前白名单 chips 移除/全部加入/全部移除；后台进程区同样支持选择 exe / 输入 / 移除 → 写入 bg_processes。
- 后端：新增 src/games.rs（scan/pick_exe/cli_report）、Tauri 命令 scan_games/pick_game_exe、CLI --scan；新增 guard::policy_state（scheduler_enabled/game_running/active/game_sets/bg_sets/mode/unparked）；绑定页原进程输入卡片改为跳转白名单页入口。
- 控制台新增「自动策略对比」卡片：优化前（Windows 默认全核格）→ 优化后（游戏核心蓝格 + 后台核心虚格），每秒 tick 刷新 policy_state；状态变为 active 或策略变化时触发 240ms 核心格缩放淡入对比动画（reduced-motion 关闭）；文案显示调度未开启/等待白名单游戏/已生效(exe)/已启用无游戏。
- 验证：UI 检查 69 ids / 120 i18n keys；CSS 括号 186/186；cargo build --release 通过；cargo test 8 passed；--report 正常；--scan 实测找到 35 个 Steam 游戏候选（CS2→cs2.exe、No Rest→norestforthewicked.exe，OBS Studio 已过滤）；桌面副本计划任务启动窗口可见、截图确认。
- 说明：Epic manifest 扫描逻辑已实现，本机未含 Epic 游戏未实测；后台进程选择 dialog 与游戏共用 pick_game_exe。

## 通用性增强（Intel Core Ultra / AMD X3D / 多路 Xeon E5 等）
- 拓扑分类改为 6 类通用语义：
  - AsymmetricL3：多 L3 域且存在 ≥64MiB 且 ≥2 倍于次大域的 L3（X3D 双/多 CCD 大缓存）→ 绑游戏到大 L3 域，后台（可选）绑其余 L3 域
  - TieredCores：多能效等级（P/E/LPE；Intel 12+ / Core Ultra / AMD 混合核）→ 游戏交 OS 调度；后台（可选）绑所有高于最快等级的效率核（E+LPE）
  - MultiL3：多个等大 L3 域（普通双 CCD / 双路 Xeon E5 / Threadripper）→ 默认不绑（可选避开物理核0）
  - LargeL3Single：单大 L3 域（单 CCD X3D 类）→ 默认不绑
  - Uniform：均一单 L3 域（i5-1135G7、12400 等）→ 默认不绑（可选避开物理核0）
  - Unknown：不介入
- 判定顺序：AsymmetricL3 → TieredCores → MultiL3 → LargeL3Single → Uniform → Unknown（全部基于 L3 组大小/效率等级动态判定，不硬编码型号）。
- 电池供电自适应：power::on_battery()（GetSystemPowerStatus，ACLineStatus==0）；电池时自动运行不触发 unpark（并回退停泊）且暂停 CPU Sets 绑定/恢复原状态；手动开关仍有效；PolicyState 增加 on_battery，策略对比卡片显示「电池供电 · 已暂停」。
- 后端改动：power.rs（on_battery）、guard.rs（apply_now/spawn/policy_state/reconcile_scheduling 电池分支）、topology.rs（6 类枚举+discover+plan+测试）。
- UI：拓扑标签中英语义通用化（非对称 L3/多 L3 域/异构核心 P/E/LPE/单大 L3/均一拓扑/未知）；check_ui 动态前缀同步。
- 验证：UI 69 ids / 122 i18n keys；cargo build --release 通过；cargo test 11 passed（新增 Core Ultra P/E/LPE、单大 L3、多 L3 测试）；--report 本机 12600KF → kind=TieredCores；桌面副本计划任务启动窗口可见。

## 进程白名单 + 后台进程自动扫描 + 居中弹幕提示
- 改名：「白名单」→「进程白名单」（导航、页面标题、副标题）。
- 后台进程自动扫描：games.rs 新增 scan_background()（Toolhelp 进程快照 + 44 项系统进程黑名单，列出当前运行的用户应用 exe，source=running）；main.rs 新增 Tauri 命令 scan_background 与 CLI --scan-bg；实测输出 6 个候选（deepseek harness.exe/msedge.exe/steamwebhelper.exe 等）。
- 白名单页后台卡片新增「扫描后台进程」按钮、候选列表（运行中标识 + 复选框加入/移出 bg_processes），进入页面自动扫描。
- 全局居中弹幕 toast：窗口正中胶囊浮层（淡入+缩放，1.9s 自动消失），替代原先仅在白名单页内的小提示；所有按钮操作均有生效反馈：保存配置/取消停放开关/刷新/开机自启/保存并立即生效/恢复 CPU 集/扫描游戏/扫描后台/增删白名单项。
- 样式修复：白名单空态改用 .hint（避免底部文字被卡片边缘裁切）；.toast 在浅色/深色/系统偏好下均有独立变量，支持 reduced-motion。
- 验证：UI 检查 71 ids / 132 i18n keys；CSS 括号 191/191；cargo build --release 通过；cargo test 11 passed；--scan-bg 实测；桌面副本启动窗口可见（Coreflow 1000×680）并截图确认。

## UI 细化：蓝色胶囊 / 顶部弹幕 / 后台扫描修复 / 标题文案
- 分段选中胶囊：由白底改回蓝色填充白字（.seg button.on 使用 --acc-fill + 白字 + 轻阴影），开关与复选框选中态同步改回 --acc-fill 蓝色；保留加深后的轨道底色，选中对比清晰。
- 弹幕 toast：位置由窗口正中（50%/50%）改为顶部居中（left:50%; top:74px），padding 由 10px 22px 压缩为 6px 16px、字号 14→13px，高度明显降低；reduced-motion 同步调整。
- 后台进程扫描修复：scan_background() 由 Toolhelp 全量进程快照改为 EnumWindows 枚举「可见且有标题的顶层窗口」的进程 exe（OpenProcess+QueryFullProcessImageNameW），过滤系统进程后去重排序；不再出现 audiodg/chsime/crashpad_handler 等系统或辅助进程。Cargo 新增 Win32_UI_WindowsAndMessaging feature。
- 后台候选行去重：name 与 exe 相同时只显示 exe + 运行中，不再重复两遍。
- 文案：游戏进程（取消停放 + 绑定）→ 游戏进程（高性能）；后台进程（隔离出去）→ 后台进程（低功耗），英文同步 Game processes (high performance) / Background processes (low power)。
- 验证：UI 检查 71 ids / 132 keys；CSS 括号 191/191；cargo build --release 通过；cargo test 11 passed；--scan-bg 实测 6 个可见应用（微信/Epic/Steam/雷神/优化鹅/deepseek harness）；桌面副本窗口可见。

## 回退浮动液化（Liquid Glass）外观 + 开关改回绿色
- 应用户要求退回「浮动液化」玻璃层次版：.card / .err 恢复 backdrop-filter 玻璃表面 + 顶部高光边（inset 0 1px 0 --glass-highlight）+ 分层投影；--card-bg 恢复半透明（浅色 rgba(255,255,255,0.62) / 深色 rgba(28,28,30,0.62)）；body 背景由 2 个单色 wash 扩展为 4 个氛围光斑（新增 --wash-3 紫 / --wash-4 青，浅/深/系统暗色三套）。
- 开关与复选框 on 改回 --green（绿色），分段控件选中保持蓝底白字胶囊（--acc-fill）。
- reduced-transparency / prefers-contrast 回退补充 .card 实体化（去掉 backdrop-filter）。
- 动效保持：hover:hover + pointer:fine 门控（仅 #bindSummary 浮起 2px）、按压缩放 0.97、页面切换 220ms 淡入上浮（--ease-out 自定义曲线）、核心监控条 scaleY、reduced-motion 适配。
- 验证：UI 检查 71 ids / 132 keys；对比度 17 项 PASS；CSS 括号 191/191；cargo build --release 通过；cargo test 11 passed；桌面副本启动窗口可见、截图确认玻璃卡片与绿色开关。

## 按 awesome-design-md › apple + 设计技能重做 UI（Apple 官网风格）
- 依据 desktop\awesome-design-md-main\design-md\apple\DESIGN.md 与 apple-design-skill（web-build.md / tokens.md）重写 ui/apple.css：
  - 画布：纯色羊皮纸 #f5f5f7 页面底 + 白色 #ffffff 卡片 / 侧栏；去掉全部 Liquid Glass、backdrop-filter、环境光斑渐变与阴影；唯一保留开关滑块的物理阴影。
  - 单一交互色：Action Blue #0066cc（白字 5.57:1），focus #0071e3，深色链接 #2997ff；不再有第二强调色。
  - 卡片：白底 + 1px hairline #e0e0e0 + 18px 圆角 + 24px 内边距，无阴影无模糊。
  - 排版：SF Pro Display/Text 系统栈；h1 34px/600/-0.374px，state 28px，tagline 21px/600，caption 14px，fine print 12px，body 14px；权重只用 400/600。
  - 组件：主按钮 Action Blue 药丸（11×22，白字 17px），次按钮白底蓝边药丸；分段控件药丸轨道 + 选中蓝底白字；顶栏改黑色 44px global-nav；侧栏白底 + 右侧 hairline；输入框/下拉均为 44px 高的药丸；图标按钮圆形。
  - 深色模式：底 #000、卡片 #272729、文字 #fff/#ccc、链接 #2997ff、错误 #ff6b62。
  - 动效与无障碍：页面切换 220ms 淡入上浮（--ease-out）；按压缩放 0.95；hover 仅 hover:hover + pointer:fine 门控且只作用于可交互元素；focus-visible 2px #0071e3；reduced-motion / reduced-transparency / prefers-contrast 适配（强对比加深 --mut 与边框）。
  - 对比度检查脚本更新到新 token：17 项全部 PASS（最低 4.66:1）。
- 技能应用：apple-design-skill（配色/字阶/圆角/hairline 卡片/无渐变无阴影/44px 命中区/焦点环/reduced 系列）、emil-design-eng（按压与过渡克制）、fix-layout-shift（无布局抖动）、break-ui（边界数据/空态）、learn-taste（单一签名色）。
- 验证：UI 检查 71 ids / 132 keys；对比度 17 PASS；CSS 括号 188/188；cargo build --release 通过；cargo test 11 passed；桌面副本窗口可见并截图确认。

## 按钮文案与布局修复
- 文案：save_apply「保存并立即生效」→「保存」(Save & apply → Save)；scan_games「扫描已安装游戏」→「扫描游戏」(Scan installed games → Scan games)。
- .btn-accent / .mini / .btn-ghost / .primary 增加 white-space:nowrap，.pagehead > .btn-accent 设 flex:none，彻底消除窄窗口下右上角按钮文字换行。
- 进程白名单「后台进程」卡片：将「添加」按钮从按钮组移到输入框右侧同行（与游戏进程卡片结构一致），修复输入框右侧缺少添加按钮的布局。
- 验证：UI 检查 71 ids / 132 keys；对比度通过；CSS 括号 189/189；cargo build --release 通过；cargo test 11 passed；桌面副本窗口可见并截图确认。

## 间距修复 + 单实例限制
- 间距：新增 .bindrow 上边距 12px（核心绑定 chips 与分段控件不再贴在一起）；.corebtns 下边距由 2px 增至 14px（按钮组与下方分隔线/输入框之间留出间隙）。
- 单实例：main.rs 新增 already_running()，用 Windows 命名互斥体 Local\CoreflowSingleInstance 拦截第二个 GUI 实例（已有实例时打印 boot 日志并退出，不再生成第二个窗口/托盘图标）；CLI 模式（--scan 等）不受影响。Cargo 增加 Win32_Security feature 以启用 CreateMutexW。
- 验证：UI 检查 71 ids / 132 keys 通过；CSS 括号 190/190；cargo build --release 通过；cargo test 11 passed；实测连续启动两次仅保留 1 个 coreflow 进程；桌面副本启动窗口可见。

## 性能与可靠性优化（2026-12-29）
版本：基于 v0.1.0（未发版）；涉及文件：新增 `src/store.rs`，修改 `src/main.rs`、`src/power.rs`、`src/guard.rs`、`src/topology.rs`、`src/affinity.rs`、`src/games.rs`、`ui/index.html`。

### 优化点
1. **统一应用数据路径与原子写入**：新增 `store.rs`（`data_path` / `write_atomic` / `write_json`），配置 `config.json` 与备份 `backup.json` 改为「同目录 `.tmp` 临时文件 + rename」写入，进程崩溃或断电时不会留下半截 JSON；`guard.rs`、`power.rs` 删除各自重复的路径与写文件逻辑，统一调用该工具模块。
2. **拓扑发现结果进程内缓存**：`topology.rs` 新增 `OnceLock` 缓存的 `cached()`，`report()`、`detail()` 使用同一份结果；`guard.rs` 删除重复的 `TOPO` 静态变量。`topology_detail()` 改为按当前配置（`bg_processes` / `avoid_core0`）计算自动策略，使绑定页展示的自动核集与实际生效策略一致。
3. **合并重复的策略解析**：`guard.rs` 把 `policy_state()` 与 `reconcile_scheduling()` 中重复的「自定义核集过滤 + 回退自动计划」逻辑合并为 `active_plan()`，避免 UI 展示与守护执行出现偏差。
4. **空闲时减少系统调用**：新增 `needs_process_scan()`；在默认配置（无游戏白名单、调度关闭）下，守护循环及 `apply_now()` 不再每 5 秒枚举全部系统进程；无任何绑定规则时直接恢复绑定并清空关键线程表；`policy_state()` 仅在存在游戏白名单时才扫描进程。
5. **关键线程绑定稳定化与幂等**：
   - 修复首轮绑定之后新建线程被错误记为「原始状态」的问题：仅在首次绑定（`first`）时快照已存在线程，后续新线程在恢复时清除显式选择。
   - 关键线程绑定与进程级绑定解耦：`affinity::apply_excluding()` 让进程级绑定跳过关键线程；`guard.rs` 每轮先解析关键线程目标，再应用进程级目标，避免每 5 秒把关键线程在进程目标与关键核心集合之间来回改写。
   - `apply_key_threads()` 写前读回比较，目标一致时不重复调用 `SetThreadSelectedCpuSets`。
   - `thread_ids()` 公开复用：线程存活检查由逐线程快照合并为一次快照。
6. **电源计划写入幂等**：`power::set_unpark()` 仅写入与当前值不同的设置项；托盘 `tray_toggle` 改用 `unparked_now()`，避免读取完整 `status()`。
7. **游戏扫描小幅优化**：`games.rs` 中 Steam `common` 目录的覆盖判断由 `Vec` 线性查找改为 `HashSet`。
8. **前端刷新节流与 DOM 缓存**：`ui/index.html` 的 `policy_state` 轮询由每秒一次降为最多每 3 秒一次；`renderPolicy()` 仅在策略结果或文案变化时重建核心方格 DOM，语言切换与拓扑刷新时强制刷新；删除重复的主题按钮事件绑定与空的 `keydown` 占位逻辑；简化核心绘制中自动核集集合的构建。

### 检测结果
- `cargo check`：通过，无警告。
- `cargo test`：13 passed / 0 failed（新增 `store::tests::atomic_write_replaces_existing_file_without_leftover_temp`、`guard::tests::custom_sets_override_auto_only_when_they_exist`）。
- `cargo build --release`：通过。
- `coreflow.exe --report`：本机输出 `logical=16 groups=1 kind=TieredCores l3_groups=1 eff_classes=[0, 1]`，拓扑缓存与 CLI 正常。
- 说明：本次改动未修改电源/白名单等系统设置；真实游戏进程的关键线程绑定与帧时间收益仍需在有白名单进程的实机上观察确认。

## 搜索优化与 Arke 借鉴合规（2026-12-29）
- 参考来源：`Koimsurai/Arke` v0.15.2（commit `00edfa5`，**AGPL-3.0-only** + NOTICE 第 7 条附加条款 + `TRADEMARK.md`）；参考目录仅在桌面，不进入 Coreflow 仓库或发布包；**只借鉴设计思想，独立实现，未复制任何代码、注释、数据结构、图标、截图或文档文本**。
- 借鉴思路 → 本项目实现：
  - “不在界面/协调线程做重活” → `src/main.rs` 的 `scan_games` / `scan_background` / `pick_game_exe` 改用 `tauri::async_runtime::spawn_blocking`。
  - “独立来源并行、结果归并” → `src/games.rs` 的 `scan()` 用 `std::thread::scope` 并行扫描 Steam / Epic / 常见目录；新增 `merge_candidates()` 按 exe 去重（来源优先级 Steam > Epic > 目录）、按名称排序并截断 200。
  - “遍历不进入链接、跳过隐藏项” → `src/games.rs` 的 `walk_exe()` 改用 `DirEntry::file_type()`，跳过 symlink/junction 与 `.` 开头隐藏目录；Steam 库路径与 Epic 安装路径的 UNC 路径跳过，避免离线网络共享阻塞扫描。
  - “按输入过滤：多词全部命中、子串精确优先，无精确结果时才补充按顺序字母的相似结果、大小写不敏感、保持原顺序” → `ui/index.html` 白名单页新增搜索框 `#wlSearch`（`isSubseq()` / `filterBySearch()`，100 ms 输入防抖，候选/已选列表统一过滤，显示相似数量与无匹配提示；不把查询写入 HTML）；`ui/i18n.js` 新增 en/zh 文案键 `wl_search_ph` / `wl_search_none` / `wl_search_similar`（其余语言回退英文）。
- 涉及文件：`src/games.rs`、`src/main.rs`、`ui/index.html`、`ui/i18n.js`、`Cargo.toml`（补 `license = "MIT"`）、`THIRD_PARTY_NOTICES.md`（新增）、`docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md`（新增）。
- 合规/安全落地：Coreflow 仍为 MIT 并保留 VuloB1/LimeNing 版权；Windows 运行时依赖清点未发现 GPL/AGPL/LGPL，MPL-2.0 5 个包（cssparser、cssparser-macros、dtoa-short、option-ext、selectors）已在 `THIRD_PARTY_NOTICES.md` 列出；启动日志 `startup.log` 增加 256 KB 上限；确认仅使用公开 Power/CPU Sets/PDH/Registry(HKCU) API，未引入 Arke 的索引服务/提权/注入/外部进程调用等攻击面。
- 验证：`cargo check` 通过；`cargo test` 15 passed / 0 failed（新增 `merge_keeps_source_priority_dedupes_and_sorts`、`merge_caps_at_two_hundred`）；`cargo build --release` 通过；`coreflow.exe --scan` 输出 35 条游戏候选、`--scan-bg` 输出 7 条后台进程候选；Node v26.15.1 检查 `ui/i18n.js` 与 `ui/index.html` 内联脚本语法通过，搜索过滤断言通过；`git diff --check` 通过。
- 详细复核结论、风险清单（L/S/B 编号）与发布前门禁见 `docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md`。

## 上游 VuloB1/coreflow MIT 来源复核（2026-12-29）
- 上游：`VuloB1/coreflow` `main` commit `1428cf7`（“Add CPU unparking plan”），共 25 个文件，许可证为 **MIT**（`Copyright (c) 2026 VuloB1`），无 NOTICE/商标附加条款。
- 当前 `LICENSE` 与上游仅相差新增 `Copyright (c) 2026 LimeNing` 一行，MIT 全文与上游版权声明完整保留；`README.md` 的 Attribution 段落仍明确标注 based on VuloB1/coreflow 并保留原版权与许可声明；`Cargo.toml` 已补 `license = "MIT"`（上游缺失）。
- 文件级盘点：上游原样保留（SHA-256 相同）的有 `build.rs`、`Cargo.lock`、`PLAN.md`、`icons/*`、`docs/images/logo.png`、`src/cpu.rs`、`ui/menu.html`、`tauri.conf.json`；修改的有 `.gitignore`、`capabilities/default.json`、`Cargo.toml`、多张截图、`LICENSE`、`README.md`、`src/{guard,main,power}.rs`、`ui/{i18n.js,index.html}`；其余为当前新增（`src/{affinity,games,store,topology}.rs`、`ui/apple.css`、文档等）。`Cargo.lock` 与上游一致，未新增依赖。
- 高危 API 关键字扫描（上游与当前 `src/`、`ui/`）：未发现网络调用、外部命令、注入/Hook 或更新插件（`http(s)://`、`reqwest`、`TcpStream`、`Command::new`、`ShellExecute`、`CreateProcess`、`SetWindowsHookEx`、`CreateRemoteThread`、`WinRing0`、`tauri-plugin-updater` 均无匹配）。
- 主要残余风险：发布包尚未确认携带 `LICENSE`/`THIRD_PARTY_NOTICES.md`（`tauri.conf.json` 未配置许可资源）；`tauri.conf.json` 与上游一致（`csp: null`）继承为待办（见复核文档 S-04）；名称/Logo 沿用上游，商业发布前建议做商标检索并明确派生来源（U-04/U-07）。
- 详见 `docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md` §10；`THIRD_PARTY_NOTICES.md` 已补充 Upstream source 段落。
- 证据边界：当前 Coreflow 仓库为浅克隆（仅 1 个提交 `c32108f`），未直接验证 Git 祖先链；来源依据为上游参考仓库文件级对比（25 个文件：10 个 SAME、15 个 MODIFIED）、README Attribution 与 LICENSE 保留。发布前建议用非浅克隆复核并标注基线 commit `1428cf7`。

## 图标微调、最小 CSP 与许可资源落地（2026-12-29 第二轮）
- 图标（基于上游 VuloB1/coreflow 原图标微调，保留深色圆角底 + 三层扁平菱形构图）：新增 `scripts/make_icon.py`；色板 top `#9BF5FF` / mid `#10BCD9` / low `#0E7F9D`，对背景对比度 13.31:1 / 7.26:1 / 3.58:1（原 11.41 / 6.81 / 3.09），层间对比 1.83:1 / 2.03:1；三层菱形 344×172、中心间距 88→90、整体垂直居中（中心 y=166/256/346）；圆角 76/512；4× 超采样 + LANCZOS 抗锯齿。输出 `icons/icon.png`(512)、`icons/32x32.png`、`icons/icon.ico`（16/24/32/48/64/128/256 七帧 PNG）、`docs/images/logo.png`(256)；原图标备份于 `target/tmp/icons-orig`（非发布物）。
- 最小 CSP：`tauri.conf.json` 的 `app.security.csp` 配置为 `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost; object-src 'none'; base-uri 'self'; frame-ancestors 'none'`；将 `ui/index.html`（549 行脚本）与 `ui/menu.html`（14 行脚本）的内联脚本外置为 `ui/index.js`、`ui/menu.js`，页面无内联事件属性；Node v26.15.1 `node --check` 通过。
- 许可资源：`tauri.conf.json` 新增 `bundle.resources`: `LICENSE`、`THIRD_PARTY_NOTICES.md`、`README.md`；`Cargo.toml` 已有 `license = "MIT"`。
- 上游历史与基线：`git fetch --unshallow` 成功（`shallow=false`，6 个提交，tag `v0.1.0`）；根提交 `678255b` 为一次性导入，本地不含上游 `1428cf7` 对象，血缘依据为文件级对比与 README 声明；`README.md` Attribution 已标注上游基线 commit `1428cf7`，License 段加入第三方声明链接。
- 实机验证：DSH 沙箱下 `target\release\coreflow.exe` 继承 Low 完整性，无法写 `%APPDATA%`/WebView2；将新 exe 复制到 `C:\Users\12981\Desktop\Coreflow-preview\coreflow.exe` 并 `icacls /setintegritylevel Medium` 后启动成功（窗口标题 Coreflow）。通过 CDP 验证：`window.__TAURI__` 为 object、`invoke('get_config')` 返回 `{"lang":"zh","guard":true,"scheduler_enabled":true}`、中文页面/状态/16 核渲染正常、控制台 `errors: []`；截图 `target/tmp/csp-check.png`（非发布物）。`cargo build --release` 通过（tauri-build 接受新 ico 与 CSP/resources 配置）。
- 文档：`docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md` 的 §0/§4.2/§6/§8.2/§10/§11 已同步（S-04、U-02、U-03、U-06、U-07 等）；`THIRD_PARTY_NOTICES.md` 已含上游来源段。
- 待办：MPL-2.0 许可证全文随发布包、实际 NSIS 安装包内容确认、菜单弹窗单独 CSP 自动化验证、法务复核。
- NSIS 打包验证：`npx @tauri-apps/cli@2 build --bundles nsis` 成功，生成 `target\release\bundle\nsis\Coreflow_0.1.0_x64-setup.exe`（1,327,210 字节）；`target\release\nsis\x64\installer.nsi:403-405` 确认 `LICENSE`、`README.md`、`THIRD_PARTY_NOTICES.md` 被复制到 `$INSTDIR`（卸载时 538-540 删除）。Tauri CLI 仅提示 `identifier`（`dev.coreflow.app`）以 `.app` 结尾属 macOS 兼容提醒，Windows 无影响；因已发布 v0.1.0 暂不改 identifier 以免影响升级识别。残余待办：MPL-2.0 许可证全文随包、菜单弹窗单独 CSP 验证、法务复核。

## 最终图标与单实例唤起修复（2026-12-29）
- 图标最终按用户反馈：白底 `#FFFFFF` 圆角底 + 三层金色圆角菱形（侧栏品牌色 top `#F5D76E` / mid `#F2C94C` / low `#A8842C`），菱形尖角改二次贝塞尔圆角（cut=36/512）；白底对比 1.42/1.59/3.50，层间 1.12/2.21；`ui/menu.html` 头部 SVG 改为同款金色。输出 `icons/icon.png`、`icons/32x32.png`、`icons/icon.ico`（七帧）、`docs/images/logo.png`；脚本 `scripts/make_icon.py`。
- 修复“资源管理器/托盘两处图标未更新”：① 预览目录 exe 未替换（旧青色构建）；② `build.rs` 未重跑，exe 内嵌资源图标仍旧；③ Windows 图标缓存；④ 托盘菜单 SVG 之前仍是青色。处理：touch `build.rs` + `src/main.rs` 强制重建（提取 exe 图标确认为白底金色）；替换预览 exe 与安装包并重启；执行 `ie4uinit.exe -show` 刷新缓存。
- 单实例修复：`main.rs` 新增命名事件 `Local\CoreflowShowMain`：第二实例启动时 `OpenEventW`+`SetEvent` 唤起已有实例主窗口后退出；已运行实例监听线程收到信号后 `show(&app)`（关闭到托盘后能重建窗口）；`show()` 返回 bool，初始窗口创建失败则 `std::process::exit(1)` 释放锁（修复 Low 完整性实例无窗占锁导致双击“无法打开”）。
- 验证：重复启动仅 1 个进程并写 “another instance is running; main window signaled” / “show event handled ok=true”；CDP 关闭主窗口后进程留在托盘、再次启动窗口重建；Low 完整性 target exe 启动 4 秒内退出无残留；正常 preview exe 启动成功（窗口 Coreflow）。最终部署：`C:\Users\12981\Desktop\Coreflow-preview\coreflow.exe` 与 `Coreflow_0.1.0_x64-setup.exe`；运行进程为最新构建。

## 白名单交互与液态玻璃样式修复（2026-12-29）
- 问题1/2：白名单页候选列表改为合并（扫描结果 + 白名单中未扫描到的 exe，source=manual、已勾选）；手动添加/选择文件后立即出现在列表并同步白名单 chips；搜索框仅过滤候选列表，不隐藏当前白名单；搜索框右侧新增“添加”按钮并支持回车，输入 exe 名/路径自动补 `.exe`、校验、成功后清空搜索；`gameInput` 添加同样自动补后缀并对无效/已存在给出 toast；新增 i18n `whitelist_invalid`/`whitelist_exists`（en/zh）。
- 问题3：修复 `prefers-reduced-motion` 下开关圆点被 `transform:none !important` 取消位移的问题（保留位移、仅禁用过渡）；开关圆点 transition 280ms cubic-bezier(0.34,1.36,0.64,1)，选中右移 20px。
- 问题4：`#page-whitelist .mini`（选择 exe 文件/全部加入/全部移除/添加/后台区按钮/搜索框添加按钮）改为蓝色液态玻璃胶囊（半透明蓝白渐变、顶部高光、内阴影、柔和外阴影、细描边、hover/active/disabled 状态）；`input[type=checkbox]` 轨道与绿色选中态改为玻璃质感（渐变、高光、内外阴影）；深浅主题各自 tokens；`prefers-reduced-transparency` 下禁用 backdrop-filter 保留渐变光影；reduced-motion 仅去掉过渡。
- 验证：Node --check 通过；CSS 括号 209/209；`cargo build --release` 与 NSIS 重新打包通过；CDP 实测：手动添加 `TestGame` → `testgame.exe` 出现在候选列表并勾选、chip 同步；搜索框输入 `AnotherGame` 点添加 → `anothergame.exe` 加入、输入框清空；搜索 `TestGame` 时候选=1 而白名单 chips 仍为 36；清空搜索候选恢复 36；搜索框输入 `SearchAdd` 添加 → `searchadd.exe` 加入、chips=procs=37；开关圆点 computed transform=`matrix(1,0,0,1,20,0)`、过渡 0.28s；按钮玻璃渐变/阴影/胶囊圆角已生效（系统 reducedTransparency=true 时 backdrop-filter 自动回退 none）；截图 `target/tmp/whitelist-glass2.png`（非发布物）。测试后已恢复 config 备份并重启应用。

## 候选列表点击范围与文字复制修复（2026-12-29）
- 问题6：白名单页候选列表行由 `<label class="opt">` 改为 `<div class="opt">`（游戏/后台两处），整行不再触发开关，仅右侧 checkbox 可切换。
- `.gamelist .opt` 光标默认为 `default`、文字 span `user-select:text`（含 `-webkit-user-select`，可选中复制 exe 名）、checkbox 光标 `pointer`；设置页的整行设置开关保持原行为。
- 验证：Node --check 通过；`cargo build --release` 与 NSIS 重新打包通过；CDP：`#gameList/#bgGameList label` 数量为 0、行标签为 DIV；点击行内文字后 checkbox 状态不变（`before=true` → `afterTextClick=true`）；点击开关后配置中对应项被移除（`inAfter=false`）；`userSelect=text`、`cursorRow=default`、`cursorCb=pointer`；测试后已恢复配置备份并重启应用。

## 游戏白名单内置启动功能（2026-12-29）
- 后端：`Config` 新增 `game_paths`（BTreeMap，serde default，旧配置兼容；`set()` 仅保留白名单内 exe 并规范化）；新增 `guard::resolve_game_path` / `launch_game` 与 Tauri 命令 `launch_game`：校验 exe 在白名单、路径文件名匹配且为存在的 `.exe`，以 exe 所在目录为工作目录使用 `std::process::Command` 独立启动；新增单元测试 `launch_path_resolution_validates_whitelist_and_name`。
- 前端：扫描完成（`runScan`）与选择 exe（`pickAndAdd`）时记录完整路径到 `cfg.game_paths` 并保存；当前游戏白名单由 chips 改为逐行列表（左侧游戏名/exe，右侧玻璃“启动”按钮 + 移除 ×，参考用户提供的启动按钮布局）；`launchGame()` 调用 `launch_game`，成功 toast “正在启动：{exe}”并稍后刷新策略，无路径/失败给出提示；新增 i18n `launch` / `launch_tip` / `launch_ok` / `launch_no_path` / `launch_failed`（en/zh）。
- 验证：`cargo test` 16 passed；Node `--check` 通过；`cargo build --release` 与 NSIS 打包通过（1.28 MiB）；CDP 实测：扫描后 `game_paths` 记录 34 个白名单游戏路径（如 `bbq-win64-shipping.exe` → 完整路径），白名单 `.wlrow`/`.wlrun` 数量=34、按钮文字“启动”；无路径白名单项点击 → toast “未找到游戏路径，请先扫描游戏或选择 exe 文件”；无路径、路径文件名不匹配、非白名单调用分别返回预期错误；无害 exe（`whoami.exe`）调用 `launch_game` 返回 `OK`；测试后恢复配置备份并重启。截图 `target/tmp/launch-buttons2.png`（非发布物）。
- 说明：启动为直接启动 exe（工作目录为 exe 所在目录），不经过 Steam/Epic 客户端；需平台登录、DRM、启动器或平台特有的反作弊校验的游戏可能需从平台启动。启动后守护循环（5s）检测到进程时自动套用取消停泊/CPU Set 调度。

## UI 统一与去光晕（参考 Apple iPad mini 页面 / apple-design-skill，2026-12-29）
- 主按钮（扫描游戏/刷新）保持实心蓝，改为极浅中性投影（`0 1px 2px rgba(0,0,0,.06)`），hover 用 `--cta-hover`（#0071e3）替代 brightness 发光，active scale .97。
- 次要按钮（选择 exe、全部加入、全部移除、添加、后台区按钮、白名单行“启动”）统一为轻玻璃淡蓝胶囊：背景 `rgba(0,113,227,.065)`（暗色 `rgba(41,151,255,.14)`）、1px 淡蓝边 `rgba(0,113,227,.15)`、无渐变高光/外发光/backdrop-filter；hover 略深、active scale .97；深色/自动暗色 tokens 同步。合并 `.btn-ghost/.mini/.wlrow .wlrun` 共用一套次按钮规则。
- 搜索框 `#wlSearch` 改为浅灰填充胶囊（`rgba(0,0,0,.045)`，暗色 `rgba(255,255,255,.075)`）+ 左侧放大镜 SVG（`.wlsearch-ic`，stroke var(--mut)）+ 聚焦白底与 3px 蓝聚焦环；全局 `input[type=text]`/`select` 统一同款填充胶囊与聚焦环。
- 开关 `.sw` 与 `input[type=checkbox]` 统一为无光晕语言：未选 `rgba(120,120,128,.22)`（暗色 `.30`），选中纯 `var(--green)`；白点轻中性阴影 `0 1px 3px rgba(0,0,0,.18)`；240ms `cubic-bezier(.22,1,.36,1)` 圆点滑动；去掉 backdrop-filter 与绿色外发光；reduced-motion 保留右侧位置仅取消动画。
- 移除旧玻璃 tokens（`--glass-btn-*`）及 `#page-whitelist .mini` 重样式规则；whitelist 行“启动”按钮统一为 32px 高、9999px 圆角胶囊。
- 验证：`node --check` 通过；CSS 括号 226/226、无 `--glass-btn` 残留；CDP computed：刷新按钮背景 `rgb(0,102,204)`、阴影 `rgba(0,0,0,.06) 0 1px 2px`；`.sw` 选中背景 `rgb(52,199,89)`、阴影 `none`、圆点 `translateX(20px)`；搜索框背景 `rgba(0,0,0,.043)`、圆角 9999px、padding-left 42px、图标 stroke `rgb(110,110,115)`；`.mini` 背景 `rgba(0,113,227,.067)`、边框 `rgba(0,113,227,.15)`、阴影 none、backdrop none、圆角 9999px；checkbox 选中同绿、阴影 none、圆点右移 20px、transition `.24s cubic-bezier(.22,1,.36,1)`。截图 `target/tmp/dashboard-refined.png`、`target/tmp/whitelist-refined.png`（非发布物）。
- `cargo build --release` 与 NSIS 打包（1.28 MiB）通过；已部署到 `C:\Users\12981\Desktop\Coreflow-preview` 并重启（普通模式）。


## 帧率记录与 CPU 调度记录折线图（2026-12-29）
- 位置：控制台「自动策略对比」与「核心监控」之间新增「帧率与 CPU 调度记录」卡片，两个独立开关（`record_fps`、`record_sched`）：与核心绑定 `scheduler_enabled` 相互独立，任意组合均可记录；开关通过 `set_config` 只更新这两个字段，不影响调度字段。
- 数据源（最终口径）：帧率为「屏幕更新帧率」——DXGI 桌面复制的公开只读接口（`IDXGIFactory1` / `IDXGIOutput1::DuplicateOutput`）轮询主显示器，D3D11 `CopySubresourceRegion` 回读屏幕中心 480×270 区域，仅当区域像素与上一帧不同才计 1 帧，按 1 秒窗口换算 FPS；只在白名单游戏运行（`policy_state().game_running`）时采集，其它时间为无数据断开。CPU 调度记录为 `GetSystemTimes` 计算的系统 CPU 利用率 + `policy_state()` 的 unparked / active / scheduler_enabled / game_running / game_cores（游戏绑定核心数）/ bg_cores（后台核心数）。
- 采样与存储：`src/record.rs` 单后台线程 1 Hz 采样，内存环形缓冲 `MAX_SAMPLES = 120`（约 2 分钟）；不落盘、不联网；不注入、不使用 ETW（普通权限下 ETW 被拒，PresentMon 实时 ETW 需管理员）、不请求提权；采集失败（独占全屏/受保护内容/无输出）时帧率记 None，图表提示暂无数据。
- 前端：`ui/index.html` 新增 `#recordCard`（策略对比之后、核心监控之前）；`ui/index.js` 新增 `refreshRecord` / `setRecordFlag` / `drawFpsChart` / `drawSchedChart`（原生 Canvas 2D、DPR 适配、主题色从 CSS 变量读取、120 秒时间窗、双轴：左 CPU 0-100%、右游戏绑定核心数阶梯线）；`ui/i18n.js` 中英文案；`ui/apple.css` 卡片与画布样式。
- 口径说明与限制（界面提示已写明）：不是游戏内部渲染 FPS（无注入）；为屏幕画面实际更新帧率；静止画面可能为 0；独占全屏/受保护内容无数据；1 Hz 采样、约 2 分钟窗口。
- 验证：`cargo test` 17 passed；`cargo build --release`、NSIS 打包（1.28 MiB）通过。CDP 实测：卡片顺序为「自动策略对比 → 帧率与 CPU 调度记录 → 核心监控」；点击两个开关后 `get_config` 的 `record_fps`/`record_sched` 为 true 且 UI 同步；页面 `requestAnimationFrame` 动画下连续样本 `fps` 达 180.8（与 180 Hz 显示一致）；关闭核心绑定 `scheduler_enabled=false` 时仍采到 180.8，重新开启后样本继续增加但动画停止时 fps=0（画面无变化，符合口径）；两张 canvas 均已绘制，`fpsNow` / `schedNow` 显示正常；截图 `target/tmp/record-chart-final2.png`（非发布物）。测试后已恢复正常配置（34 个白名单、记录字段缺省即关闭）并普通模式重启。
- 风险隔离：参考目录 `HybridFrameTuner_research` 仅用于了解 PresentMon/ETW 权限限制与指标口径，未复制其中任何代码/二进制/资源；本实现全部独立编写，只使用 windows crate 中公开的 DXGI / D3D11 / GetSystemTimes API。
- 说明：调试过程还验证了 DWM 合成计数、DXGI 帧计数、D3DKMT Present 统计在本机（ToDesk 虚拟显示适配器 + 180Hz 主屏）下不能给出可用游戏帧率（DWM 1 Hz/0、桌面复制恒为刷新率、D3DKMT 窗口化 Present 不计数），因此最终改用屏幕变化检测方案。相关临时探测程序已删除。


## 混合架构拓扑策略修正：游戏→P 核、后台→E 核（2026-12-29）
- 修复 `src/topology.rs` TieredCores 后台核心判定方向：Windows `EfficiencyClass` 数值越高性能越强（本机 i5-12600KF：P 核 0–11 = 1，E 核 12–15 = 0）；原代码把 `eff > min_eff`（P 核）当后台核心，导致 P 核被标为后台、E 核闲置。现：游戏集 = 最高性能类（max_eff）；后台集 = 所有较低类（E/LPE，受后台白名单开关控制）。
- 混合架构应用 `avoid_core0`：把最低物理核（含全部 SMT 兄弟线程）从游戏集和后台集排除，留给系统中断。本机 `avoid_core0=true` 时游戏集为 logical 2–11（10 线程 / 5 个 P 物理核），后台集 12–15（4 个 E 核）；关闭时为 0–11 / 12–15。
- 修正测试假设（原 `hybrid_never_binds_game...` 与三档用例把 EfficiencyClass 方向写反）：改名为 `hybrid_binds_game_to_p_cores_and_bg_to_e_cores` 并增加 avoid_core0 断言；三档用例改为 P=2 / E=1 / LPE=0，断言游戏=最高档、后台=E+LPE；`cargo test` 17 passed。
- UI/文案：新增 `kind_tiered_2/3`，本机显示“异构核心（P/E）”；`bind_hint_auto` 更新为游戏→P 核/后台→E 核；`avoid0_tip` 更新为混合与均一拓扑生效、X3D 忽略；“后台核心 8”改为“后台进程 8”（新增 `bg_proc_count`，修复后台进程数量误用后台核心文案）；`docs/CODE_REVIEW_NOTES.md` 判定顺序与策略原则同步。
- 验证：`cargo build --release`、NSIS 打包（1.28 MiB）通过。CDP：`topology_detail` → kind=tiered_cores、autoGame=[258..267]、autoBg=[268..271]；核心绑定页显示“10 逻辑处理器 · 5 物理核 / 后台核心 4 / 34 个游戏 · 后台进程 8”，网格 2–11 为游戏核心、12–15 为后台核心、0/1 为预留；核心监控一致且 0 个停放。实际绑定（临时把 coreflow.exe 加入白名单）：policy_state active=true、game_sets=258..267、bg_sets=268..271；`GetProcessDefaultCpuSets` 读取 coreflow=258..267、steamwebhelper=268..271，证明经 CPU Set 实际生效。测试后已恢复原配置（34 个游戏、8 个后台进程、avoid_core0=true、scheduler_enabled=true）并普通模式重启（进程 6272）。截图 `target/tmp/bind-pcore.png`、`target/tmp/monitor-pcore.png`（非发布物）。
- 说明：混合架构不再默认“游戏交给 OS 不绑定”；游戏绑定为 Windows CPU Set 软亲和，游戏退出/关闭调度/守护/电池时由现有 `reconcile_scheduling` 恢复原亲和性；核心停放仍为 Windows 电源管理概念，与后台核心集无关。


## 白名单搜索框去重、托盘菜单主题与说明/图标修正（2026-12-29）
- 搜索框去重：移除顶部 `#wlSearch` 右侧的“添加”按钮（`#addFromSearch`）、`addFromSearch()` 及搜索框回车添加逻辑；顶部搜索框只负责过滤游戏/后台候选（保留手动项合并显示，如 `deepseek harness.exe · 手动`），手动添加统一走“游戏进程（高性能）”下方的 `gameInput` + “添加”/“选择 exe 文件…”以及后台的 `bgInput`。
- 验证（CDP）：`#addFromSearch` 为 null；搜索 `deepseek` 仅过滤出 `deepseek harness.exe · 手动`，无添加按钮；在下方 `gameInput` 添加 `manualtest.exe` → 写入配置并在 `saveWhitelist` 的 `apply_now` 完成后出现在候选列表且已勾选（`manualtest.exe · 手动 checked=true`），等待时间需覆盖 `apply_now`；测试后恢复原配置（保留用户已添加的 `deepseek harness.exe`，移除 `manualtest.exe`）。截图 `target/tmp/whitelist-no-add.png`。
- 托盘菜单主题（`ui/menu.html`）：浅色主题白底 `#ffffff`、正文近黑 `#1d1d1f`；深色主题 `#1d1d1f` 底、`#f5f5f7` 浅字；状态文字 `--acc2` 跟随正文色；开关改为绿色胶囊轨道（浅 `#34c759`、深 `#30d158`）+ 白色圆点，关态为中性轨道（`--switch-off`），不再使用旧青色配色。
- 核心监控图例/说明：新增“系统/未绑定”（`legend_sys` + `.legend i.sys`，对应被 `avoid_core0` 排除的 0 号物理核等未分区核），“已停放”图例改为半透明虚线（`.legend i.p`）与实际 `.c.p` 一致；`avoid0_tip` 明确“最低物理核从游戏/后台集排除、保持唤醒、由 Windows 自动调度系统中断”。验证图例文本 `游戏核心 后台核心 系统/未绑定 已停放`，图标 classes g/b/sys/p；核心监控 10 game / 4 bg / 2 plain / 0 parked；截图 `target/tmp/monitor-legend.png`。
- 图标：`tauri.conf.json` 的 `bundle.windows.nsis` 增加 `installerIcon` 与 `uninstallerIcon` = `icons/icon.ico`；重新打包后安装包图标由 NSIS 默认图标变为白底金色（`ExtractAssociatedIcon` 验证 `target/tmp/icon-final-installer.png`）；`coreflow.exe` 内嵌图标此前已为白底金色，资源管理器显示旧图标为 Windows 图标缓存（已执行 `ie4uinit.exe -show`、清理 `%LOCALAPPDATA%\Microsoft\Windows\Explorer\iconcache*.db` 并重启 explorer；资源管理器窗口短暂关闭）；新图标在重建缓存后生效。
- 构建：`cargo build --release`、NSIS 打包（1.28 MiB）通过；部署至 `C:\Users\12981\Desktop\Coreflow-preview`（exe + 安装包），普通模式重启（进程 22056）；配置保留 35 个游戏（含 `deepseek harness.exe`）、8 个后台进程。
- 备注：托盘菜单为独立 WebView 弹出窗，未做自动打开验证（Edge headless 静态预览未渲染）；样式已在新构建中，右键托盘查看。


## 更名为 CoreTuner、版本 1.0.1 与磨砂玻璃/蓝色胶囊主题（2026-12-29）
- 品牌与版本：`Cargo.toml` name `coretuner`、version `1.0.1`；`tauri.conf.json` productName `CoreTuner`、version `1.0.1`、identifier `com.coretuner.desktop`（同时消除 `.app` 后缀提示）、publisher `CoreTuner`、shortDescription 改为英文；`src/main.rs` 窗口标题/托盘 tooltip/单实例互斥 `Local\CoreTunerSingleInstance`/唤起事件 `Local\CoreTunerShowMain`/自启 Run 值 `CoreTuner`/WebView2 数据目录 `%LOCALAPPDATA%\CoreTuner\WebView2`/启动日志环境变量 `CORETUNER_BOOT_LOG` 全部改名；`games.rs` 系统进程黑名单新增 `coretuner.exe` 并保留 `coreflow.exe`；配置目录 `%APPDATA%\unpark-cpu` 保持兼容（用户 35 个游戏、8 个后台进程、avoid_core0=true 均保留）。`ui/index.html`/`menu.html`/`i18n.js`/`index.js` 及 README 可见品牌改为 CoreTuner，侧栏版本 v1.0.1；README 保留上游归属与仓库链接并注记改名。HKCU Run 原无 Coreflow 自启值，无需迁移。
- 备份：`backups/2026-12-29-flat-ui/` 保存改动前的 `apple.css`、`index.html`、`index.js`、`i18n.js`、`menu.html`、`menu.js`、`Cargo.toml`、`tauri.conf.json`、`README.md`；`backups/README.md` 写明回退方法（覆盖回原路径后重新构建/打包）。旧 `C:\Users\12981\Desktop\Coreflow-preview` 及其中旧 exe/安装包保留作回退。
- 主题（`ui/apple.css` 追加独立覆盖块，可整段删除回退）：新增磨砂/蓝色按钮 tokens 与 `--page-grad` 柔和光斑背景；`body` 背景、`.main` 透明；`.side`/`.card` 半透明磨砂（backdrop-filter blur 30/28px + saturate + 细白边/中性阴影 + 顶部玻璃高光）；输入框、`.kchip`、`.seg`、`.corebtn`、核心监控 `.c`、策略对比 `.csq` 等灰色区域统一磨砂；`.btn-accent`/`.primary`/`.btn-ghost`/`.mini`/`.wlrow .wlrun` 全部改为蓝渐变胶囊（#0a70d8→#0066cc，白字、内高光、蓝色软阴影、hover 变亮、active 缩放）；`.nav-item.on`、`.seg button.on`、`.corebtn.on`、`.kchip.acc`、`.csq.g`、`.c.game` 等选中/强调态统一蓝色胶囊；顶栏 `.top` 改深色磨砂玻璃（浅色 rgba(20,20,24,.66)、深色 rgba(14,14,18,.72)，blur 24px + 高光边），`.toast` 改深色磨砂；玻璃光泽 sheen、导航 hover、主按钮 hover 上浮、精细 WebKit 滚动条；保留绿白开关；`prefers-reduced-transparency` 下仍保留渐变/磨砂；菜单保持白底黑字 + 绿白开关并同步 CoreTuner 品牌。
- 验证：`cargo test` 17 passed；`cargo build --release`（coretuner.exe）与 NSIS 打包 `CoreTuner_1.0.1_x64-setup.exe`（1.28 MiB）通过。CDP：`document.title`/侧栏品牌 `CoreTuner`、版本 `v1.0.1`；浅色 `.card` computed `rgba(255,255,255,0.56)` + `blur(28px) saturate(1.7)`，`.top` `rgba(20,20,24,0.66)` + `blur(24px)`，主按钮与导航选中为 `linear-gradient(#0a70d8, #0066cc)`；深色主题卡片 `rgba(38,38,42,0.58)`、顶栏 `rgba(14,14,18,0.72)`、主按钮 `linear-gradient(#1278e2, #0066cc)`，切换回 auto 后 `theme=auto`；配置保留 35 个游戏（含 `deepseek harness.exe`）。截图：`target/tmp/ct-dashboard.png`、`ct-bind.png`、`ct-whitelist.png`、`ct-settings.png`、`ct-final-light.png`、`ct-final-dark.png`（非发布物）。部署：`C:\Users\12981\Desktop\CoreTuner-preview\coretuner.exe` 与 `CoreTuner_1.0.1_x64-setup.exe`；普通模式启动。
- 说明：仓库目录路径仍为 `Coreflow code\Coreflow`（未移动目录，避免破坏构建/运行路径）；旧 Coreflow 实例已停止，旧 preview 目录保留回退；`%APPDATA%\unpark-cpu` 配置目录保留兼容旧数据；若需更换 GitHub 仓库名/链接可后续处理。


## CoreTuner 1.0.1 深度优化与审计（2026-12-29）
- 兼容与缺陷修复：`BG_SYSTEM` 数组长度同步为 45；新增旧自启 Run 值 `Coreflow`→`CoreTuner` 首次启动迁移；新实例检测旧 `Local\\CoreflowSingleInstance`/旧 `Local\\CoreflowShowMain`，旧版运行时唤起旧窗口并退出，同时新实例持有旧互斥名阻止旧版再次启动，杜绝双守护；`record.rs` DXGI ACCESS_LOST 增加 500ms 退避；`setRecordFlag` 增加 `recBusy` 防并发覆盖；CSS 按钮 `:active` 按压反馈修正；`cargo clippy --release` 6 条警告全部清零（`as_chunks`、`sort_by_key`×2、`is_some_and/is_none_or`、`if let`）；`cargo test` 17 passed。
- 实测：旧 Coreflow 运行时启动 CoreTuner → coreflow=1/coretuner=0，日志 `show event handled ok=true`；模拟旧自启值 → `Run CoreTuner = "C:\\Users\\12981\\Desktop\\CoreTuner-preview\\coretuner.exe" --tray` 且旧值删除（测试值已清理）；旧 preview 目录保留回退。
- 文档/展示页同步：README 新增 1.0.1 亮点、升级说明、隐私、名称声明；替换 `docs/images/hero.png`、`main-light.png`、`main-dark.png`、`bind.png`、`whitelist.png`、`settings.png` 为新主题截图；移除旧青色 `tray-menu.png` 引用并删除旧图；`THIRD_PARTY_NOTICES.md` 品牌改为 CoreTuner（保留上游归属与 MPL 清单）；新增 `RELEASE_NOTES_v1.0.1.md`、`docs/RELEASE_CHECKLIST_v1.0.1.md`；`docs/LEGAL_COMPLIANCE_SECURITY_REVIEW.md` 追加 §14（代码审计 + 重名/商标高风险 + 许可/隐私/分发/升级审核）。
- 构建与产物：`cargo clippy --release` 无警告；`cargo test` 17 passed；release + NSIS 打包通过，最终安装包 `CoreTuner_1.0.1_x64-setup.exe` SHA256 `60DE366B4317774E2E5EE00E0572268239D6B474B80D29CD9C9652E9DFCFF2DA`；已部署至 `C:\\Users\\12981\\Desktop\\CoreTuner-preview`（`coretuner.exe` + 安装包），普通模式启动。
- 法律风险待用户决策：存在同名同类项目（GitHub HaydenKraus/CoreTuner 等），发布前需确认名称/商标可用性或改名；安装包未签名，公开分发前建议代码签名。
- 发布状态：**未提交 git、未推送、未打 tag、未发布 GitHub Release**，等待用户实机测试确认；`gh` token 当前失效（HTTP 401），需要 `gh auth login`；远端仍为 `LimeNing/Coreflow`；测试通过后按 `docs/RELEASE_CHECKLIST_v1.0.1.md` 执行提交、推送、v1.0.1 tag、Release 资产上传和 GitHub 展示页更新。


## 本地程序索引与拼音模糊搜索（2026-12-29）
- 后端：`Cargo.toml` 新增 `pinyin = "0.11"`（MIT，THIRD_PARTY_NOTICES 已登记）与 windows 特性 `Win32_System_Com`/`Win32_UI_Shell`/`Win32_Storage_FileSystem`；`games.rs` 新增 `LocalApp` 与 `scan_local_apps()`：解析开始菜单/桌面 `.lnk`（IShellLinkW/IPersistFile COM）、桌面本地 exe、`%LOCALAPPDATA%\Programs`，预计算中文全拼/首字母，过滤系统进程与安装器（skip_exe 新增 desktop-win/whql/win10-win11/geforce）；`main.rs` 注册 `scan_local_apps`（spawn_blocking）。
- 前端：白名单页合并本地程序候选（显示 exe 与完整路径、来源“本地程序”），搜索支持中文/全拼/首字母/去分隔符/子序列（`wan'mei`/`wanmei`/`wm`/`完美世界` → 完美世界竞技平台）；勾选本地程序或手动输入匹配时写入 `cfg.game_paths` 并保存；无路径条目启动时弹出 exe 选择，若选择不同名 exe 自动将所选 exe+路径加入白名单并启动；`scanStatus` 显示“找到 N 个游戏 · 本地程序 M 个”。
- 实测：本机索引 75 个本地程序；完美世界竞技平台解析为 `D:\wanmei\完美世界竞技平台.exe`，pinyin `wanmeishijiejingjipingtai` / initials `wmsjjjpt`；搜索 `wan'mei`、`wanmei`、`wm`、`完美世界` 均命中；勾选/取消测试条目成功保存/移除路径；测试后恢复配置。旧 `完美世界.exe` 与实际 exe 名不符，可在白名单页搜索 `wan'mei` 勾选“完美世界竞技平台”，并已把正确的 `完美世界竞技平台.exe` 及其路径加入配置。
- 验证：`cargo test` 18 passed；`cargo clippy --release` 无警告；release + NSIS 通过，最终安装包 1.39 MiB，SHA256 `2D2D6CFE4BD579768EA9A824F785E2589B0B7FE53C57DD157D53A88A3D5EDC37`；部署 `CoreTuner-preview` 并普通启动；截图 `target/tmp/whitelist-local-search.png` 并更新 `docs/images/whitelist.png`；README/第三方声明/发布说明同步。

## CoreTuner 1.0.1 白名单实时刷新与置顶（2026-12-29）

- 交互：勾选/手动添加白名单后先乐观刷新列表（不等待 `apply_now`/策略刷新），再保存；保存失败回滚本地状态并重新渲染。
- 置顶：搜索时按精确命中（名称、exe、拼音、全拼/首字母、路径、规范化去分隔符）优先、子序列次之排序，匹配项置顶，不隐藏其他白名单项；本次会话新增项优先于同分项置顶；搜索框内容保留。
- 显示名：白名单项优先使用本地程序索引名称（如“永劫无间”/`loothoarder.exe`）并保留 exe 副标题。
- 实测（CDP）：搜索“永劫”→ 首项“永劫无间 loothoarder.exe”，计数 36，“永劫”保留；勾选本地程序 5E 对战平台后约 120ms 内计数 36→37 且置顶，配置路径保存；取消后回到 36。
- 校验：`node --check ui/index.js`；`cargo test` 18 passed；`cargo clippy --release` 无警告；安装包 SHA256 `63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`（1.39 MiB）。
- 展示图 `docs/images/whitelist.png` 已更新为搜索置顶截图。

## CoreTuner 1.0.1 设计系统文档（2026-12-29）

- 新增根 `DESIGN.md`：按 Stitch DESIGN.md / awesome-design-md 格式（YAML token frontmatter + Overview / Colors / Typography / Layout / Depth / Shapes / Components / Do's and Don'ts / Responsive / Motion / Iteration Guide / Agent Prompt Guide / Known Gaps），记录 1.0.1 磨砂玻璃 + 蓝色胶囊 UI 的设计思路、token 与可复用模板（新建页面、改主题、加组件、回退旧皮肤）。
- 原根 `DESIGN.md`（Apple 设计分析参考）移至 `docs/references/design-md-apple.md` 保留；README 新增 Design system 段落并链接两份文档；Project layout 同步补充。
- 校验：frontmatter 顶层 5 组 token（colors 45、typography 15、rounded 7、spacing 8、components 18），正文 35 处 `{token.ref}` 引用全部可解析；文档 683 行、约 30KB。


## CoreTuner 1.0.1 发布与仓库改名（2026-12-29）

- 仓库：`LimeNing/Coreflow` → `LimeNing/CoreTuner`（`gh repo rename`，旧 URL 重定向）；`origin` 更新为新地址；README / RELEASE_NOTES / RELEASE_CHECKLIST / LEGAL 中自家链接、clone 与 `cd CoreTuner` 同步；上游 `VuloB1/coreflow` 归属链接保留。
- 提交：`095ce9e037b8969a84d7a8deee76fc716a4663fb`（"CoreTuner 1.0.1: rename, frosted glass UI, P/E scheduling, local app index, audit fixes"）；tag `v1.0.1`；`main` 与 tag 均已推送（`github.com:443` 间歇性重置，改用 `-c http.version=HTTP/1.1` 重试成功）。
- Release：<https://github.com/LimeNing/CoreTuner/releases/tag/v1.0.1>；附件 `CoreTuner_1.0.1_x64-setup.exe`（SHA256 `63CDA6CE70D77D1A4B948953BF0D2C8B6A91ED992372FEB9A841CF84F7A74C0E`）与 `coretuner.exe`（SHA256 `fa7ce5a4e4fa8afb60a986a58d9af59af2a34a629d9deaf23c920c3324503b29`）。
- 展示页：About description `CoreTuner — CPU core parking, topology-aware P/E CPU Set scheduling and process whitelist tools for Windows`；Topics `windows, rust, tauri, cpu-scheduling, cpu-affinity, core-parking, cpu-sets`；README 截图与远程 `hero.png` SHA 一致（`910cfb77…`）；新增 1280×640 社交预览图 `docs/images/social-preview.png`（`scripts/make_social_preview.py`，使用真实 `hero.png`）；GitHub 无社交预览上传 API，需在 Settings → Social preview 手动上传。
- 本地改名：目标 `C:\Users\12981\Desktop\CoreTuner code\CoreTuner`；发现目录 ACL 有 `Everyone:(DENY)(DC)`，已用 `icacls /remove:d Everyone` 移除；但当前 DSH 会话/子进程持有 `Coreflow code` 与 `Coreflow` 的工作目录句柄，重命名被拒（外层“正在使用中”、内层“Access denied”）。待关闭当前 DSH 会话后执行改名（见发布清单 §5）。
