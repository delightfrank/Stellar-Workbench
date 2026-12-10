<p align="center">
  <img src="docs/assets/app-icon-1024.png" width="96" alt="Stellar Workbench Logo" />
</p>

# ✦ 星空工作台 · Stellar Workbench

> **离线优先、零侵入桌面、可插拔演进**的 Windows 轻量桌面效率工作台（基于 **Tauri v2 + Vue 3 + TypeScript + Rust**）。

![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11%20x64-0078D4?style=flat-square&logo=windows)
![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri)
![Vue 3](https://img.shields.io/badge/Vue-3.5-4FC08D?style=flat-square&logo=vuedotjs)
![Offline First](https://img.shields.io/badge/Offline--First-100%25-8AB4FF?style=flat-square)

---

## 📥 下载与安装（普通用户免配置，即装即用）

前往 **[GitHub Releases 最新发行版](https://github.com/delightfrank/Stellar-Workbench/releases/latest)** 下载，最终用户**无需**安装任何开发环境：

| 分发形态 | 文件名 | 适用场景与特点 |
| :--- | :--- | :--- |
| **标准安装版** | `Stellar Workbench_1.0.0_x64-setup.exe` | 双击一键安装，支持开机静默自启、开始菜单快捷方式；配置存于 `%APPDATA%\StellarWorkbench`，升级重装不丢数据 |
| **绿色便携版** | `Stellar-Workbench-1.0.0-portable-x64.zip` | 解压即用（内置 `portable.flag`），所有配置、图标缓存与插件全部保存在同级 `data/` 目录，可放 U 盘随身携带 |

---

## ✨ 核心亮点全景

0. **V6.0 实用桌面中枢 & AI 操控副驾**
   - **AI 工作台操控 Agent**：支持离线本地指令与在线 LLM 双引擎，可直接口语化「打开软件 / 切换星域 / 新建分类盒 / 添加组件 / 切换主题 / 整理桌面」，安全操作自动执行，批量改动二次确认且支持 `Ctrl+Z` 撤销。
   - **多窗口分屏与置顶控制**：一键左右半屏分屏、最大化、置顶/取消置顶外部窗口。
   - **QuickLook 极速预览与文件暂存架**：选中桌面项目按 `Space` 预览文本/图片/目录；拖入暂存架支持真实文件剪贴板复制（`CF_HDROP`）。
   - **一键脚本甲板与端口/串口透视**：直接运行常用 PowerShell/CMD 脚本，实时查看 TCP 端口占用与 COM 串口并支持一键结束进程。

1. **零侵入只读桌面收纳**
   - 只读扫描当前用户桌面与公共桌面，提取原生高清软件图标，**绝不**移动、重命名或删除原生桌面文件，也不注入 `explorer.exe`。
   - 支持从 Windows 资源管理器直接拖入任意软件、文档或文件夹建立快捷引用；支持 `Ctrl+Z` 一键撤销误操作；随时一键切换/恢复原生桌面图标。
2. **双态透明极简交互 + `Win+D` 防穿透**
   - 只保留「透明工作台显示」与「一键彻底隐藏」，按 `Win+D` 显示桌面时依然稳稳驻留。
   - 独立边缘吸附悬浮球（支持 **星芒球 / 极简胶囊 / 实时 CPU 星环** 3 种形态）+ 全局快捷键（`Alt+Space` / `Ctrl+K`），支持多显示器鼠标跟随与单实例互斥唤醒。
3. **`Ctrl+K` 超级命令台 & 一键工作流**
   - 自动穿透桌面 `.lnk` 文件夹快捷方式并纳入开始菜单，支持 **中文拼音首字母** 全盘秒搜。
   - 内置 **四则与进制秒算**（如 `128*3.5`、`0xFF`、`0b1010`）、**快捷系统指令**（`>锁屏`、`>回收站`、`>任务管理器`）、**网页直搜**（`g ` / `bd ` / `gh ` / `bili `）。
   - 支持 **一键工作流场景**，将常用软件与目录打包一键批量启动。
4. **模块化插件组装中心 + BYOK AI 工作台副驾**
   - 内置 **7 款精选组件**：星笺便签与待办、星轨专注番茄钟、轻量系统仪表盘、星尘剪贴板历史、星象天气与每日一言、最近文件雷达、月历日程与倒数日。
   - 支持 `plugins/` 目录热插拔外部 `StellarSDK v1` 插件，带错误边界隔离。
   - 内置轻量 **AI 工作台副驾**（BYOK 自填 DeepSeek / OpenAI 兼容 / Gemini API Key，不填 Key 零后台开销），支持对话问答与一键智能归类收件箱图标。
5. **深度个性化与隐私保护**
   - 4 套毛玻璃主题皮肤（星雾深空 / 极光青 / 暖琥珀 / 浅雾白），支持无极调节透明度、模糊度、壁纸压暗遮罩、卡片圆角、字号与图标密度，以及星域专属强调色。
   - 敏感分类盒支持 **一键隐私遮罩锁** 与 PIN 码保护，投屏开会更安心。

---

## ⌨️ 常用快捷键速查

| 快捷键 | 功能说明 |
| :--- | :--- |
| `Alt + Space` | 全局唤醒/收起工作台并直达超级命令台 |
| `Ctrl + K` 或 `/` | 打开超级命令台（搜软件/文件/算式/系统指令） |
| `Ctrl + 1 ~ 9` | 秒切第 1~9 个星域分页 |
| `Alt + 1 ~ 9` | 直接启动高频星轨 Dock 上的第 1~9 个软件 |
| `Ctrl + Z` | 一键撤销上一步图标移动、隐藏、排序或删盒操作 |
| `Esc` | 关闭当前浮层，或将临时浮起的工作台落回桌面底 |

---

## 🛠️ 开发者本地构建

- **环境要求**：Node.js >= 20、pnpm 11+、Rust 工具链、Visual Studio 2022 C++ Build Tools、WebView2 Runtime。

```powershell
pnpm install          # 安装前端依赖
pnpm dev              # 仅前端开发预览（内置 Mock 数据）
pnpm test             # 运行前端单元测试
pnpm build            # TypeScript 类型检查 + Vite 构建
pnpm tauri dev        # 启动完整桌面应用开发模式
pnpm tauri build --bundles nsis   # 构建 Windows NSIS 安装包
```

---

## 🧩 外部插件开发

支持在「星域组装中心」一键生成插件模板、导入 `.zip` 插件包或卸载，并支持接入 AI 助手操控。详见：[外部插件开发指南 (docs/PLUGIN_DEV.md)](docs/PLUGIN_DEV.md)。
```

## 相关文档

- [系统架构设计](docs/architecture.md)
- [插件协议规范 StellarSDK v1](docs/plugin-sdk-v1.md)
