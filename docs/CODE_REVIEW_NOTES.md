# 代码审核与排错经验笔记

本文件沉淀本次 coreflow 调度扩展全过程的思路、审核发现与排错教训，供后续改代码前对照。

## 一、排错顺序（用户明确要求）

1. **遇到不会的 bug，先联网搜社区经验**：用「错误码 + 原文报错」搜 GitHub issues / 项目排障文档，不要先埋头做大量本地实验。
2. 拿到社区线索后，用最小证据确认根因（如 `icacls` 看完整性标签）。
3. 再改代码或环境。

反面案例：本次 `os error 5 / 拒绝访问` 绕了数据目录、Explorer、计划任务等多轮实验，最后搜索才定位到 Low Mandatory Level。参考案例：
- Fuyu 排障文档：沙箱 Low 完整性标签导致 WebView2 `拒绝访问 (os error 5)`；
- win-build-access-denied：Windows NTFS 低完整性标签与目录权限污染。

## 二、错误分类（先分类再动手）

- **硬错误**：API 语义用错、ABI 参数错、类型不匹配，必然编译失败或功能失效。
- **条件风险**：只在特定硬件/系统版本触发（>64 逻辑处理器、Win11 26100 新结构体布局、笔记本功耗墙）。
- **策略权衡**：绑或不绑、绑哪个 CCD、是否排除 core 0，需要实测而不是凭直觉。
- **经验问题**：帧数到底涨不涨，必须 PresentMon 单变量 A/B 验证。

## 三、Win32 API 审核清单（本次踩过的坑）

1. `GetSystemCpuSetInformation` 有 **5 个参数**（含 `Process`、`Flags`），漏参导致栈破坏。
2. CPU Sets 是**硬约束**，不会在过载时越界；不存在「软亲和」。
3. `SetProcessDefaultCpuSets` **只影响之后新建的线程**；已存在线程必须逐线程 `SetThreadSelectedCpuSets`。
4. `SetProcessAffinityMask` 只支持单组 64 逻辑处理器；多组必须走 CPU Sets 或 Group API。
5. `GetLogicalProcessorInformationEx(RelationCache)` 的 CACHE_RELATIONSHIP 布局随 Windows 版本变化：Win11 26100 记录 56 字节、GroupCount 在 offset 38、GROUP_AFFINITY 在 40；旧系统 40 字节、GROUP_AFFINITY 在 24。必须新布局优先、旧布局兜底。
6. `unsafe extern "system" fn` 函数指针类型不能写成 `unsafe fn`。
7. `std::ffi::c_void` 与 windows crate 的 `HANDLE` 不是同一类型；自声明句柄时 `CloseHandle` 也要自声明。
8. Rust 1.101 中 `HashMap::new()` 非 const，静态初始化用 `BTreeMap::new()`。
9. `Mutex<Option<HashMap>>` 不能直接 `entry`/`contains_key`，应直接 `Mutex<HashMap>`。
10. 逐线程回滚缺口：运行中新线程无法靠保存旧集合还原，需「还原原线程集合 + 清除新线程显式覆盖 + 恢复进程默认集合」。

## 四、逻辑与策略审核清单

- **顺序**：先 unpark（CPMINCORES=100%），再绑核；守护循环按同顺序校正。
- **拓扑判定优先级**：AsymmetricL3（X3D）> TieredCores（P/E/LPE）> MultiL3 > LargeL3Single > Uniform > Unknown。
- **介入原则**：系统已调度正确时不介入；TieredCores 把游戏绑定到最高性能类（P 核）、后台白名单隔离到较低性能类（E/LPE）；X3D 绑大 L3 域；均一/多 L3/单大 L3 默认不绑游戏，可选避开最低物理核（混合与均一拓扑生效，X3D 忽略）。
- **幂等**：写前读回比对，一致则跳过，避免每 5 秒重复写线程。
- **关键线程绑定**：按累计 CPU 时间选前 N 个最繁忙线程，不宣称是主线程/渲染线程；线程死亡或槽位变化自动重建。
- **白名单**：只动显式白名单进程，不碰系统/高完整性/反作弊进程，失败静默跳过。
- **不做**：清空 core 0 中断/设备亲和性（需管理员、驱动级）、按实时频率选最强核、全进程绑单核、无条件叠加的算法模板。

## 五、验证清单

1. `cargo check --release` → `cargo build --release` → `cargo test --release`。
2. UI：JS 语法、`$('id')` 与 DOM id 一致性、`t('key')` 与 i18n 键一致性。
3. 本机 `coreflow.exe --report` 验证拓扑判定与 L3 解析。
4. 真实启动验证窗口可见（计划任务脱离工具沙箱），必要时看 `%APPDATA%\unpark-cpu\startup.log`。
5. 每次优化点追加到 `docs/optimization_log.md`；按 7 步流程走完「想清逻辑→实现→检测→观察→优化→再检测→再观察」。

## 六、DSH 工作区环境注意

- 沙箱给工作区加 Low 完整性标签，编译出的 exe 需 `icacls <exe> /setintegritylevel Medium`，否则 WebView2 报 os error 5。
- `link.exe` 写系统 Temp 被拒时，把 TEMP/TMP 指向工作区内目录。
- Rust 工具链隔离装在工作区 `.rustup`/`.cargo`，避免改系统 PATH。

## 补充教训（构建完整性循环）
- 不要把整个 target 目录 /T 设 Medium：低完整性 cargo 无法写 .cargo-build-lock、无法删除旧 exe，构建会反复失败。
- 正确做法：构建期让 target 保持 Low（沙箱默认）；构建成功后把 exe 复制到桌面等普通目录，副本自动继承 Medium，直接运行即可，无需动 target。
- 构建前先结束残留 coreflow 进程，避免占用临时输出文件。
