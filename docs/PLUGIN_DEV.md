# ✦ 星空工作台（Stellar Workbench）外部插件开发指南

星空工作台支持通过 `plugins/` 目录热插拔外部 ES Module 小组件，无需重新编译主程序即可加载运行，并支持接入 **AI 工作台操控 Agent**。

---

## 1. 快速开始

1. 打开工作台右上角 **「＋ 星域组装中心」**。
2. 在 **「外部插件 (plugins/)」** 区域点击 **「＋ 新建模板」**，填入插件 ID（如 `com.custom.hello`）与名称，点击「生成模板」。
3. 点击 **「📂 打开 plugins/ 目录」** 即可看到生成的插件文件夹，包含两个文件：
   - `manifest.json`：插件元信息、权限声明与 AI 能力清单
   - `index.js`：前端渲染入口（导出 `mount(container, sdk)`）

---

## 2. 目录结构与打包导入

```text
plugins/
└── com.custom.hello/
    ├── manifest.json
    └── index.js
```

将 `com.custom.hello/` 压缩为 `.zip`（支持根目录直接放 `manifest.json` 或包一层同名文件夹），即可在 **「星域组装中心」→「📦 导入 .zip」** 一键安装。

---

## 3. `manifest.json` 字段说明

```json
{
  "id": "com.custom.hello",
  "name": "我的效率小组件",
  "version": "1.0.0",
  "sdkVersion": "1.0",
  "type": "widget",
  "offlineCapable": true,
  "description": "插件简介",
  "defaultSize": { "w": 4, "h": 3 },
  "permissions": ["storage:local"],
  "agentTools": [
    {
      "name": "say_hello",
      "description": "向插件发送问候语并更新显示",
      "risk": "safe",
      "paramsHint": "{\"message\":\"你好\"}"
    }
  ]
}
```

### 可用权限（`permissions`）
- `storage:local`：读写本插件专属的本地 JSON 存储（`sdk.storage.get/set`）
- `desktop:read`：只读获取当前桌面扫描到的软件/文件列表（`sdk.getDesktopItems`）
- `shell:open`：启动软件/文件或在资源管理器中定位（`sdk.launchItem` / `sdk.revealInExplorer`）

### AI 能力声明（`agentTools`）
- `name`：能力名称（工作台会注册为 `<pluginId>.<name>`）
- `description`：给 AI 助手阅读的能力说明
- `risk`：`"safe"`（自动执行）或 `"confirm"`（弹出确认卡片后再执行；未声明时默认 `"confirm"`）
- `paramsHint`：JSON 参数示例

---

## 4. `StellarSDK` API 参考

```js
export async function mount(container, sdk) {
  // 1. 本地持久化存储（需 storage:local 权限）
  const saved = await sdk.storage.get('key');
  await sdk.storage.set('key', { count: 1 });

  // 2. 读取桌面项目与启动（需 desktop:read / shell:open 权限）
  const items = await sdk.getDesktopItems();
  // await sdk.launchItem(items[0].path, false);
  // await sdk.revealInExplorer(items[0].path);

  // 3. 注册 AI 可调用能力（需在 manifest.json 的 agentTools 中声明）
  sdk.registerAgentTool?.('say_hello', async (args) => {
    return `收到消息：${args.message}`;
  });
}
```
