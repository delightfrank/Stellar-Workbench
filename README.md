# 星空工作台 · Stellar Workbench

一个**离线优先、零侵入桌面、可插拔演进**的 Windows 轻量桌面工作台（基于 **Tauri v2 + Vue 3 + TypeScript**）。

## 核心特性

1. **离线优先，按需联网**：核心桌面索引、图标缓存、分类布局与本地插件 100% 离线运行；联网能力仅通过插件声明式按需启用。
2. **只读映射，零侵入桌面**：只读扫描当前用户桌面（`FOLDERID_Desktop`）与公共桌面（`FOLDERID_PublicDesktop`），绝不移动、修改或删除原生桌面文件，也不注入 `explorer.exe`。随时恢复原生桌面图标即可无缝还原。
3. **三模协同交互**：支持「贴桌面底铺面」与「后台隐藏」两种常驻形态，同时独立开关「全局快捷键唤出」与「边缘吸附悬浮球唤出」。
4. **自由画布与插件底座**：自由网格画布 + 多星域分页 + 极速搜索（名称/别名/首字母），配合声明式权限的 `StellarSDK v1` 插件协议与错误边界隔离。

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
