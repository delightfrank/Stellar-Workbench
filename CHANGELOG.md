# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 与 [语义化版本](https://semver.org/lang/zh-CN/)，分支模型采用 GitFlow（`main` 稳定发布 / `develop` 日常集成 / `feature/*` 功能 / `release/*` 发布 / `hotfix/*` 紧急修复）。

## [1.4.1] - 2026-12-15

### Fixed
- **浅色主题视觉一致性深度精修**：
  - 统一 `IconBoxWidget.vue` 与 `WidgetCardShell.vue` 的表面高光渐变（`--sw-card-sheen`）与投影，消除「浅雾白」和「磨砂浅灰」下分类盒与插件卡片的色差。
  - 新增 `--sw-menu-text`、`--sw-label-shadow` 与浅色专用 `--sw-danger`（`#dc2626`），彻底解决浅色主题下右键菜单文字、危险操作项与桌面图标名称对比度不足的问题。

## [1.4.0] - 2026-12-15

### Added
- **已有图标「编辑入口」「更换图标」「恢复默认图标」**：支持持久化自定义图标映射（`customIcons`），外部入口与网址支持随时编辑。
- **快捷键体系与速查面板**：支持 `Ctrl+Tab` / `Ctrl+Shift+Tab` 循环切星域、`Ctrl+1..9` 直达星域、按 `?` 打开快捷键速查弹窗。
- **收件箱一键 AI 归类**：星尘收件箱标题栏新增「AI 归类」按钮，一键将未分类项交给 AI 副驾生成归类建议。
- **单实例平滑升级接管**：新版本启动时自动通知旧实例安全退出并无缝接管，不再被旧进程拦截。

### Changed
- **浅色主题全页面一致性巡检**：新增 `--sw-input-bg`、`--sw-panel-inset`、`--sw-menu-bg` 语义变量，全面替换 15 个组件中的硬编码深色底，6 套主题统一协调。
- **组件化拆分**：拆出 `ExternalEntryModal.vue` 与 `ShortcutsModal.vue`。

## [1.3.5] - 2026-12-15

### Fixed
- **修复网页/自定义图标重启后丢失**：`desktop_scanner::DesktopItem` 新增 `icon_data_url` 持久化字段，并在 `read_local_image_data_url` 中补全 `.ico` 与 `.svg` MIME 类型支持。

### Added
- **支持手动选择本地图标**：「添加外部快捷入口」弹窗新增「选择本地图标…」与「清除」按钮，网页抓取失败或本地程序均可自由指定自定义图标。

### Changed
- **全天候内存瘦身压至 <100MB**：新增 `start_periodic_memory_trim()` 后台周期性工作集裁剪，文件索引上限调整为 `25,000` 条并在索引完成后立即回收内存，同时为 WebView2 增加磁盘/媒体缓存上限与特性精简参数。

## [1.3.4] - 2026-12-15

### Fixed
- **修复网页标题抓取返回「浏览器下载推荐」降级页**：`fetch_web_entry_meta` 升级为 `.NET HttpWebRequest`，携带完整 Chrome 131 UA、GZip/Deflate 自动解压与 `Accept-Language: zh-CN`，支持 `og:title` 回退并过滤浏览器降级/反爬占位标题。

## [1.3.3] - 2026-12-15

### Fixed
- **修复「磨砂浅灰」主题辨识度**：将 `frosted-slate` 调整为冷钛灰/哑光浅灰与石墨灰蓝强调色，与高明度纯白的「浅雾白」拉开清晰层次。
- **修复网址标题抓取乱码 & 增强 Favicon 识别**：`fetch_web_entry_meta` 强制设置 PowerShell UTF-8 输出编码，按网页 `Content-Type` 与 `<meta charset>` 自动识别 UTF-8/GBK 原始字节解码，并解析 `<link rel="icon">` 与魔数识别 PNG/ICO/JPEG/GIF/WebP/SVG MIME 类型。

## [1.3.2] - 2026-12-15

### Added
- **高频星轨（Dock）开关与阴影可调**：
  - 设置中心「常规设置」新增「显示高频星轨」开关（`showDock`）。
  - 设置中心「外观与材质」新增「高频星轨阴影」滑块（`dockShadow`，0%–100%，0% 即无外部阴影且保留顶部 1px 镜面高光边）。

### Fixed & Hardened
- **工作台 AI 与插件系统健壮性加固**：
  - `aiClient.ts` 增加 30 秒请求超时保护，防止网络/代理异常导致 AI 副驾永久卡死。
  - `executeAgentActions` 对每条 AI 动作增加独立 `try / catch` 隔离，单步异常不崩溃主界面。
  - `ExternalPluginWidget.vue` 增加卸载竞态保护与插件清理钩子，`pluginActionBus.invoke` 增加 15 秒超时保护。

## [1.3.1] - 2026-12-15

### Added
- **分类盒边缘阴影可调**：设置中心「外观与材质」新增「分类盒边缘阴影」滑块（0%–100%，0% 即完全无阴影），全链路持久化并实时生效。

### Changed
- **顶栏、桌面时钟、搜索面板与设置中心商业级视觉重构**：
  - 左上角星域栏、顶栏搜索框与右上角工具栏统一为 12px 精密圆角矩形几何语言 + 实体 3D 键帽 + 顶部镜面高光（移除透明窗口顶栏的 `backdrop-filter` 避免边缘黑影）。
  - 桌面时钟升级为金属光泽渐变排版与极简日期副标胶囊。
  - 弹出搜索面板 `CommandPalette` 与设置中心升级为 Raycast / Linear 精密深邃质感。

## [1.3.0] - 2026-12-15

### Fixed
- **修复设置中心标签页串内容 Bug**：修正「分流与隐藏」误用 `v-else` 导致切换「检查更新」与「关于」时同时渲染旧内容的问题。

### Changed
- **Linear / Raycast 商业级视觉重构**：
  - 升级全局光学令牌（`--sw-card-sheen`、`--sw-specular`、`--sw-hairline`、`--sw-shadow-elevated`），为桌面分类盒、组件壳体、星光 Dock、搜索命令面板与 AI 副驾提供黑曜石切面质感与顶部 1px 镜面高光边（且桌面透明窗口卡片保持零 `backdrop-filter`，避免透明黑影）。
  - 精修 Dock 底部指示条、键盘键帽质感按钮与聚焦微光交互反馈。

## [1.2.0] - 2026-12-15

### Added
- **设置中心新增「检查更新」与「关于」页面**：
  - **检查更新**：展示当前版本，支持联网检查 GitHub Releases 最新版本，并提供「前往仓库更新」按钮弹出仓库发布页供用户自行下载更新。
  - **关于**：展示星空工作台设计初衷、作者寄语、免责声明与项目仓库快捷入口。

## [1.1.4] - 2026-12-15

### Fixed & Improved
- **配置持久化自愈能力**：`storage.rs` 写入前自动生成 `.json.bak` 备份；读取时自动容错 UTF-8 BOM，若主配置损坏则自动从 `.json.bak` 恢复，若无可用备份则隔离为 `.corrupt.<timestamp>.json` 并重建默认配置，杜绝因配置损坏导致工作台白屏。
- **悬浮球多屏/分辨率越界自愈**：显示悬浮球时自动校验是否落在当前可用显示器工作区内，若越界则自动拉回主屏安全位置并置顶。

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
