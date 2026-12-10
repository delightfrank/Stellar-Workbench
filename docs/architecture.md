# 星空工作台（Stellar Workbench）系统架构设计

## 1. 设计原则与核心共识

1. **离线优先（Offline-First）**：核心桌面收纳、搜索、启动、布局和本地小组件全部 100% 离线运行；联网能力作为受控插件权限按需提供，断网静默降级。
2. **零侵入桌面（Non-Destructive）**：
   - 只读扫描 `FOLDERID_Desktop` 与 `FOLDERID_PublicDesktop`，自动过滤 `desktop.ini`。
   - 允许手工拖入其他磁盘的应用、文件夹或网址作为引用入口，同样仅保存路径引用。
   - **绝不**移动、重命名或删除用户真实桌面文件，**绝不**注入 `explorer.exe`。
3. **原生桌面安全开关**：不擅自锁死原生桌面图标状态；在系统托盘、悬浮球右键与设置页提供「一键显示/隐藏原生桌面图标」，并可选「退出工作台时自动恢复显示」。
4. **极致轻量迅捷**：Tauri v2 (Rust + 系统 WebView2) + Vue 3 + TypeScript；主工作台与悬浮球分别独立为轻量窗口；零常驻高耗 GPU 动画循环。

---

## 2. 三模协同交互模型

- **主常驻形态（二选一）**：
  - `desktop-pinned`（贴桌面底铺面）：无边框透明窗口，不进任务栏与 Alt+Tab，贴近桌面底层并透出系统壁纸，卡片采用深空毛玻璃与星光细描边。
  - `background-hidden`（后台隐藏）：主窗口隐藏，仅系统托盘（及可选悬浮球）低功耗驻留。
- **两个独立唤出开关**：
  - `global-hotkey`（全局快捷键，默认 `Alt+Space`）
  - `floating-ball`（独立透明悬浮球窗口，可拖拽、自动靠边半透明吸附隐藏、悬停浮出、左键唤出/收起、右键快捷菜单）
- **协同行为**：当主形态为 `desktop-pinned` 时，若用户在其他窗口中触发快捷键或点击悬浮球，主窗口临时切换为 `TopMost` 并叠加轻度柔焦遮罩、聚焦搜索框；启动目标或按 `Esc`/失焦后自动落回桌面底层。

---

## 3. 工程目录结构

```text
Stellar Workbench/
├── docs/
│   ├── architecture.md           # 本文档
│   └── plugin-sdk-v1.md          # 插件协议与 SDK v1 规范
├── src/                          # Vue 3 + TypeScript 前端
│   ├── core/
│   │   ├── canvas/               # 自由网格画布（12 列网格、多星域分页）
│   │   ├── search/               # 模糊搜索引擎（名称 / 别名 / 首字母）
│   │   ├── plugin-host/          # 类型定义、错误边界沙箱、SDK 封装
│   │   ├── theme/                # Design Tokens（深空毛玻璃变量）
│   │   └── tauri-bridge.ts       # Tauri 命令桥接与浏览器开发 Mock 回退
│   ├── widgets/
│   │   └── icon-box/             # 内置标准组件：图标分类盒 & 星尘收件箱
│   └── windows/
│       ├── workbench/            # 主工作台窗口入口
│       └── floating-ball/        # 独立轻量悬浮球窗口入口
└── src-tauri/                    # Rust 原生内核
    └── src/
        ├── storage.rs            # 标准目录 / portable.flag 自动路由与原子写入
        ├── desktop_scanner.rs    # 双桌面 KnownFolder 只读扫描与状态识别
        ├── launcher.rs           # ShellExecuteW 启动 / 管理员运行 / Explorer 定位
        ├── desktop_visibility.rs # 非破坏式原生桌面图标显示/隐藏切换
        ├── window_manager.rs     # 三模协同窗口状态与 TopMost 临时置顶调度
        ├── tray.rs               # 系统托盘菜单与安全恢复入口
        └── lib.rs                # 插件初始化、状态管理与 Tauri Command 注册
```

---

## 4. 本地数据目录规划

- **标准模式**：`%APPDATA%\StellarWorkbench\`（避免 `Program Files` 权限问题，重装/升级不丢配置）。
- **便携模式**：若可执行文件同级目录存在 `portable.flag`，自动切换到程序同级 `./data/` 目录。

```text
StellarWorkbench/ (或 ./data/)
├── config.json          # 全局配置（交互模式、快捷键、悬浮球开关、自动分流规则等）
├── workspaces.json      # 多星域分页、自由画布布局、分类盒与虚拟图标映射
├── icon-cache/          # 按路径与修改时间缓存的本地 PNG 图标（离线秒开）
├── plugins/             # 外部热插拔插件目录
└── backups/             # 手动导出或 Schema 升级前的自动快照
```

---

## 5. 分阶段演进路线

- **Phase 0（当前）**：文档落盘、双窗口 Tauri v2 + Vue 3 骨架搭建、Rust 模块结构与前端构建验证。
- **Phase 1**：Win32 图标提取与本地缓存、`notify` 实时双桌面监听、星尘收件箱与自动分流规则引擎、完整拼音首字母索引。
- **Phase 2**：自由网格拖拽缩放、贴桌面底层级与失焦回落微调、悬浮球边缘吸附动画与独立右键菜单、开机自启（`HKCU\...\Run`）及配置整包导入导出。
- **Phase 3**：`plugins/` 热加载、插件管理 UI、主题皮肤包与按需联网能力扩展。
