# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 与 [语义化版本](https://semver.org/lang/zh-CN/)，分支模型采用 GitFlow（`main` 稳定发布 / `develop` 日常集成 / `feature/*` 功能 / `release/*` 发布 / `hotfix/*` 紧急修复）。

## [1.1.3] - 2026-12-15

### Fixed
- **彻底修复悬浮球消失、双击空白处隐藏失效与工作台卡死**：
  - 将 `floating-ball` 恢复为 `tauri.conf.json` 静态窗口配置，避免同步命令动态建窗引发 WebView2 死锁与创建失败。
  - 移除 `hide_workbench` 等路径中的 `SetIsVisible(false)` / `TrySuspend()` 同步调用，保留零死锁的 `COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW` 低内存模式与后台异步工作集裁剪（`SetProcessWorkingSetSizeEx`）。

## [1.1.2] - 2026-12-15

### Fixed
- **修复悬浮球消失问题**：统一 `floating-ball` 动态窗口与主窗口的 `additionalBrowserArgs`（解决 WebView2 同 `userDataFolder` 参数不一致导致悬浮球创建失败的问题）。

### Changed
- **图标智能识别大幅增强**：
  - `desktop_scanner.rs` 扫描 `.lnk` 与 `.url` 时自动解析真实目标路径与 URL 协议（如 `steam://rungameid/...`、`JetBrains`、`Adobe` 等），配合规则联合匹配。
  - 内置规则词库扩充至 600+ 常见国内外软件、游戏、开发工具与系统工具，并支持老用户配置启动时无损热合并新词库。

## [1.1.1] - 2026-12-15

### Changed
- **后台内存深度瘦身**：主窗口隐藏时自动调用 WebView2 `TrySuspend()` 休眠渲染进程并裁剪进程树工作集（`SetProcessWorkingSetSizeEx`），启动即启用 `COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW` 与精简 Chromium 启动参数，大幅降低后台常驻内存。
- **悬浮球按需生命周期**：关闭悬浮球时销毁独立 WebView 窗口释放进程资源，开启时按需重建。
- **后端中文拼音首字母检索**：将中文拼音首字母索引下沉至 Rust `file_indexer.rs`（基于 Windows GBK 码表），彻底移除前端 3 万条搜索快照缓存，并将索引上限调整为 `45,000` 条。
- **隐藏态定时器降频与图标缓存治理**：主窗口隐藏时暂停系统监控与时钟轮询、剪贴板轮询降频至 5 秒；`iconCache` 改为 `shallowRef` 并增加 300 条容量上限保护。

## [1.1.0] - 2026-12-13

### Added
- **AI 工作台操控 Agent**：离线口语指令 + 在线 LLM 双引擎，可打开软件、切换星域/主题、新建分类盒、添加组件、整理桌面；安全操作自动执行，批量改动二次确认并支持 `Ctrl+Z` 撤销。
- **插件能力总线（Plugin Action Bus）**：AI 可操控便签待办、月历日程、番茄钟、多窗口分屏置顶、端口透视、剪贴板检索、脚本面板、最近文件雷达；支持多步链式指令与「进入专注模式」。
- **外部插件生态**：`manifest.json` 支持 `agentTools`，`StellarSDK.registerAgentTool`；界面内一键新建模板、导入 `.zip`、卸载；新增 `docs/PLUGIN_DEV.md` 开发指南。
- **居中毛玻璃设置中心**：左侧导航 + 分组卡片、现代 Toggle 开关与细滑块、按住透视桌面实时预览；新增「午夜曜石」「磨砂浅灰」主题。
- **开箱引导向导**：4 步（场景 / 氛围 / 可选 AI 接入 / 安心接管），4 套身份预设与 250+ 常见国内外软件分类词库，未命中项保留在收件箱。
- **网页一等公民**：添加网址时自动抓取标题与 Favicon 并离线缓存。
- **星域专属背景与禅模式**：透出系统壁纸 / 6 套护眼渐变 / 本地图片；禅模式含居中大时钟与今日聚焦。
- **一键美学排版与多显示器指定**：左主右辅 / 均衡三栏 / 紧凑网格；可选择工作台显示的屏幕。
- **整盒跨星域迁移**：分类盒连同全部图标一键迁移到其他星域或新建星域，自动避让空位，支持撤销。
- 多窗口分屏置顶、文件暂存架（真实文件剪贴板）、`Space` QuickLook 预览、一键脚本甲板、端口/串口透视。

### Changed
- 悬浮球基于 Win32 原生物理定位重写：精确 56×56 窗口、真实贴边半隐滑入滑出、指针捕获拖拽。
- 顶栏收束为一体化胶囊，统一线性 SVG 图标，卡片操作按钮悬停淡入。

### Fixed
- 修复悬浮球右侧点击死区、黑色方框虚影与贴边失真。
- 修复分类盒缩放/悬停后的透明黑影（移除透明窗口下的 `backdrop-filter`）。
- 修复图标右键「移动到分类盒」二级菜单间隙断触消失。

### Removed
- 移除使用频率低的屏幕贴图、工程师百宝箱、局域网快传。

## [1.0.0]

- 首个正式版：零侵入只读桌面收纳、星域分页与自由网格、全局极速检索、悬浮球与全局快捷键、插件体系雏形、NSIS 安装包与绿色便携版。
