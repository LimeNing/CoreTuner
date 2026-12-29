---
version: alpha
name: CoreTuner-design-analysis
description: A calm, dense Windows performance utility whose chrome is frosted glass and whose every action is a single blue pill. Built on an Apple-derived type/layout skeleton (SF-style type ramp, 4–24px spacing, 18px utility cards, one Action Blue), CoreTuner 1.0.1 adds translucent white/grey glass surfaces over a soft aurora canvas, a dark frosted title bar, gradient blue capsule buttons, and a green iOS-style switch for every "on" state. UI chrome recedes; per-core data and whitelist state are the protagonists.

colors:
  # Base palette (Apple-derived skeleton, light theme)
  primary: "#0066cc"
  primary-focus: "#0071e3"
  primary-on-dark: "#2997ff"
  ink: "#1d1d1f"
  body: "#1d1d1f"
  body-on-dark: "#ffffff"
  body-muted: "#cccccc"
  ink-muted-80: "#333333"
  ink-muted-48: "#6e6e73"
  divider-soft: "rgba(60, 60, 67, 0.16)"
  hairline: "#e0e0e0"
  canvas: "#ffffff"
  canvas-parchment: "#f5f5f7"
  surface-pearl: "#fafafc"
  surface-tile-1: "#272729"
  surface-tile-2: "#2a2a2c"
  surface-tile-3: "#252527"
  surface-black: "#000000"
  surface-chip-translucent: "#d2d2d7"
  on-primary: "#ffffff"
  on-dark: "#ffffff"
  # 1.0.1 frosted surfaces — light
  frost-bg-light: "rgba(255, 255, 255, 0.56)"
  frost-bg-strong-light: "rgba(255, 255, 255, 0.78)"
  frost-tint-light: "rgba(236, 237, 241, 0.58)"
  frost-tint-hover-light: "rgba(226, 228, 234, 0.74)"
  frost-border-light: "rgba(255, 255, 255, 0.74)"
  # 1.0.1 frosted surfaces — dark
  frost-bg-dark: "rgba(38, 38, 42, 0.58)"
  frost-bg-strong-dark: "rgba(48, 48, 53, 0.78)"
  frost-tint-dark: "rgba(48, 48, 53, 0.58)"
  frost-tint-hover-dark: "rgba(58, 58, 64, 0.74)"
  frost-border-dark: "rgba(255, 255, 255, 0.14)"
  # Page canvases (aurora gradient bases)
  page-canvas-light: "#eef1f6"
  page-canvas-dark: "#101013"
  # Blue capsule action
  blue-btn-top: "#0a70d8"
  blue-btn-bottom: "#0066cc"
  blue-btn-hover-top: "#1278e2"
  blue-btn-hover-bottom: "#006fd6"
  blue-btn-hover-dark-bottom: "#0071e3"
  # Window chrome
  topbar-light: "rgba(20, 20, 24, 0.66)"
  topbar-dark: "rgba(14, 14, 18, 0.72)"
  toast: "rgba(24, 24, 28, 0.72)"
  # Status
  switch-on-light: "#34c759"
  switch-on-dark: "#30d158"
  error-light: "#c92a2a"
  error-dark: "#ff6b62"

typography:
  page-title:
    fontFamily: "SF Pro Display, system-ui, -apple-system, sans-serif"
    fontSize: 34px
    fontWeight: 600
    lineHeight: 1.10
    letterSpacing: -0.374px
  page-title-compact:
    fontFamily: "SF Pro Display, system-ui, -apple-system, sans-serif"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 1.14
    letterSpacing: -0.374px
  brand:
    fontFamily: "SF Pro Display, system-ui, -apple-system, sans-serif"
    fontSize: 17px
    fontWeight: 600
    lineHeight: 1.24
    letterSpacing: -0.374px
  state:
    fontFamily: "SF Pro Display, system-ui, -apple-system, sans-serif"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 1.14
    letterSpacing: -0.374px
  section-title:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.43
    letterSpacing: -0.224px
  body:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.43
    letterSpacing: -0.224px
  body-strong:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.43
    letterSpacing: -0.224px
  caption:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.33
    letterSpacing: -0.12px
  micro:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 10px
    fontWeight: 400
    lineHeight: 1.2
    letterSpacing: -0.08px
  button-large:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 17px
    fontWeight: 500
    lineHeight: 1.0
    letterSpacing: -0.374px
  button-compact:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 1.29
    letterSpacing: -0.224px
  button-row:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 1.0
    letterSpacing: -0.12px
  nav-item:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.29
    letterSpacing: -0.224px
  nav-item-active:
    fontFamily: "SF Pro Text, system-ui, -apple-system, sans-serif"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.29
    letterSpacing: -0.224px
  tray-menu:
    fontFamily: "Segoe UI Variable, Segoe UI, Microsoft YaHei UI, Yu Gothic UI, Malgun Gothic, system-ui, sans-serif"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.35
    letterSpacing: 0

rounded:
  xs: 5px
  sm: 7px
  md: 11px
  lg: 12px
  card: 18px
  pill: 9999px
  full: 9999px

spacing:
  xxs: 4px
  xs: 8px
  sm: 12px
  md: 16px
  lg: 20px
  xl: 24px
  xxl: 32px
  section: 24px

components:
  app-sidebar:
    backgroundColor: "{colors.frost-bg-light}"
    textColor: "{colors.ink}"
    typography: "{typography.nav-item}"
    rounded: "{rounded.card}"
    width: 220px
    padding: 18px 12px 14px
  app-topbar:
    backgroundColor: "{colors.topbar-light}"
    textColor: "{colors.on-dark}"
    typography: "{typography.caption}"
    height: 44px
  card:
    backgroundColor: "{colors.frost-bg-light}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.card}"
    padding: 24px
  button-primary:
    backgroundColor: "{colors.blue-btn-bottom}"
    textColor: "{colors.on-primary}"
    typography: "{typography.button-large}"
    rounded: "{rounded.pill}"
    padding: 11px 22px
  button-secondary:
    backgroundColor: "{colors.blue-btn-bottom}"
    textColor: "{colors.on-primary}"
    typography: "{typography.button-compact}"
    rounded: "{rounded.pill}"
    padding: 8px 16px
  button-row-launch:
    backgroundColor: "{colors.blue-btn-bottom}"
    textColor: "{colors.on-primary}"
    typography: "{typography.button-row}"
    rounded: "{rounded.pill}"
    padding: 0 18px
    height: 32px
  search-input:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.pill}"
    padding: 11px 20px
    height: 44px
  switch:
    backgroundColor: "{colors.switch-on-light}"
    rounded: "{rounded.pill}"
    width: 51px
    height: 31px
  segmented:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink}"
    typography: "{typography.button-row}"
    rounded: "{rounded.pill}"
  core-monitor:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.md}"
    height: 52px
  core-monitor-selected:
    backgroundColor: "{colors.blue-btn-bottom}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.md}"
  core-button:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    height: 44px
  small-core-block:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink}"
    typography: "{typography.micro}"
    rounded: "{rounded.sm}"
    height: 24px
  chip:
    backgroundColor: "{colors.frost-tint-light}"
    textColor: "{colors.ink-muted-80}"
    typography: "{typography.caption}"
    rounded: "{rounded.pill}"
    padding: 5px 12px
  chip-selected:
    backgroundColor: "{colors.blue-btn-bottom}"
    textColor: "{colors.on-primary}"
    typography: "{typography.caption}"
    rounded: "{rounded.pill}"
    padding: 5px 12px
  whitelist-row:
    backgroundColor: transparent
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    padding: 10px 0
  toast:
    backgroundColor: "{colors.toast}"
    textColor: "{colors.on-dark}"
    typography: "{typography.caption}"
    rounded: "{rounded.pill}"
    padding: 6px 16px
  tray-menu:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.tray-menu}"
    rounded: "{rounded.xs}"
    item-height: 32px
---
<!--
来源与演进：
- 基础语言派生自 awesome-design-md › design-md/apple（MIT，见 docs/references/design-md-apple.md）。
- 1.0.1 的磨砂玻璃 + 蓝色胶囊为 CoreTuner 自有扩展，全部以追加覆盖层写在 ui/apple.css 末尾，
  可整段删除回退；旧主题备份在 backups/2026-12-29-flat-ui/。
- 本文档描述的是「最终生效」的视觉（原 Apple 骨架 + 1.0.1 覆盖层），不是两者叠加前的中间态。
-->

## Overview

CoreTuner 是一个常驻 Windows 托盘的系统性能工具：解绑（unpark）CPU 核心、展示每核频率/占用/停放状态、按进程白名单做核心绑定与 P/E 调度。它每时每刻都在显示**数据**，而不是在讲故事。因此 1.0.1 的界面设计目标不是「更漂亮」，而是让数据在两种主题下都清晰、安静、有触感：

> **系统工具的密度 + 消费级界面的质感。UI 退后，数据与状态成为主角。**

视觉骨架沿用 Apple 官网的克制语言：SF 风格字体层级、14px 正文、单一 Action Blue、18px 圆角工具卡、极少的装饰。在此之上，CoreTuner 1.0.1 加入了自己的「玻璃与胶囊」皮肤：

- **画布**：浅色主题不再是纯白页面，而是 `#eef1f6` 上叠三层柔和径向光斑（左上蓝、右上紫、底部青）；深色主题是 `#101013` 上的暗色光斑。页面不再是「一张白纸」，而是一个有纵深的场景。
- **表面**：卡片与侧栏改为半透明白/灰玻璃（`rgba(255,255,255,.56)` / `rgba(38,38,42,.58)`），配 `backdrop-filter: blur(28–30px) saturate(170–180%)`、1px 白色高光边与柔和中性/黑色阴影；卡片还带一层 135° 对角高光（`--frost-sheen`）。
- **动作**：所有可点击的主要按钮统一为蓝色渐变胶囊（`#0a70d8 → #0066cc`），白字、内高光、蓝色柔光晕；hover 上浮 1px 或提亮，active 缩放到 0.96。按钮语言只有一种：蓝色胶囊。
- **窗口 chrome**：顶栏改为深色磨砂玻璃（浅色主题 `rgba(20,20,24,.66)`，深色主题 `rgba(14,14,18,.72)`，blur 24px），提醒用户顶栏属于系统级 chrome；toast 同样使用深色磨砂胶囊，浮在内容之上。
- **状态**：开启/勾选态永远是绿色 iOS 风格拨动开关（`#34c759` / `#30d158`）；选中/当前项永远是蓝色胶囊。绿色=状态，蓝色=动作/选择，两者永不混用。

**Key Characteristics:**

- 单一交互色 Action Blue（`{colors.primary}` / `{colors.primary-on-dark}`）；所有按钮、选中态、焦点环、核心游戏高亮都来自这一色族的渐变。
- 玻璃而非纯色：卡片、侧栏、输入框、chip、核心块五类表面统一走磨砂 token；标题栏、toast 用深色玻璃与内容区形成层次。
- 双主题对称：浅色是「白玻璃 + 极光」，深色是「烟灰玻璃 + 暗极光」。同一套变量名在两套 `:root` 下重映射，布局与组件不写重复样式。
- 圆角语法：`9999px` 胶囊（按钮、输入框、开关、chip、分段、toast）→ `18px` 卡片 → `11–12px` 核心块/导航 → `7px` 小方块。中间值（13–17px）禁用。
- 触感反馈：所有按钮 active 缩放 0.95–0.97；主按钮 hover 上浮 1px；过渡全部用 `--ease-out` / `--ease-drawer` 与 120–260ms 的短时长。
- 无障碍兜底：`prefers-reduced-motion` 去掉位移动画并只保留颜色变化；`prefers-contrast: more` 加深文本与边框；`prefers-reduced-transparency` 断点已预留（见 Known Gaps）。
- 可回退：1.0.1 皮肤是 `apple.css` 末尾的追加覆盖块，删除该块即可回到 0.1.0 的 Apple 平面语言；页面与脚本备份在 `backups/2026-12-29-flat-ui/`。

### 设计思路（为什么是现在这样）

1. **先有骨架，再有皮肤**：0.1.0 已经用 Apple 的字体、间距、18px 卡片和 Action Blue 搭好了信息结构。1.0.1 没有重排页面，而是只替换「表面」与「动作」两层 token —— 这对用户意味着学习成本为零，对代码意味着改动集中在 CSS 覆盖块，回退成本极低。
2. **玻璃解决「工具感过重」**：旧版白底卡片在浅色下像一张表单，深色下像一块纯色面板。半透明 + 模糊 + 背景光斑让卡片「浮」在场景里，减少视觉压迫；同时用 1px 白色高光边保证卡片边界在任何壁纸/光斑下都清楚。
3. **蓝色胶囊解决「可点性」**：旧版按钮有主/次/描边/幽灵多种形态，视觉上分不清哪个是「做这件事」的按钮。1.0.1 把所有正操作收束为一种蓝色渐变胶囊，次操作也保留为胶囊但降低存在感（由 `.btn-ghost` 映射而来）；用户不需要再学习按钮层级。
4. **深色顶栏固定「窗口身份」**：无论浅色/深色内容，顶栏与 toast 始终是深色磨砂，形成稳定的窗口边界；这也是 macOS 顶栏与 iOS 浮层的既有习惯。
5. **状态色只承担状态**：绿色开关表达「开」，蓝色表达「选/做」，红色只用于错误条与删除 hover。没有第四种语义色，数据图表也只用蓝/绿两色（CPU/核心）。
6. **数据密度优先**：卡片 padding 24px、页面 gap 24px、内容区 padding 24px 32px，保证 1000×680 的默认窗口里一屏能放下仪表盘核心数据；磨砂不牺牲可读性（正文仍为 14px 400，对比度按浅/深分别调过）。
7. **浅色对比度的现实修正**：`--mut` 取 `#6e6e73` 而非 Apple 的 `#7a7a7a`，确保 12px 说明文字在白/纸色/玻璃表面上达到 ≥4.5:1；深色对应 `#cccccc`。

## Colors

> **实际来源**：`ui/apple.css` 顶部变量表 + 文件末尾「CoreTuner 1.0.1」覆盖块。覆盖块只重定义 token，不在组件选择器里写死新颜色（少量窗口 chrome 例外，如 `.top`、`.toast`）。

### Brand & Accent

- **Action Blue**（`{colors.primary}` — #0066cc）：所有可点击元素的基色；浅色主题下的按钮渐变底、选中 chip、焦点环根色。
- **Focus Blue**（`{colors.primary-focus}` — #0071e3）：键盘焦点环与输入框聚焦描边（`outline: 2px solid` / `border-color`）。
- **Sky Link Blue**（`{colors.primary-on-dark}` — #2997ff）：深色主题下的强调文本、深色主题输入焦点、链接与选中态渐变顶色。
- **Button Gradient**：`linear-gradient(180deg, #0a70d8 0%, #0066cc 100%)`（hover 为 `#1278e2 → #006fd6`；深色 hover 顶/底为 `#1b80e8 → #0071e3`）。注意这是**动作表面**的渐变，不是装饰背景。
- **Blue Glow**：`0 5px 14px rgba(0, 102, 204, 0.26)`（深色 0.34）+ 内高光 `inset 0 1px 0 rgba(255,255,255,.28)`。软阴影只给蓝色动作表面，卡片用中性阴影。

### Frosted Surfaces

浅色（`--frost-*`）：

- **Glass Card**（`{colors.frost-bg-light}` — rgba(255,255,255,.56)）：卡片与侧栏基底；`backdrop-filter: blur(28–30px) saturate(170–180%)`。
- **Glass Strong**（`{colors.frost-bg-strong-light}` — rgba(255,255,255,.78)）：输入框聚焦态、需要更不透明的内部表面。
- **Glass Tint**（`{colors.frost-tint-light}` — rgba(236,237,241,.58)）：输入框、chip、分段轨道、核心块、未选中/停放块的底。
- **Glass Tint Hover**（`{colors.frost-tint-hover-light}` — rgba(226,228,234,.74)）：输入框/下拉 hover 填充。
- **Glass Border**（`{colors.frost-border-light}` — rgba(255,255,255,.74)）：玻璃表面的 1px 白色高光边；深色为 `rgba(255,255,255,.14)`。

深色（`--frost-*` 重映射）：

- **Glass Card Dark** — rgba(38,38,42,.58)；**Glass Tint Dark** — rgba(48,48,53,.58)；**Glass Border Dark** — rgba(255,255,255,.14)。
- 画布：浅色 `#eef1f6`，深色 `#101013`，其上叠三层径向光斑（蓝/紫/青，深色下为暗蓝/暗紫/暗青）。光斑刻意低饱和、大半径（900–1100px），只作为氛围，不抢内容。

### Text

- **Ink**（`{colors.ink}` — #1d1d1f）：浅色标题与正文；比纯黑更柔和，避免「印刷感」。
- **Muted**（`{colors.ink-muted-48}` 用于浅色 = #6e6e73；深色 = #cccccc）：说明文字、次级标签、占位符；浅色下保证对比度 ≥4.5:1。
- **Strong Muted**（`#333333`；深色 `#f5f5f7`）：chip 文字、次要强调。
- **On Dark**（`{colors.on-dark}` — #ffffff）：顶栏、选中项、toast、蓝色按钮上的文字。
- **On Blue**：蓝底白字；按下/禁用时由透明度（0.45）而非变色表达。

### Borders & Hairlines

- **Hairline**（`#e0e0e0`；深色 rgba(255,255,255,.16)）：卡片/侧栏原始发丝边；1.0.1 后卡片改用白色高光玻璃边。
- **Divider Soft**（`rgba(60,60,67,.16)`；深色 rgba(84,84,88,.4)）：列表项之间的分隔线。
- **Line**（`rgba(60,60,67,.29)`；深色 rgba(84,84,88,.6)）：控件边框与滚动条。
- **Glass Border**：见上；用于玻璃表面。

### Status

- **Switch On**（`{colors.switch-on-light}` — #34c759；深色 #30d158）：开关开启/勾选态；永不用于按钮。
- **Error**（`{colors.error-light}` — #c92a2a；深色 #ff6b62）：错误条边框/文字、删除 hover。
- **Neutral Switch Off**（`#e9e9eb`；深色 `#39393d`）：开关关闭态轨道。
- 数据图表：CPU = Action Blue，核心 = Switch On 绿；其余为填充中性色。

### Theme Mapping

| Token 语义 | 浅色 | 深色 |
|---|---|---|
| 页面画布 | `#eef1f6` + 蓝/紫/青极光 | `#101013` + 暗极光 |
| 卡片/侧栏 | `rgba(255,255,255,.56)` | `rgba(38,38,42,.58)` |
| 玻璃高光边 | `rgba(255,255,255,.74)` | `rgba(255,255,255,.14)` |
| 输入/芯片/核心块底 | `rgba(236,237,241,.58)` | `rgba(48,48,53,.58)` |
| 正文 | `#1d1d1f` | `#ffffff` |
| 次级文字 | `#6e6e73` | `#cccccc` |
| 交互蓝 | `#0066cc`（深色强调 `#2997ff`） | `#2997ff`（按钮填充仍用渐变） |
| 顶栏 | `rgba(20,20,24,.66)` | `rgba(14,14,18,.72)` |
| toast | `rgba(24,24,28,.72)` | 同左 |
| 开启/勾选 | `#34c759` | `#30d158` |
| 错误 | `#c92a2a` | `#ff6b62` |

## Typography

### Font Family

- **Display / 标题**：`SF Pro Display, system-ui, -apple-system, sans-serif` —— 用于页面大标题（34px/600）、品牌名（17px/600）、状态主文案（28px/600）、分区标题（21px/600）。
- **Body / UI**：`SF Pro Text, -apple-system, BlinkMacSystemFont, system-ui, "Segoe UI", "PingFang SC", "Microsoft YaHei UI", sans-serif` —— 用于正文、按钮、表单、说明文字。中文回退明确指定 `PingFang SC` / `Microsoft YaHei UI`，日/韩同理由系统字体兜底。
- **托盘菜单**：`Segoe UI Variable, Segoe UI, Microsoft YaHei UI, Yu Gothic UI, Malgun Gothic, system-ui, sans-serif` —— 菜单是原生感浮层，不用 SF 栈。
- **数字**：核心频率/占用用等宽语义（`tabular-nums` 由浏览器的数字字体默认提供）与 10–14px 小字号；图表数值不设置装饰性字距。

### Hierarchy

| Token | Size | Weight | Line Height | Letter Spacing | Use |
|---|---|---|---|---|---|
| `{typography.page-title}` | 34px | 600 | 1.10 | -0.374px | 页面标题（白名单/绑定/设置页顶部） |
| `{typography.page-title-compact}` | 28px | 600 | 1.14 | -0.374px | ≤900px 时页面标题降级 |
| `{typography.state}` | 28px | 600 | 1.14 | -0.374px | 仪表盘「已解绑/已停放」主状态 |
| `{typography.brand}` | 17px | 600 | 1.24 | -0.374px | 侧栏 CoreTuner 品牌名 |
| `{typography.section-title}` | 14px | 600 | 1.43 | -0.224px | 卡片标题（`.ch`）与行内粗体 |
| `{typography.body}` | 14px | 400 | 1.43 | -0.224px | 默认正文、表单、列表 |
| `{typography.body-strong}` | 14px | 600 | 1.43 | -0.224px | 核心编号、whitelist 名称 |
| `{typography.caption}` | 12px | 400 | 1.33 | -0.12px | 说明、计数、chip、侧栏版本号 |
| `{typography.micro}` | 10px | 400 | 1.2 | -0.08px | 核心频率微标签、小方块数字 |
| `{typography.button-large}` | 17px | 500 | 1.0 | -0.374px | 主胶囊按钮（`.btn-accent`/`.primary`） |
| `{typography.button-compact}` | 14px | 500 | 1.29 | -0.224px | 次级胶囊按钮（`.btn-ghost`/`.mini`） |
| `{typography.button-row}` | 13px | 500 | 1.0 | -0.12px | 白名单行内「启动」胶囊（32px 高） |
| `{typography.nav-item}` | 14px | 400 | 1.29 | -0.224px | 侧栏导航默认 |
| `{typography.nav-item-active}` | 14px | 600 | 1.29 | -0.224px | 侧栏导航选中（白字） |
| `{typography.tray-menu}` | 13px | 400 | 1.35 | 0 | 托盘菜单项 |

### Principles

- **正文 14px，不是 16px。** 这是桌面工具而非阅读页面；14px 让每屏信息量提高约 30%，同时保持 100% 缩放下的可读性。
- **标题用 SF Pro Display、正文用 SF Pro Text；显示字号负字距**（-0.374px），复制 Apple 的「紧凑标题」节奏。12px 以下不再收紧字距（-0.12/-0.08px 是底线）。
- **字重阶梯 400 / 500 / 600 / 700。** 500 只用于蓝色按钮上的白字（让白字在渐变上略厚一点）；正文始终 400；标题 600；强调 600/700。避免 300（小字号会发虚）和滥用 700。
- **辅助文字 12px，微标签 10px。** 它们只承担「说明」与「数据单位」，不承载动作。
- **中文字体回退显式声明**（PingFang SC / Microsoft YaHei UI），避免 Windows 上中英文混排出现衬线或字号跳变。

## Layout

### Spacing System

- **基础单位 4px**，结构间距取 4 的倍数：`4 · 8 · 12 · 16 · 20 · 24 · 32`。
- **内容区**：`padding: 24px 24px 32px`；页面内卡片纵向间距 `24px`（`.page { gap: 24px }`）；双列栅格 `gap: 20px`。
- **卡片内边距**：24px；卡片标题行与内容间距 16px。
- **侧栏**：宽 220px，内边距 `18px 12px 14px`；品牌区 `padding: 2px 8px 20px`；导航项 `min-height: 40px`、`padding: 8px 12px`、项间 2px。
- **行内元素**：列表项 `.opt` 纵向 `padding: 12–13px`；白名单行 `padding: 10px 0`。
- **胶囊按钮**：主按钮 `11px 22px`；次级按钮 `8px 16px`（最小高 34px）；行内启动按钮 `height: 32px; padding: 0 18px`；输入框 `11px 20px`（最小高 44px）；chip `5px 12px`。

### Grid & Container

- **应用外壳**：`display:flex` 全高；侧栏固定 220px + 主列 `flex:1`。主列自上而下：44px 顶栏 → 可滚动内容区。
- **内容网格**：`.grid` 为 2 列等宽（`minmax(0,1fr)`），`gap: 20px`；`.span2` 横跨两列。仪表盘与绑定/白名单页均使用该网格。
- **卡片**：无最大宽度限制，随内容区伸缩；默认窗口 1000×680 下内容区约 780px 宽，双列各约 380px。
- **列表**：候选列表 `.gamelist` 最大高 320px 内部滚动（`overflow-y:auto`），避免页面被长列表撑开；主内容滚动由 `.content` 承担。

### Whitespace Philosophy

间距不是装饰而是**分组**手段。同组选项用 8–12px 贴近，不同组（卡片之间）用 24px 拉开，页面与窗口边缘保留 24px 呼吸。大标题与副标题之间只留 4px，标题区与第一张卡片之间由 24px 卡片间距承担。避免额外的水平分割线——卡片间的玻璃边界与阴影已经提供了分隔。

## Elevation & Depth

| Level | Treatment | Use |
|---|---|---|
| Canvas | 极光渐变 + 半透明玻璃卡片（blur 28–30px） | 页面背景、侧栏、卡片 |
| Inset / flat | 半透明浅灰填充（`--frost-tint`）+ 白色高光边 | 输入框、chip、分段轨道、核心块、核心按钮 |
| Selected | 蓝色渐变 + 蓝色柔光阴影 + 内高光 | 选中导航、选中核心、选中 chip、选中分段、白名单/绑定选中 |
| Elevated chrome | 深色玻璃 + blur 24px | 顶栏（`--topbar-*`） |
| Floating | 深色玻璃胶囊 + blur 20px | toast |

### Shadow philosophy

- **中性阴影**只给玻璃卡片与侧栏：浅色 `0 12px 36px rgba(31,42,68,.10)` + 内高光；深色 `0 14px 40px rgba(0,0,0,.38)` + 内高光。作用是让卡片从光斑背景上浮起，不是做「层级卡片堆叠」。
- **蓝色柔光**只给被选中的蓝色表面：`0 5px 14px rgba(0,102,204,.26)`；它强化「这是一个动作/选择」的信号。
- **不使用投影表达文字层级**；不叠加多重阴影（最多外层 1 + 内高光 1）。
- 开关圆点保留 1px/3px 小阴影，属于控件物理感所需。

### Decorative depth

- **极光画布**：`radial-gradient` 三层光斑（1100×680 蓝、900×640 紫、900×620 青），低饱和度、大半径、`background-attachment: fixed`。深色下换成暗蓝/暗紫/暗青。
- **玻璃光泽**：卡片与侧栏叠 `--frost-sheen`（135° 白色对角高光，浅色 50%→0→16%）；不使用 `background-image` 之外的额外伪元素，减少重绘。
- **模糊预算**：卡片 28px、侧栏 30px、顶栏 24px、toast 20px、输入/核心块 18–20px；同屏模糊层保持在此区间，避免 GPU 过载（数据刷新每 1s 一次）。
- **`prefers-reduced-motion`**：页面切换只淡入；`.c .f`（核心占用填充）关闭过渡；按钮 transition 仅保留透明度/颜色。**`prefers-contrast: more`**：提高文本与边框对比。**`prefers-reduced-transparency`**：仅固定页面背景，玻璃模糊未完全降级——见 Known Gaps。

## Shapes

### Border Radius Scale

| Token | Value | Use |
|---|---|---|
| `{rounded.xs}` | 5px | 托盘菜单项、核心监控小方块原始值（覆盖后为 7px） |
| `{rounded.sm}` | 7px | 核心监控小方块（`.csq`） |
| `{rounded.md}` | 11px | 核心监控块（`.c`）、核心选择按钮（`.corebtn`）、错误条 |
| `{rounded.lg}` | 12px | 导航项（1.0.1 覆盖值） |
| `{rounded.card}` | 18px | 工具卡片、侧栏外缘视觉 |
| `{rounded.pill}` / `{rounded.full}` | 9999px | 所有蓝色按钮、输入框、下拉框、开关、chip、分段控件、toast、滚动条 |

**规则**：按钮/输入/开关/胶囊列表项一律 9999px；卡片 18px；核心块 11–12px；小方块 7px。不要在 13–17px 之间取值（除非新组件明确论证）。

### Micro-geometry

- 开关：51×31px 轨道，27px 圆点，2px 内边距，开启位移 20px；小巧紧凑的 30×16 轨道用于托盘菜单（圆点 10px，位移 14px）。
- 核心监控：52px 高、8px 间隙；每核的实时占用用底部 `scaleY` 填充（`--data-fill`），不使用高度动画，避免布局抖动。
- 核心小方块（绑定页预览）：24px 高、7px 圆角、10px 数字；选中为蓝色渐变。
- 滚动条：9px 宽，圆角 9999px，滑块为 28% 灰（hover 45%），2px 透明边框形成内缩。

## Components

### App Shell — Sidebar / Top Bar

**`app-sidebar`** — 宽 220px，磨砂白/灰玻璃（blur 30px saturate 180%），右侧 1px 玻璃高光边。顶部品牌区：20px 金色菱形 logo + CoreTuner（17px/600）+ 右侧版本号（12px，`v1.0.1`）。导航按钮 3 项（控制台/核心绑定/进程白名单），`min-height:40px`、圆角 12px、未选中透明底 + 墨色文字；选中为**蓝色渐变胶囊**、白字 600、蓝色柔光；图标 17px 线性 stroke；hover 为 12% 灰底（选中项 hover 仍为蓝色提亮）。底部 `.sidefoot` 显示当前策略摘要（12px 次级文字），与导航用发丝线分隔。

**`app-topbar`** — 44px 高，深色磨砂玻璃（浅色主题 `rgba(20,20,24,.66)` + blur 24px；深色主题 `rgba(14,14,18,.72)`），下边 1px 白色 10% 高光，带轻微向下阴影。左侧显示当前页名（12px，白色 85% 不透明度）；右侧 3 个 32×30 圆形图标按钮（设置/最小化/关闭），hover 白色 14% 底，关闭 hover 红色底。按钮图标 13px、1.5 stroke。

### Buttons

**`button-primary`** — 主操作（开始解绑、应用、保存等）。蓝色渐变胶囊：`linear-gradient(180deg,#0a70d8,#0066cc)`，白字，`padding: 11px 22px`，圆角 9999px，字号 17px / 字重 500，蓝色柔光+内高光。hover 渐变提亮并上浮 1px；active `scale(0.96)`；focus-visible 2px `--acc-focus` 外发光；disabled 透明度 0.45 且取消动效。

**`button-secondary`** — 次级胶囊（选择 exe 文件、全部加入、全部移除、启动、刷新等）。与主按钮同一蓝色渐变与圆角，但 `padding: 8px 16px`、14px/500、最小高 34px；视觉存在感略降但仍为蓝色，避免回到 0.1.0 的「白底描边」双语法。hover 同主按钮；active `scale(0.96)`。

**`button-row-launch`** — 白名单行内「启动」。高 32px、圆角 9999px、水平 padding 18px、13px/500、蓝色渐变；同一行右侧还有文字按钮「×」删除（无底、墨色/次级，hover 变红）。两者间距 10px，启动在左、删除在右。

**图标按钮**：24×24 左右的透明按钮，线性图标（1.6–1.7px stroke）；只在顶栏、卡片右上角等 chrome 位置出现。

### Cards

**`card`** — 工具卡：24px 内边距、18px 圆角、玻璃底 + 1px 白色高光边 + 中性阴影 + 对角高光（`--frost-sheen`）+ blur 28px saturate 170%。卡片标题行 `.ch`：左侧 14px/600 标题，右侧 12px 次级计数/状态（如「36 个游戏」「找到 34 个游戏 · 本地程序 75 个」）。卡片内容区使用 2 列网格或列表；卡片之间 24px 间隔。卡片不做 hover 位移（数据型内容保持稳定），只有绑定摘要卡（`#bindSummary`）作为可点击入口有上浮/蓝色描边反馈。

**内嵌卡片/子面板**：绑定页使用同风格的小卡与分段控件；核心监控卡包含图例（12px）+ 核心网格 + 状态统计条（`.statrow` 的 chip）。

### Inputs & Forms

**`search-input`** — 44px 最小高、全胶囊（9999px）、`padding: 11px 20px`、14px，玻璃填充（`--frost-tint` + blur 20px），无可见边框但带内高光；左侧 16px 放大镜图标（较淡）。hover 填充加深；focus 变为更不透明的玻璃、蓝色描边 + 3px 蓝色 18% 光环。搜索框只做筛选/置顶，不承担提交（无按钮）。白名单搜索时，匹配项与新添加项在白名单区置顶，候选区按精确/子序列过滤。

**`select`** — 与搜索框同形（胶囊、44px、玻璃底），最小宽 150px；选项列表使用 `--bg-cell`/`--fg` 保证下拉原生可读。

**表单复选/开关** — 页面内的勾选并非方形 checkbox，而是 iOS 拨动开关（见下），因此「勾选本地程序」实际是切换 51×31 绿色开关。行布局 `.opt`：左文字（名称 600 + 次级说明/路径 12px）+ 右侧开关；行间发丝线分隔。

### Toggles & Segments

**`switch`** — 51×31px 轨道，圆角 9999px；关=浅灰 `#e9e9eb`（深色 `#39393d`），开=绿色 `#34c759`/`#30d158`；27px 白色圆点、2px 内边距、开启位移 20px；轨道 220ms 过渡、圆点 250ms `--ease-drawer`。禁用时 0.5 透明度。托盘菜单使用缩小版 30×16（10px 圆点，位移 14px）。**所有「开/关」语义必须是绿色开关，禁止用蓝色胶囊表示状态。**

**`segmented`** — 胶囊轨道（`--segment-track` 12% 灰 + 1.0.1 玻璃底 + 高光边），内边距 2px、项间 2px；每项 `min-height: 32px`、圆角 9999px、13px；选中项为蓝色渐变胶囊+白字+柔光；hover 仅背景微变；active 缩放 0.95。用于绑定模式选择（自动/自定义/关闭）以及记录开关等分段选项。

### Whitelist

**`whitelist-row`** — 每行：左侧名称（14px/600，本地程序名优先，如「永劫无间」；exe 名作为 12px 次级小字紧随其后，当二者不同时显示）+ 右侧「启动」胶囊与「×」删除；行间发丝线；`padding:10px 0`；不显示 hover 背景。**排序**：搜索时匹配项（精确/子序列）置顶，其余保持可见；本次会话新添加项在同分项中置顶；否则按名称字母序。标题行显示「当前游戏白名单（36 个游戏）」实时计数。

**`chip`** — 胶囊 `padding:5px 12px`、12px、玻璃底 + 高光边；选中/强调 chip（`.kchip.acc`）为蓝色渐变白字 600 + 柔光；用于核心监控统计、后台进程、策略摘要。

**候选列表 `.gamelist`** — 最大高 320px 内部滚动，顶部发丝线；每项 `.opt`：左名称（`.gname` 600）+ 状态/来源说明（12px 次级，如「本地程序」「Steam」）+ 本地程序显示完整路径（11px，单行省略，tooltip 显示全路径）；右侧 51×31 开关（缩放 0.85 对齐行高）。搜索框对候选列表做过滤（精确包含优先、随后子序列），并有「{n} similar」提示。

### Core Monitor

**`core-monitor`** — 网格排列的每核块（`minmax` 自适应列数、8px 间隙）：52px 高、11px 圆角、玻璃 tint 底 + 高光边；底部实时占用填充（`--data-fill` 蓝 16%）；中央 14px/600 编号 + 10px 频率/状态副标签。**选中为游戏核**：蓝色渐变底 + 白字 + 柔光（`.c.game`）；停放核：虚线边框、42% 透明度、填充归零；系统/未绑定：透明边框样式。图例（12px）用 10px 方块：默认蓝、游戏蓝、后台虚线、停放虚线半透明、系统透明。

**`core-button`** — 绑定页核心选择：44px 高、11px 圆角、玻璃 tint 底；选中为蓝色渐变白字 600；后台核选项用虚线边框；active 缩放 0.95。

**`small-core-block`** — 绑定预览小方块：24px 高、7px 圆角、10px 数字；选中蓝色渐变+白字；后台虚线；无标签。

### Toast & Error

**`toast`** — 位于内容区顶部居中（`top:74px`，水平居中），深色磨砂胶囊（`rgba(24,24,28,.72)` + blur 20px），白字 12–14px，`padding:6px 16px`、9999px 圆角、1px 白色 12% 边 + 中性阴影；每次 1.9s 自动消失（纯 CSS 类切换）。用于「已启动：xxx」「已添加：xxx」等即时反馈。

**`error-banner`** — 底部悬浮条：11px 圆角、错误色 1px 边、12×16px 内边距、14px 错误色文字；5 秒后自动隐藏；不使用 alert/弹窗。

### Tray Menu

**`tray-menu`** — 独立 Tauri Webview（`ui/menu.html`）：13px Segoe UI 栈、6px 外边距 + 1px 边线；标题行（金色菱形 18px + CoreTuner + 右侧状态小字），分隔线后 3 个 32px 高菜单项（打开主窗口、暂停/恢复解绑、退出），圆角 5px；hover 背景灰、退出 hover 红底白字；开关为 30×16 绿色胶囊（同主窗口开关的缩小版）。浅色为白底黑字，深色为 `#1d1d1f` 底。

## Do's and Don'ts

### Do

- 用蓝色渐变胶囊表达「可点击/已选中」；用绿色开关表达「开/关」；两者不互换。
- 新组件表面优先复用 `--frost-bg` / `--frost-tint` / `--frost-border` / `--frost-shadow` 这一组 token，而不是写死 rgba。
- 新按钮直接使用 `.btn-accent`（大）或 `.btn-ghost`/`.mini`（小）类；1.0.1 覆盖层会统一为蓝色胶囊，新按钮不需要也不应该再造一套按钮样式。
- 卡片保持 18px 圆角 + 24px 内边距；页面间距 24px、栅格间距 20px。
- 新表单输入使用 `input[type=text]` / `select` 原生选择器，自动获得玻璃胶囊样式与 focus 光环；不要新建 `.my-input` 绕开主题。
- 任何新增颜色先作为语义 token 放进 `:root` 与 `:root[data-theme="dark"]`（及 `prefers-color-scheme` 分支），再在组件里 `var(--token)` 引用。
- 新动画遵循 120–260ms 与 `--ease-out`；按压使用 `scale(0.95–0.97)`；主按钮 hover 可上浮 1px。
- 修改 1.0.1 皮肤时，把改动放到 `apple.css` 末尾的覆盖块，并同步更新本文件与 `docs/OPTIMIZATION_LOG.md`；需要回退时整块删除即可。
- 每加一个界面状态（空/错误/加载），先检查其对比度是否仍满足浅/深主题（正文 ≥4.5:1，次级 ≥4.5:1 已按 `#6e6e73` 校准）。

### Don't

- 不要引入第二个交互蓝/第二套按钮语法（例如白底描边按钮）来「区分层级」——层级由主/次按钮尺寸与位置表达，颜色统一。
- 不要在卡片或按钮上叠加第三层阴影、或给文字加阴影；玻璃卡片的层次来自模糊 + 高光边 + 一层中性阴影。
- 不要在标题、按钮、芯片上使用全大写或超宽字距；CoreTuner 的语感是紧凑（负字距）、克制。
- 不要用绿色表示「可点击」或选中，也不要用蓝色表示「已开启」状态（避免语义冲突）。
- 不要在 13px 以下使用 600+ 字重作为正文；10px 微标签只承载数字/单位。
- 不要在组件中直接写 `#0066cc`、`#fff` 等裸值——除极少数窗口 chrome（顶栏/toast/gradient 定义）外，必须走 token。
- 不要把新弹窗/alert/confirm 引入界面；反馈统一用 toast、行内错误条与状态文案。
- 不要绕开 `ui/i18n.js` 写死可见文案；新文案需同时提供 6 种语言（或明确标注暂缺）。

## Responsive Behavior

### Breakpoints

CoreTuner 是桌面窗口应用，只有两个结构断点（都来自 `@media (max-width:900px)` 及记录图表的同一阈值）：

| Name | Width | Key Changes |
|---|---|---|
| Default | > 900px | 侧栏 220px 展开显示文字；内容网格 2 列；页面标题 34px；记录图表 2 列 |
| Compact | ≤ 900px | 侧栏收为 64px 仅保留图标（品牌文字/版本/导航文字/侧脚隐藏）；网格降为 1 列（`.grid` 1fr，`.span2` 取消跨列）；页面标题 28px；记录图表改为 1 列、记录开关换行 |

默认窗口 1000×680 处于 Default 区间，保证完整信息展示；最小窗口缩到 ≤900px 时优先保留图标与数据，隐藏解释性文字。

### Touch Targets

- 鼠标优先的桌面目标尺寸：主按钮高约 44px；次按钮最小高 34px；行内启动 32px；输入框 44px；开关 51×31（可点击区域由行容器扩展）。
- 侧栏导航最小高 40px、图标 17px；顶栏图标 32×30（桌面精确操作）。
- 核心块 44–52px 由网格单元占据，无需额外命中扩展；核心小方块 24px 属于只读预览，不可点击。
- 托盘菜单项高 32px、开关 30×16——托盘浮层由系统菜单预算约束，按下区域保持整行（`button` 宽 100%）。

### Collapsing Strategy

- 侧栏在 ≤900px 折叠为 64px 图标栏；hover 不展开（保持稳定，避免布局跳动）。
- 双列卡片网格在 ≤900px 变单列；卡片内部的行内操作（启动/删除、按钮组）使用 `flex-wrap` 自然换行。
- 记录图表区在 ≤900px 变单列，标题行换行，开关组 `flex-wrap`。
- 长路径/长程序名在行内单行省略（`text-overflow: ellipsis`），完整值通过 `title` tooltip 提供；不换行撑破卡片。

## Motion

| Token | Value | Use |
|---|---|---|
| `--dur-press` | 120ms | 按钮/可点项按压缩放 |
| `--dur-hover` | 150ms | 背景、描边、颜色过渡 |
| `--dur-page` | 220ms | 页面切换淡入 + 8px 上移（reduced-motion 时仅淡入） |
| `--ease-out` | cubic-bezier(0.23, 1, 0.32, 1) | 弹出、缩放、颜色过渡 |
| `--ease-drawer` | cubic-bezier(0.32, 0.72, 0, 1) | 开关圆点滑动 |

- **按压**：`scale(0.95)`（主/次按钮与核心块）、`scale(0.96–0.97)`（1.0.1 覆盖层统一值）；按下时不改变颜色（避免「按下去变暗」与 hover 提亮冲突）。
- **数据刷新**：核心占用条用 `transform: scaleY()` 260ms `--ease-out`；每 1s 轮询，不做数字滚动动画。
- **开关**：轨道 220ms 背景过渡 + 圆点 250ms 位移；开启/关闭即时反映状态，但可被打断（transition 不阻塞点击）。
- **reduced-motion**：页面仅淡入（无位移），开关/按钮/导航 transition 只保留颜色与透明度，`transform:none !important`，核心填充 0s。

## Iteration Guide

1. **先改 token，再改组件。** 新颜色/圆角/间距先进 `:root`（浅）与 `:root[data-theme="dark"]` + `@media (prefers-color-scheme: dark)`（深）三处；组件只用 `var()`。三处变量名必须一致。
2. **1.0.1 皮肤是覆盖层。** 任何新视觉优先追加在 `apple.css` 末尾、以 `/* CoreTuner 1.0.1 — ... */` 注释分块；不要修改前面 Apple 骨架的规则（除非修 bug），这样删除覆盖块即可整体回退到 0.1.0 语言。
3. **新组件接入顺序**：`index.html` 结构 → `apple.css` 用现有类/token 拼装 → 如需新样式写覆盖块 → 同步 `i18n.js` 六语言文案 → 在 `docs/OPTIMIZATION_LOG.md` 追加「版本/涉及文件/优化点/检测结果」。
4. **改完必查**：浅色与深色各截一张真实截图（`docs/images/main-light.png` / `main-dark.png` 同规格 1000×680）；检查主按钮、玻璃卡片、顶栏、绿色开关、蓝色选中态；用 CDP 或人工验证 `prefers-reduced-motion`（可临时强制）。
5. **不要引入新的颜色语义**；如果确实需要（例如 warning），先扩展 token 表与本文件的 Status 小节，再动代码。
6. **一次只改一个组件族**（如「只调白名单行」），改完立刻看浅/深两态与长文本/空列表/长路径（见 Known Gaps 里的数据边界）。
7. **与功能联动**：白名单/核心绑定/设置的交互变更必须与视觉变更同批提交并同批更新本文件，避免文档与真实界面分叉。
8. **回退预案**：若覆盖块导致可读性或性能问题，删除 `apple.css` 中 1.0.1 覆盖块（从 `/* ===== CoreTuner 1.0.1 — frosted grey surfaces ...` 到文件末尾），或使用 `backups/2026-12-29-flat-ui/` 中的整文件备份覆盖后重新构建。

## Agent Prompt Guide

> 把本文件放到项目根，然后对 AI agent 说：「按 DESIGN.md 实现/修改 CoreTuner 的 UI，不要引入新的颜色或按钮语法。」以下是可直接复用的提示词模板。

### 模板 A — 新建一个页面

> 在 CoreTuner 中新增「<页面名>」页面。遵循 `DESIGN.md`：复用 `.page` + `.pagehead`（h1 34px/600 + `.pagesub` 12–14px 次级）+ `.card`（18px 圆角、24px 内边距、磨砂玻璃）布局；主操作使用 `.btn-accent`（蓝色胶囊），次要操作使用 `.btn-ghost`/`.mini`；状态开关使用现有 `.sw`/`input[type=checkbox]`（绿色）；表单输入使用 `input[type=text]`/`select` 原生选择器自动获得玻璃胶囊；所有文案进 `i18n.js` 六语言；不要新增颜色 token、不要新增弹窗。改动后更新 `docs/OPTIMIZATION_LOG.md` 并在浅/深主题下各截图验证。

### 模板 B — 调整视觉主题

> 调整 CoreTuner 的 <表面/按钮/间距/圆角>。保持语义不变：蓝色=动作/选中，绿色=开/关，红色=错误；只在 `ui/apple.css` 顶部的 token 表与末尾 1.0.1 覆盖块内改动；不得修改 Apple 骨架段。改后运行 `node --check ui/index.js`、`cargo test`，并做浅/深色截图对比；记录到 `docs/OPTIMIZATION_LOG.md`。

### 模板 C — 新增一个组件

> 为 CoreTuner 增加「<组件名>」。先判断它属于哪一类表面（Card / Tint / Selected / Chrome / Floating），复用对应的 `--frost-*`/`--blue-btn`/`--topbar-*` token；圆角只从 `9999px / 18px / 11–12px / 7px` 中选；按钮复用 `.btn-accent`/`.btn-ghost`/`.mini`；状态用 `.sw`；不要在组件里写死 hex；在 `DESIGN.md` 的 Components 与 frontmatter 的 `components:` 中补充条目；给出长文本与空状态验证结果。

### 模板 D — 快速 token 参考

```
--page-grad                  极光画布（浅/深各一套）
--frost-bg / --frost-tint    玻璃表面（浅色白、深色烟灰，自动随主题）
--frost-border               玻璃高光边
--frost-shadow               中性阴影
--blue-btn / --blue-btn-hover 蓝色胶囊渐变
--blue-btn-shadow            蓝色柔光
--acc / --acc-fill           交互蓝（文字/填充，深色强调用 --acc）
--green / --err              开/关、错误
--dur-press / --dur-hover / --dur-page
--ease-out / --ease-drawer
```

### 模板 E — 回退到旧皮肤

```
1. 打开 ui/apple.css，删除从 "/* ===== CoreTuner 1.0.1 — frosted grey surfaces + blue pill actions" 到文件末尾的所有内容；
2. 如需完整回退（含页面/脚本），用 backups/2026-12-29-flat-ui/ 中的同名文件覆盖 ui/ 与项目根（Cargo.toml、tauri.conf.json、README.md 除外，按备份说明处理）；
3. 使用 cargo build --release 与 npx @tauri-apps/cli@2 build --bundles nsis 重新构建；
4. 在 docs/OPTIMIZATION_LOG.md 记录回退原因与验证截图。
```

## Known Gaps

- **`prefers-reduced-transparency` 未完全降级**：当前断点只显式重设页面背景，卡片与侧栏仍保留 `backdrop-filter` 模糊；若后续需要完整降级，应在此断点内把 `--frost-bg`/`--frost-tint` 换成不透明 `--bg-cell`/`--bg-elevated` 并移除 `backdrop-filter`。
- **`prefers-contrast: more` 只覆盖了基础文本与边框变量**；玻璃卡片上的白色高光边在该模式下对比度是否足够未做专门验证。
- **截图仅覆盖 1000×680**：`docs/images/` 的展示图为默认窗口尺寸；≤900px 紧凑断点、超长路径、空白名单、错误条与选中态截图未纳入仓库（行为已在代码与 CDP 测试中验证）。
- **托盘菜单是独立 Webview**：使用自己的变量表（`ui/menu.html` 内联 CSS），不共享 `apple.css` 的 `--frost-*`；配色对齐但 1.0.1 的玻璃效果没有应用到托盘浮层（Windows 原生菜单形状约束）。
- **字体依赖系统**：SF Pro 仅在 macOS 存在；Windows 上实际渲染为 Segoe UI Variable / Microsoft YaHei UI 回退，字号与字距按此校准，但不同 Windows 版本的 Segoe 字重差异未逐一截图验证。
- **数据文本未做极限压力样式**：超长进程名/路径通过省略号与 tooltip 处理；4 位数字频率与 3 位占用在 52px 核心块内的极限组合未做专门的字体缩放。
- **动效无集中配置文件**：时长/缓动通过 CSS 变量定义，但 `apple.css` 中仍有少量硬编码 `220ms`/`250ms`/`260ms`（开关、圆点、占用条）；后续统一时需同步本文件。
- **浅色极光画布**在部分高亮度显示器上可能让白色玻璃卡片与背景接近；当前以 74% 白色高光边与中性阴影维持边界，未做显示器校准。
- 本文件是 CoreTuner 的分析与规范，不是 Apple 官方文档；Apple 原始参考保留在 `docs/references/design-md-apple.md`，授权与来源见该文件与仓库 LICENSE。
