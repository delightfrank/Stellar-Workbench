<div align="center">
  <img src="docs/assets/app-icon-1024.png" width="96" alt="Stellar Workbench Logo" />
  <h1>✦ 星空工作台 · Stellar Workbench</h1>
  <p>
    <strong>零侵入桌面 · 本地优先 · 极致轻量 · 可插拔演进</strong><br />
    基于 <b>Tauri v2 + Rust + Vue 3 + TypeScript</b> 构建的 Windows 商业级桌面效率工作台
  </p>

  <p>
    <a href="https://github.com/delightfrank/Stellar-Workbench/releases/latest">
      <img src="https://img.shields.io/badge/Version-v1.15.1-6366F1?style=flat-square" alt="Version" />
    </a>
    <a href="https://github.com/delightfrank/Stellar-Workbench/releases/latest">
      <img src="https://img.shields.io/badge/Windows-10%2F11%20x64-0078D4?style=flat-square&logo=windows" alt="Windows 10/11" />
    </a>
    <a href="https://tauri.app/">
      <img src="https://img.shields.io/badge/Tauri-v2%20%2B%20Rust-24C8DB?style=flat-square&logo=tauri" alt="Tauri v2" />
    </a>
    <a href="https://vuejs.org/">
      <img src="https://img.shields.io/badge/Vue-3.5%20%2B%20TS-4FC08D?style=flat-square&logo=vuedotjs" alt="Vue 3" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-22C55E?style=flat-square" alt="License" />
    </a>
    <a href="https://github.com/delightfrank/Stellar-Workbench">
      <img src="https://img.shields.io/badge/GitHub-主仓库-181717?style=flat-square&logo=github" alt="GitHub" />
    </a>
    <a href="https://gitee.com/struggle2025/Stellar-Workbench">
      <img src="https://img.shields.io/badge/Gitee-码云国内镜像-C71D23?style=flat-square&logo=gitee" alt="Gitee" />
    </a>
  </p>

  <p>
    <a href="#-下载与安装">下载安装</a> ·
    <a href="#-为什么选择星空工作台">设计理念</a> ·
    <a href="#-核心特性全景">核心特性</a> ·
    <a href="#-常用快捷键速查">快捷键</a> ·
    <a href="#-安全卸载与数据说明">安全卸载</a> ·
    <a href="#-开发者本地构建">本地构建</a>
  </p>

  <img src="docs/assets/preview-workbench.png" width="100%" alt="Stellar Workbench 实机桌面全景" />
</div>

---

## 🎯 为什么选择星空工作台？

| 设计原则 | 我们的做法 |
| :--- | :--- |
| **零侵入桌面安全** | 只读扫描桌面图标，**绝不擅自移动或删除桌面原文件**；映射文件夹盒支持安全入盒（同名自动重命名，跨盘移动先校验后删源）；卸载时自动恢复原生桌面图标。 |
| **极致轻量与全屏免打扰** | WebView2 隐藏 15 秒自动冻结渲染（`TrySuspend`，后台 CPU 归零），全屏游戏/演示自动静默隐藏悬浮球并暂停轮询，退出全屏瞬间恢复。 |
| **本地优先与隐私保护** | 全部配置、索引与剪贴板历史仅存于本机；支持单盒隐私锁、顶栏**一键隐私保护**（投屏/离席防社死），以及严格剥离个人路径与密钥的**脱敏诊断包**。 |
| **多屏自愈与容灾兜底** | 按显示器组合记忆多屏布局；Explorer 重启/休眠唤醒自动自愈；每日首次启动自动快照 + 配置损坏容灾恢复弹窗 + 异常崩溃自动恢复原生图标。 |

---

## 📥 下载与安装

- **GitHub 主站**：**[GitHub Releases 最新发行版](https://github.com/delightfrank/Stellar-Workbench/releases/latest)**
- **国内高速镜像**：**[Gitee 码云发行版](https://gitee.com/struggle2025/Stellar-Workbench/releases)**

| 分发形态 | 文件名 | 适用场景与特点 |
| :--- | :--- | :--- |
| **标准安装版** | `Stellar Workbench_1.15.1_x64-setup.exe` | 免管理员权限安装（`currentUser`，从源头避免 UIPI 拖放拦截）；覆盖安装自动结束旧进程，支持开机静默自启 |
| **绿色便携版** | `Stellar-Workbench-1.15.1-portable-x64.zip` | 解压即用（内置 `portable.flag`），所有配置、星域布局与缓存全部保存在同目录 `data/` 下，可放 U 盘随身携带 |

> 工作台内置 **一键全自动静默升级**（优先走 Gitee 国内镜像，自动回退 GitHub），后续更新无需手动下载覆盖。

---

## ✨ 核心特性全景

### 1. 智能桌面收纳 · 真实文件夹映射
- **600+ 国内外软件词库 & 词边界精准匹配**：联合识别 `.lnk` 目标路径与 `.url` 游戏协议，英文短词采用词边界匹配（不误杀父目录），支持 **按规则预览重排** 与 **Chrome/Edge 书签 HTML 精选导入**。
- **真实文件夹映射盒**：将本地 `下载`、`项目` 等目录直接映射到桌面，基于 Rust `notify` 300ms 实时监听同步；支持气泡文件夹栈预览（`.lnk` 自动穿透），外部拖入文件弹窗选择 **复制 / 移动 / 仅快捷方式**（严防工作台内图标误拖入）。
- **多星域分页 & 高效排版**：支持 **星穹首页 / 工程星域 / 娱乐星域 / 资料星域** 自由增删与跨星域整盒迁移；提供 3 套美学排版预设 + **紧凑自动对齐（保序消空隙）**，全操作支持 `Ctrl+Z` 撤销。
- **批量整理 & 单盒微调**：盒内多选 `≥ 2` 项自动浮现底部悬浮操作条（批量移盒/固定星轨/隐藏）；支持单盒星标色、9 种专属盒图标与 `25%–95%` 独立压暗不透明度。

### 2. 极速检索 · `Alt+V` 图文剪贴板 · AI 副驾
- **`Ctrl+K` 超级命令台**：后端 GBK 拼音首字母全盘秒搜、四则/进制秒算、网页直搜、`+` / `;` 速记待办便签，以及直达工作台指令（`紧凑对齐`、`清理缓存`、`创建快照`、`一键隐私保护` 等）。
- **独立 `Alt+V` 图文剪贴板**：同时捕获文本与系统截图缩略图（最多 20 张），支持 `全部 / 文本 / 图片` 筛选与一键原图回填。
- **AI 工作台副驾**：离线口语指令 + 在线 LLM（DeepSeek / OpenAI 兼容 / Gemini）双引擎，支持收件箱一键 AI 归类建议与安全确认执行。

### 3. 模块化桌面组件 · 可插拔生态
- **内置精致组件**：极简时钟、3D 天气、黑胶 SMTC 媒体控制（实时专辑封面与进度条）、系统资源监控、TCP/COM 端口进程管理、窗口置顶/隐藏控制、番茄钟、多标签星笺便签、中转站等。
- **外部插件热插拔**：支持 `plugins/` 目录扩展 `StellarSDK v1` 插件，带独立错误边界与超时保护。

### 4. 商业级护眼视觉 & 底层运维
- **6 套深浅主题**：星雾深空、极光青、暖琥珀、浅雾白、午夜曜石、磨砂浅灰，全弹窗采用护眼高对比度实色材质，支持透明度、圆角、阴影、字号与图标密度无极调节。
- **运维与迁移闭环**：
  - **配置快照与时光机**：每日首次启动自动快照（保留最近 10 份），支持手动创建、恢复与删除。
  - **跨机迁移包**：导出时自动剥离隐私 PIN 与本机路径，新电脑导入时智能过滤死链，零报错换机。
  - **本地缓存 LRU 治理**：「设置 → 更新与维护」直观查看缓存体积并一键清理。
  - **UIPI 权限防呆**：若误以管理员权限启动导致拖放被系统拦截，顶部自动提示并支持「一键以普通权限重启」。

---

## ⌨️ 常用快捷键速查

| 快捷键 | 功能说明 |
| :--- | :--- |
| `Alt + Space` | 全局唤醒 / 收起工作台（支持在设置中「按住即录制」自定义） |
| `Ctrl + K` 或 `/` | 打开超级命令台（搜文件/拼音/算式/速记/工作台指令） |
| `Alt + V` | 呼出独立图文剪贴板历史（文本 + 截图） |
| `Ctrl + 1 ~ 9` | 秒切第 1~9 个星域分页 |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 循环切换下一个 / 上一个星域 |
| `Alt + 1 ~ 9` | 直接启动高频星轨 Dock 上的第 1~9 个常用入口 |
| `Space` | 选中文件后快速预览（QuickLook） |
| `Ctrl + Z` | 一键撤销上一步图标移动、隐藏、排序、换图标、删盒或紧凑对齐 |
| `?` | 打开 / 关闭快捷键速查面板 |
| `Esc` | 关闭当前浮层，或退出禅模式 |

---

## 🗑️ 安全卸载与数据说明

- **内置一键卸载（推荐）**：打开 **「设置 → 更新与维护 → 卸载星空工作台」**，支持分级防误触确认（3 秒倒计时 + 可选删除用户数据时需输入 `卸载`），自动关闭开机自启、恢复原生桌面图标，并按安装版 / 便携版安全分流清理，**绝不删除桌面原文件**。
- **系统卸载 / 手动清理**：安装版也可在 Windows「设置 → 应用」中卸载；便携版可先在托盘右键「安全退出」后直接删除所在文件夹。

---

## 🛠️ 开发者本地构建

- **环境要求**：Node.js >= 20、pnpm 11+、Rust 工具链、Visual Studio 2022 C++ Build Tools、WebView2 Runtime。

```powershell
pnpm install                      # 安装前端依赖
pnpm dev                          # 仅前端开发预览（内置 Mock 数据）
pnpm test                         # 运行前端单元测试
pnpm build                        # TypeScript 类型检查 + Vite 构建
pnpm tauri dev                    # 启动完整桌面应用开发模式
pnpm tauri build --bundles nsis   # 构建 Windows NSIS 安装包
```

---

<div align="center">
  <sub>基于 <a href="LICENSE">MIT License</a> 开源 · 用心打磨每一处 Windows 桌面体验</sub>
</div>
