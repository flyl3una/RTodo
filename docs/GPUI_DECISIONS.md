# RTodo 原生重构 · 决策记录（ADR）

- 状态：**部分已确认**（2026-12-03）；其余仍为 Proposed
- 对应方案：[GPUI_MIGRATION_PLAN.md](./GPUI_MIGRATION_PLAN.md)
- 审阅方式：逐条回复“接受 / 修改 / 拒绝”。接受后把 `Status` 改为 `accepted (2026-xx-xx)`，方案文档同步更新。

## 已确认决策（2026-12-03）

| 决策 | 结论 | 对应 ADR |
|---|---|---|
| 移动端 | 放弃，只做桌面自适应 | ADR-002 |
| 首发平台 | Windows 10/11 首发 | ADR-012 |
| 托盘/全局快捷键 | 保留；Linux 降级为最小化 | ADR-012 |
| 缺陷 | 本期修复全部 D-01…D-18 | ADR-006（修订） |
| 设置迁移 | 不导出主题/语言，只保证笔记数据兼容 | ADR-005、ADR-013 |
| 数据路径 | 修复并真正生效 | ADR-015 |

---

## ADR-001：后端复用、UI 重写

**Status:** Proposed

**Context:** 现有后端 6,124 行，其中数据层、模型、迁移、导入导出、日志约 5,000+ 行与 Tauri 无关；55 个命令是薄壳。前端 13,857 行（26 个 Vue 文件）强依赖 Element Plus/DOM/CSS，无法直接映射。

**Decision:** 新建 `rtodo-core` 原样迁入纯 Rust 逻辑；UI 用 GPUI + gpui-kit 重写；命令层改为同步服务函数 + `DbHandle`。不尝试在 GPUI 中嵌入 WebView，也不保留 Vue。

**Consequences:**
- 核心逻辑风险低、可测试；UI 工作量集中且可并行。
- 需要一次性重写全部交互，不能渐进式“一个页面一个 Vue 组件”。
- 旧代码作为 oracle 保留，但不参与生产构建。

**Alternatives:** 用 `gpui-webview` 嵌入现有 Vue（被否：仍是 WebView，违背目标；Linux 不支持）。

---

## ADR-002：放弃移动端布局

**Status:** accepted (2026-12-03)

**Context:** 现有桌面窗口 `minWidth = 800`，而移动断点是 `<=768`；除了移动 UA，桌面宽度永远不会触发移动布局。`MobileTopBar` 还存在引用不存在 store 字段的 bug。维护两套布局成本高。

**Decision:** 原生版只做桌面自适应：< 900px 时侧边栏自动收起、详情 Sheet 全宽；不实现 `MobileMainLayout`、底部 Tab、触摸长按/右滑。

**Consequences:**
- 减少约 1,500–2,000 行 UI 工作。
- 若未来要做移动端，需要单独项目/目标，不在本次范围。

**Alternatives:** 保留响应式移动布局（被否：当前不可达，且 GPUI 移动端生态未验证）。

---

## ADR-003：三 crate + 一 app 的工作区结构

**Status:** Proposed

**Context:** UI、核心、平台能力耦合度不同；托盘/快捷键/隐藏窗口需要平台分支，核心需要无 GUI 单测。

**Decision:** `rtodo-core`（无 GUI）、`rtodo-platform`（系统能力）、`rtodo-ui`（GPUI 视图）、`rtodo-app`（组合根/main/资源/打包）。依赖方向单向。

**Consequences:**
- 核心可用普通 `cargo test`；UI 可用 gpui-kit headless test。
- 平台能力可以独立替换/降级。
- 初期 crate 数量略多，但边界清晰。

**Alternatives:** 单 crate（被否：测试与平台分支会污染核心）。

---

## ADR-004：数据库访问用专用 Worker 线程

**Status:** Proposed

**Context:** 现状是单连接 + `tokio::sync::Mutex`，同步 rusqlite 直接在 async 命令里跑；UI 线程不能阻塞。GPUI 执行器不是 Tokio。

**Decision:** 启动一个 DB Worker 线程独占 `rusqlite::Connection`；UI 通过 `DbHandle::run(|conn| ...)` 发送闭包 + oneshot 返回。查询/写入全部在 worker 执行；UI 只 await 结果。

**Consequences:**
- UI 永不阻塞；无需 Tokio runtime。
- 单写连接串行化，导出/迁移会阻塞其他查询（可接受；长任务显示进度）。
- 服务函数保持同步，易做 oracle。

**Alternatives:** `r2d2_sqlite` 连接池 + `background_spawn`（可后续优化读并发）；`tokio` + `spawn_blocking`（引入不必要运行时）。

---

## ADR-005：保留现有数据路径与 schema

**Status:** accepted (2026-12-03)

**Context:** 用户已有 `rtodo.db` 和附件。Tauri 的配置目录与 `dirs` 默认不同；改路径会导致“升级后空库”。

**Decision:** 逐字复刻现有路径：
- DB/附件：Windows/macOS `dirs::config_dir()/rtodo`，Linux `dirs::data_local_dir()/rtodo`。
- 配置：`dirs::config_dir()/com.rtodo.app/config.json`。
- schema/迁移保持不变；只允许本期缺陷修复所需的索引/迁移调整，且必须通过旧库夹具测试。

**Consequences:**
- 新旧版本可共用同一数据目录（但不能同时运行）。
- 必须自己拼 `com.rtodo.app`，不能依赖 `ProjectDirs` 的默认命名。

**Alternatives:** 迁移到新目录（被否：增加升级风险，无收益）。

---

## ADR-006：先冻结行为，再修复全部已知缺陷

**Status:** accepted (2026-12-03，修订)

**Context:** 现有代码有一批影响正确性的缺陷（`data_path` 不生效、日期筛选 OR 括号、清空字段无效、统计 UTC 等）。如果重写时顺手修，无法区分“迁移回归”和“有意修复”。

**Decision:** Phase 1 原样搬迁并用 oracle 冻结行为；Phase 1.5 起修复**全部 18 项已知缺陷（D-01…D-18）**，每项一个 ADR/记录 + 测试 + 变更说明。UI 相关缺陷（D-07/08/09）在 Phase 3 修复；统计时区（D-06）在 Phase 1.5 实现、Phase 6 验证。

**Consequences:**
- 迁移结果可证明；修复可逐项回滚。
- 需要额外的 oracle 与测试投入（约 5–7 人日）。
- D-06（本地时区）、D-11（非破坏导入）、D-12（删除附件文件）会改变用户可见行为，发布说明必须标注。

**Alternatives:** 边迁边修（被否：无法定位回归）；只修阻断项（用户已否决，要求本期全修）。

---

## ADR-007：UI 采用 gpui-kit 0.12，精确锁版本

**Status:** Proposed

**Context:** GPUI 仍是 0.x，`gpui-kit` 每周发布；`gpui-kit` 精确锁定 `gpui-pre = 0.3.15`。API 可能变化。

**Decision:** 使用 `gpui-kit = "=0.12.0"`，提交 `Cargo.lock`；对 `Button/Input/Dialog/Sheet` 等做薄封装，业务视图不直接散落组件 API。升级单独 PR + 全量 UI 测试。

**Consequences:**
- 降低“上游小版本破坏编译”的风险。
- 封装层增加少量代码，但换 UI 库时成本更低。

**Alternatives:** 直接用 Zed `gpui` + 自建组件（被否：组件工作量巨大）；`gpui-ce`（未验证）。

---

## ADR-008：详情面板用右侧 Sheet，不用固定第三栏

**Status:** Proposed

**Context:** 现状是 `el-drawer` 40% 从右滑出；GPUI 没有 drawer，但有可拉伸 Sheet。固定三栏会压缩列表空间。

**Decision:** 选中任务时 `open_sheet_at(Placement::Right)`，宽度 420、`resizable(true)`；窗口 < 900px 时全宽。Sheet 内容由持久 `Entity` 提供，避免 overlay 重建丢状态。

**Consequences:**
- 与现有交互一致；实现简单。
- Sheet 是 overlay，不能与列表同时编辑多个任务（现状也是单个详情）。

**Alternatives:** 固定右栏（被否：小窗口拥挤）；Dock（过重）。

---

## ADR-009：筛选统一为单一 `FilterState`

**Status:** Proposed

**Context:** 现有 `useTodoFilters`（baseView + group/tag）与 `DesktopHeader`（单组 + 首个标签）两套逻辑不一致，且有优先级 `2` 的 bug。

**Decision:** 统一 `FilterState { base_view, group_ids, tag_ids, status, priority, search, date_range }`；侧边栏与顶部筛选都修改同一状态；后端查询按同一结构构造。标签多选使用 `Combobox.multiple(true)`。

**Consequences:**
- 修复 D-07/D-08；行为更可预测。
- 顶部“任务组单选”改为与侧边栏一致的多选（需 UI 确认）。

**Alternatives:** 保留两套（被否）。

---

## ADR-010：i18n 用 rust-i18n，沿用现有 key

**Status:** Proposed

**Context:** 现有 4 语言、22 命名空间；gpui-kit 内置 `rust-i18n 4.2` 集成，组件文案可覆盖。

**Decision:** 把 TS 语言包转 YAML，保留 key 与插值；启动时 `i18n!` → `extend!(gpui_component)` → `init`。增加 key 一致性测试。日期格式用语言包模板，不依赖系统 locale。

**Consequences:**
- 迁移成本低，翻译可复用。
- 需要处理 GPUI 不提供的复数/日期本地化（现有应用也没有完整处理）。

**Alternatives:** Fluent（更强大但工作量大）；硬编码中文（被否）。

---

## ADR-011：主题以自定义 ThemeConfig 复刻现有观感

**Status:** Proposed

**Context:** 现有默认主色 `#409EFF`，Element Plus 的浅色/深色变量；gpui-kit 提供多套主题与 token 系统。

**Decision:** 基于 Default Light/Dark 生成 `rtodo-light.json`/`rtodo-dark.json`，覆盖 primary、background、foreground、border、radius、font_size；主题色设置通过 `Theme::update` 修改 primary 及派生 token。跟随系统用 `sync_system_appearance` + `observe_window_appearance`。

**Consequences:**
- 观感接近旧版；可复用 gpui-kit 组件。
- 需要验证 `Theme::update` 后 hover/active 等派生色是否同步；若不支持，需自定义 token 集。

**Alternatives:** 完全使用 gpui-kit 默认主题（被否：品牌色丢失）。

---

## ADR-012：平台能力用成熟 crate + 适配层

**Status:** accepted (2026-12-03)

**Context:** GPUI 不提供托盘、全局快捷键、单实例；per-window 隐藏也没有稳定 API。已确认保留这些能力，Windows 首发，Linux 接受降级。

**Decision:**
- 托盘：`tray-icon` + `muda`，独立线程 + 事件通道。
- 全局快捷键：`global-hotkey`，自写 `CmdOrCtrl` 解析。
- 开机启动：`winreg`（Windows）/`auto-launch`。
- 隐藏窗口：Windows `ShowWindow`、macOS `orderOut`、Linux `minimize_window` 兜底。
- 单实例：`single-instance`（可选）。
- 文件对话框/剪贴板/打开文件：优先 GPUI 内置 API（`prompt_for_paths`、`write_to_clipboard`、`open_with_system`）。

**Consequences:**
- 不重复造轮子；但托盘/快捷键与 GPUI 事件循环的兼容性必须在 Phase 0 验证。
- Linux 托盘可能降级，发布说明需标注。

**Alternatives:** 放弃托盘/快捷键（被否：现有用户习惯）；自己写平台层（成本高）。

---

## ADR-013：不迁移主题/语言，只保证笔记数据兼容

**Status:** accepted (2026-12-03)

**Context:** 主题、语言、密度等 7 项只在 WebView `localStorage`；原生版没有 localStorage。用户已确认不需要导出这些设置，只要求原有笔记数据正常使用。

**Decision:** **不做** localStorage 导出，不发 Tauri 桥接版本，不解析 WebView2 LevelDB。原生版首次启动使用默认主题/语言/密度；`config.json` 的 `auto_launch`、`close_behavior`、`global_shortcut`、`data_path` 继续沿用。只保证 `rtodo.db`、`attachments/`、CSV/ZIP 导出包兼容。

**Consequences:**
- 用户需要重新选择主题和语言（低影响）。
- 不需要额外发布一次 Tauri 版本。
- 减少跨平台 LevelDB 解析的脆弱性。

**Alternatives:** 桥接版本（用户已否决）；解析 LevelDB（被否：复杂且易碎）。

---

## ADR-014：导入/导出保持现有 ZIP 格式，但改为非破坏导入

**Status:** accepted (2026-12-03)

**Context:** 现有 CSV/ZIP 格式是用户资产；`import_data_from_csv` 会先 DELETE 关联表，包不完整会清空现有数据。用户已确认本期修复全部缺陷。

**Decision:** 保持 `tables/*.csv` + `data/attachments/**` 格式与列顺序；导入前校验必需表并在事务中执行，失败回滚；保留旧包夹具回归。**不暴露 JSON 导入/导出**（旧命令无 UI 调用），只保留 CSV/ZIP。

**Consequences:**
- 旧导出包继续可用。
- 导入行为比旧版更安全（属于有意变更，需 ADR-006 的修复流程）。

**Alternatives:** 新格式（被否：用户资产不兼容）。

---

## ADR-015：数据路径功能必须修复后再保留 UI

**Status:** accepted (2026-12-03)

**Context:** 现状 `data_path` 从未被 DB 使用；迁移后不重开连接，甚至可能删除正在使用的 DB。原生版如果照搬，设置页会继续误导用户。用户已确认本期修复全部缺陷。

**Decision:** 修复为：解析路径 → 校验 → 备份 → `VACUUM INTO` → 复制附件 → 校验行数 → 关闭连接 → 写配置 → `cx.restart()`。删除源数据仅在新库校验通过且用户明确勾选时执行。首次启动若配置指向无 DB 的目录，回退默认并提示。

**Consequences:**
- 数据路径功能真正可用；迁移风险可控。
- 需要额外的迁移测试和进度 UI。

**Alternatives:** 暂时隐藏数据路径设置（可作为 fallback，但用户会失去功能）。

---

## ADR-016：测试以 oracle + headless UI 为主，不做像素级截图

**Status:** Proposed

**Context:** GUI 无法像 CLI 一样录制 stdout；GPUI 有 headless 测试与 accessibility 树，但没有成熟的像素回归工具。

**Decision:**
- 核心：旧代码 oracle 快照 + 新 core 测试。
- UI：`#[gpui_kit::test]` 驱动点击/键盘，断言 accessibility label/role/bounds 与实体状态。
- 兼容：旧 DB/ZIP/config 夹具。
- 视觉：人工截图清单（每 Phase 一次），不做自动像素比对。

**Consequences:**
- 自动化覆盖行为与结构，不覆盖最终像素。
- 需要平台服务 trait 注入假实现（文件选择、剪贴板、通知）。

**Alternatives:** 引入截图比对（GPUI 暂无稳定方案；维护成本高）。

---

## 17. 待确认/已确认决策

### 已确认（2026-12-03）

| 编号 | 问题 | 结论 | 对应 ADR |
|---|---|---|---|
| D1 | 是否放弃移动端布局？ | **放弃** | ADR-002 |
| D2 | 首发平台？ | **Windows 10/11 首发** | ADR-012 |
| D3 | 托盘是否保留？Linux 是否接受降级？ | **保留；Linux 最小化兜底** | ADR-012 |
| D4 | 哪些缺陷本期修？ | **全部 D-01…D-18** | ADR-006（修订） |
| D5 | 是否导出主题/语言？ | **不导出；只保证笔记数据兼容** | ADR-013 |
| D6 | 数据路径功能怎么处理？ | **修复并真正生效** | ADR-015 |

### 按推荐值执行（如无异议即生效）

| 编号 | 问题 | 推荐/默认 |
|---|---|---|
| D7 | 主题色/密度是否保留？ | 保留 |
| D8 | 分组树/拖拽排序是否本期做？ | 不做，v2 |
| D9 | 产品标识是否沿用？ | 沿用 `com.rtodo.app` / “RTodo”；Beta 用 “RTodo Next” 并行 |
| D10 | 第一个执行单元？ | Phase 0 → Phase 1 → Phase 1.5 |

---

## 18. 决策变更流程

- 任何已接受 ADR 的变更，写新 ADR 并标注 `supersedes ADR-xxx`；不直接改旧 ADR 的 Decision。
- 每个缺陷修复必须关联：ADR、测试、`CHANGELOG` 条目、验收证据。
- 每个 Phase 的 Gate 报告记录：完成的 ADR、未决问题、测试结果、性能数据。
