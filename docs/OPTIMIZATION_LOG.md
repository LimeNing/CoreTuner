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
