# 星空工作台 · Stellar Workbench

一个**离线优先、零侵入桌面、可插拔演进**的 Windows 轻量桌面工作台（基于 **Tauri v2 + Vue 3 + TypeScript**）。

## 核心特性

1. **离线优先，按需联网**：核心桌面索引、图标缓存、分类布局、效率小组件与本地插件 100% 离线运行；联网组件与 BYOK AI 工作台副驾按需启用。
2. **只读映射，零侵入桌面**：只读扫描当前用户桌面（`FOLDERID_Desktop`）与公共桌面（`FOLDERID_PublicDesktop`），支持直接从资源管理器拖入外部文件/文件夹建立快捷引用，绝不移动、修改或删除原生桌面文件。
3. **双态透明极简交互 + `Win+D` 防穿透**：只保留「透明工作台显示」与「一键彻底隐藏」，配合边缘自适应悬浮球（支持星芒球 / 极简胶囊 / CPU 星环 3 种形态）与全局快捷键（`Alt+Space` / `Ctrl+K`），支持多显示器鼠标跟随与单实例互斥唤醒。
4. **超级命令台与工作流场景**：`Ctrl+K` 支持四则与进制秒算、系统快捷指令、网页直搜、中文拼音首字母全盘文件检索；支持一键工作流场景与 `Ctrl+1~9` / `Alt+1~9` 键盘流。
5. **自由防重叠画布 + 隐私锁 + 插件生态**：12 列防碰撞网格画布、分类盒排序与隐私遮罩锁（支持 PIN 码）、`Ctrl+Z` 一键撤销、4 套毛玻璃主题皮肤、7 款内置效率组件以及 `plugins/` 热插拔 `StellarSDK v1` 外部插件。

## 开发环境要求

- **Node.js** >= 20 & **pnpm**
- **Microsoft Edge WebView2 Runtime**（Windows 10/11 通常已内置）
- **Rust 工具链**（`rustup` / `rustc` / `cargo`）
- **Visual Studio 2022 C++ Build Tools**（桌面 C++ 开发核心组件，用于链接 Windows 原生程序）

## 常用脚本

```powershell
# 安装前端依赖
pnpm install

# 仅前端开发预览（内置浏览器 mock 数据，无需 Rust 即可调试 UI）
pnpm dev

# 前端类型检查与生产构建
pnpm build

# 启动完整的 Tauri 桌面应用开发模式（需已安装 Rust 与 MSVC Build Tools）
pnpm tauri dev
```

## 打包与分发说明

最终用户**无需**安装 Rust、Node.js 或 VS Build Tools，Windows 10/11 可直接运行。项目支持双形态打包与 GitHub Actions 云端自动构建（[.github/workflows/release.yml](.github/workflows/release.yml)）：

- **NSIS 标准安装器**（当前用户安装模式，约 6~10 MB，缺 WebView2 时采用 `downloadBootstrapper` 轻量在线兜底）。
- **绿色便携压缩包**（`Stellar-Workbench-portable-x64.zip`）：内置 `portable.flag`，解压后所有配置、图标缓存与插件自动保存在同级 `data/` 目录。
- **触发云端打包**：在 GitHub Actions 页面手动运行 `Build & Release Windows Artifacts`，或推送语义化版本标签（如 `v0.2.0`）自动生成 GitHub Release 并附带安装包与便携包。

## 相关文档

- [系统架构设计](docs/architecture.md)
- [插件协议规范 StellarSDK v1](docs/plugin-sdk-v1.md)
