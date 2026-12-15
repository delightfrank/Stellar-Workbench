<p align="center">
  <img src="docs/assets/app-icon-1024.png" width="96" alt="Stellar Workbench Logo" />
</p>

# ✦ 星空工作台 · Stellar Workbench

> **离线优先、零侵入桌面、可插拔演进**的 Windows 商业级轻量桌面效率工作台（基于 **Tauri v2 + Vue 3 + TypeScript + Rust**）。

[![Windows 10/11](https://img.shields.io/badge/Windows-10%2F11%20x64-0078D4?style=flat-square&logo=windows)](https://github.com/delightfrank/Stellar-Workbench/releases/latest)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri)](https://tauri.app/)
[![Vue 3](https://img.shields.io/badge/Vue-3.5-4FC08D?style=flat-square&logo=vuedotjs)](https://vuejs.org/)
[![GitHub](https://img.shields.io/badge/GitHub-主仓库-181717?style=flat-square&logo=github)](https://github.com/delightfrank/Stellar-Workbench)
[![Gitee](https://img.shields.io/badge/Gitee-码云国内镜像-C71D23?style=flat-square&logo=gitee)](https://gitee.com/struggle2025/Stellar-Workbench)

<p align="center">
  <img src="docs/assets/preview-workbench.jpg" width="100%" alt="Stellar Workbench 全景界面" />
</p>

---

## 🖼️ 界面预览

| 全局秒搜 & AI 工作台副驾 | 居中设置中心 & 6 套深浅主题 |
| :---: | :---: |
| <img src="docs/assets/preview-search-ai.jpg" alt="全局秒搜与 AI 副驾" /> | <img src="docs/assets/preview-themes-settings.jpg" alt="居中设置中心与多主题" /> |

---

## 📥 下载与安装（普通用户免配置，即装即用）

- **GitHub 主站**：**[GitHub Releases 最新发行版](https://github.com/delightfrank/Stellar-Workbench/releases/latest)**
- **国内高速镜像**：**[Gitee 码云发行版](https://gitee.com/struggle2025/Stellar-Workbench/releases)**

| 分发形态 | 文件名 | 适用场景与特点 |
| :--- | :--- | :--- |
| **标准安装版** | `Stellar Workbench_1.4.2_x64-setup.exe` | 双击一键安装，支持开机静默自启、开始菜单快捷方式；配置存于 `%APPDATA%\StellarWorkbench`，升级重装不丢数据 |
| **绿色便携版** | `Stellar-Workbench-1.4.2-portable-x64.zip` | 解压即用（内置 `portable.flag`），所有配置、图标缓存与插件全部保存在同级 `data/` 目录，可放 U 盘随身携带 |

---

## ✨ 核心亮点全景

1. **Linear / Raycast 商业级精密视觉 & 6 套深浅主题**
   - 提供 **星雾深空 / 极光青 / 暖琥珀 / 浅雾白 / 午夜曜石 / 磨砂浅灰** 6 套主题，全页面高对比度适配。
   - 支持无极调节 **透明度、模糊度、壁纸压暗遮罩、卡片圆角、分类盒边缘阴影、高频星轨开关与阴影、字号与图标密度**。
2. **零侵入只读桌面收纳 & 600+ 智能识别**
   - 只读扫描桌面与公共桌面，提取原生高清图标，**绝不**移动或删除桌面原文件；随时一键切换/恢复原生桌面图标。
   - 支持 `.lnk` 目标路径与 `.url` 游戏协议（如 `steam://`）联合识别，内置 **600+ 国内外软件词库**，设置页实时预览每条规则命中数量。
   - 已有图标支持 **「编辑入口」「更换图标」「恢复默认图标」**、整盒跨星域迁移、拖入外部文件/网页（自动抓取标题与 Favicon）及 `Ctrl+Z` 一键撤销。
3. **AI 工作台操控副驾 & 收件箱一键归类**
   - 离线口语指令 + 在线 LLM（DeepSeek / OpenAI 兼容 / Gemini）双引擎，可打开软件、切换星域/主题、新建分类盒、添加组件与整理桌面。
   - **星尘收件箱** 一键调用 AI 生成归类建议卡片，勾选确认即归档；所有 AI 动作独立异常隔离并支持 `Ctrl+Z` 撤销。
4. **`Ctrl+K` 超级命令台 & 模块化插件中心**
   - 后端 GBK 拼音首字母全盘秒搜、四则/进制秒算、快捷系统指令、网页直搜与一键工作流场景。
   - 内置多款桌面组件，支持 `plugins/` 目录热插拔外部 `StellarSDK v1` 插件（带错误边界与超时保护）。
5. **全天候轻量低内存 & 平滑自愈**
   - WebView2 低内存模式 + 周期性工作集裁剪 + 隐藏态定时器降频，常驻内存大幅压低。
   - 配置 `.json.bak` 自动备份与损坏隔离自愈、悬浮球多屏越界自动拉回、单实例版本平滑升级接管。

---

## ⌨️ 常用快捷键速查

| 快捷键 | 功能说明 |
| :--- | :--- |
| `Alt + Space` | 全局唤醒/收起工作台并直达超级命令台 |
| `Ctrl + K` 或 `/` | 打开超级命令台（搜软件/文件/拼音/算式/系统指令） |
| `Ctrl + 1 ~ 9` | 秒切第 1~9 个星域分页 |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 循环切换下一个 / 上一个星域 |
| `Alt + 1 ~ 9` | 直接启动高频星轨 Dock 上的第 1~9 个软件 |
| `Space` | 选中文件后快速预览（QuickLook） |
| `Ctrl + Z` | 一键撤销上一步图标移动、隐藏、排序、换图标或删盒操作 |
| `?` | 打开 / 关闭快捷键速查面板 |
| `Esc` | 关闭当前浮层，或退出禅模式 |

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
