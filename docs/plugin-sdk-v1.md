# StellarSDK v1 插件协议规范

星空工作台采用**分层双轨插件协议**：本地 `plugins/` 目录存放独立插件包，前端通过标准 `StellarSDK v1` 接口与内核通信，所有系统能力均受声明式权限门控，并运行在独立 Vue 错误边界（`WidgetErrorBoundary`）内。

---

## 1. 插件包目录结构

每个插件放在数据目录的 `plugins/<plugin-id>/` 下：

```text
plugins/com.stellar.icon-box/
├── manifest.json     # 插件元数据与权限声明（必填）
└── index.js          # ESM 前端入口（Phase 3 外部插件加载）
```

---

## 2. `manifest.json` 规范

```json
{
  "id": "com.stellar.icon-box",
  "name": "图标分类盒",
  "version": "1.0.0",
  "sdkVersion": "1.0",
  "type": "widget",
  "offlineCapable": true,
  "defaultSize": { "w": 4, "h": 4, "minW": 2, "minH": 2 },
  "permissions": ["desktop:read", "shell:open", "storage:local"]
}
```

### 字段说明

| 字段 | 类型 | 说明 |
| :--- | :--- | :--- |
| `id` | `string` | 反向域名唯一标识，例如 `com.example.clock` |
| `name` | `string` | 显示名称 |
| `version` | `string` | 语义化版本号 |
| `sdkVersion` | `"1.0"` | 目标 SDK 主版本，用于内核向后兼容 |
| `type` | `"widget" \| "extension"` | `widget` 渲染为画布卡片；`extension` 提供搜索源/命令/主题等扩展能力 |
| `offlineCapable` | `boolean` | 是否支持离线运行；为 `false` 时断网自动展示离线提示而不报错 |
| `defaultSize` | `{ w, h, minW?, minH? }` | 12 列网格画布下的默认宽高与最小尺寸 |
| `permissions` | `PluginPermission[]` | 运行所需的最小权限声明 |

---

## 3. 声明式权限列表

| 权限标识 | 能力说明 | 风险等级 |
| :--- | :--- | :--- |
| `desktop:read` | 只读获取桌面及外部引用条目列表 | 低 |
| `shell:open` | 请求内核通过 `ShellExecute` 启动程序、打开文件夹或 URL | 中 |
| `storage:local` | 读写当前插件专属的本地隔离存储空间 | 低 |
| `system:info` | 读取基础系统状态（在线状态、平台信息等） | 低 |
| `clipboard:read` | 读取系统剪贴板文本（需用户交互或显式授权） | 中 |
| `network:http` | 发起受控 HTTP/HTTPS 请求（离线时自动返回离线错误码） | 中 |
| `command:exec` | 受控执行用户白名单允许的本地脚本或命令 | 高（需二次确认） |

---

## 4. `StellarSDK` 前端接口定义

对应前端类型定义位于 [types.ts](../src/core/plugin-host/types.ts)：

```ts
export interface StellarSDK {
  readonly sdkVersion: '1.0';
  readonly pluginId: string;
  getDesktopItems(): Promise<DesktopItem[]>;
  launchItem(path: string, asAdmin?: boolean): Promise<void>;
  revealInExplorer(path: string): Promise<void>;
  storage: {
    get<T = unknown>(key: string): Promise<T | null>;
    set<T = unknown>(key: string, value: T): Promise<void>;
  };
}
```

## 5. 错误隔离约定

- 画布上的每个插件卡片均包裹在 `WidgetErrorBoundary.vue` 中，通过 Vue `onErrorCaptured` 拦截渲染与生命周期异常。
- 单个插件抛出异常时，仅在当前卡片位置显示错误提示与「重试」按钮，**严禁影响工作台主进程或其他卡片的正常使用**。
