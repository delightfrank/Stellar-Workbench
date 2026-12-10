import type {
  DataPathsInfo,
  DesktopItem,
  WorkbenchConfig,
  WorkbenchMode,
  WorkspacesData,
} from '@/core/plugin-host/types';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function invokeTauri<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

const DEFAULT_CONFIG: WorkbenchConfig = {
  schemaVersion: 3,
  mode: 'desktop-pinned',
  hotkeyEnabled: true,
  hotkey: 'Alt+Space',
  floatingBallEnabled: true,
  autoStart: false,
  restoreNativeIconsOnExit: true,
  autoRouteEnabled: true,
  autoRouteRules: [
    {
      id: 'rule-dev',
      name: '开发与工程',
      enabled: true,
      keyword: 'code|pycharm|git|sourcetree|arduino|keil|ccs|altium|autocad|solidworks|freecad|matlab|proteus|multisim|eda|嘉立创|vmware|mobaxterm|winscp|trae|antigravity|opencode|bambu|creality|串口|xcom|vofa|serial|isp|mcu|aurix|memtool|hmi|guider|sldprt|程序|开发|编程|python|node|docker|zcode|balena|raspberry',
      targetBoxId: 'box-dev',
    },
    {
      id: 'rule-games',
      name: '游戏与影音',
      enabled: true,
      keyword: 'steam|epic|wegame|5e|完美世界|明日方舟|鹰角|minecraft|plain craft|加速器|watt toolkit|wallpaper|音乐|obs|kook|oopz|game|游戏|网易云|bilibili|potplayer|maa',
      targetBoxId: 'box-games',
    },
    {
      id: 'rule-office',
      name: '社交与办公',
      enabled: true,
      keyword: '微信|wechat|qq|edge|chrome|firefox|网盘|翻译|豆包|gemini|deepseek|夸克|学习通|pdf|word|excel|ppt|wps|todesk|向日葵|vnc|大学|文件|笔记|notion|obsidian|飞书|钉钉|腾讯会议|格式工厂',
      targetBoxId: 'box-office',
    },
    {
      id: 'rule-docs',
      name: '文档资料',
      enabled: true,
      extensions: ['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'md', 'csv', 'json', 'wps', 'et', 'dps', 'sldprt'],
      targetBoxId: 'box-office',
    },
    {
      id: 'rule-apps',
      name: '系统与工具',
      enabled: true,
      extensions: ['lnk', 'exe', 'msi', 'bat', 'cmd', 'appref-ms', 'url'],
      targetBoxId: 'box-apps',
    },
    {
      id: 'rule-folders',
      name: '桌面文件夹',
      enabled: true,
      onlyDir: true,
      targetBoxId: 'box-office',
    },
  ],
  useBuiltinBackdrop: false,
};

const DEFAULT_WORKSPACES: WorkspacesData = {
  schemaVersion: 3,
  activeWorkspaceId: 'ws-main',
  itemAliases: {},
  externalEntries: [],
  seenPaths: [],
  workspaces: [
    {
      id: 'ws-main',
      name: '主星域',
      widgets: [
        {
          id: 'box-dev',
          pluginId: 'com.stellar.icon-box',
          title: '开发与工程',
          col: 1,
          row: 1,
          w: 6,
          h: 5,
          viewMode: 'grid',
          itemPaths: [],
        },
        {
          id: 'box-office',
          pluginId: 'com.stellar.icon-box',
          title: '社交与办公',
          col: 7,
          row: 1,
          w: 6,
          h: 5,
          viewMode: 'grid',
          itemPaths: [],
        },
        {
          id: 'box-games',
          pluginId: 'com.stellar.icon-box',
          title: '游戏与影音',
          col: 1,
          row: 6,
          w: 4,
          h: 4,
          viewMode: 'grid',
          itemPaths: [],
        },
        {
          id: 'box-apps',
          pluginId: 'com.stellar.icon-box',
          title: '系统与工具',
          col: 5,
          row: 6,
          w: 5,
          h: 4,
          viewMode: 'grid',
          itemPaths: [],
        },
        {
          id: 'box-inbox',
          pluginId: 'com.stellar.icon-box',
          title: '星尘收件箱',
          col: 10,
          row: 6,
          w: 3,
          h: 4,
          viewMode: 'grid',
          isInbox: true,
          itemPaths: [],
        },
      ],
    },
    {
      id: 'ws-dev',
      name: '开发星域',
      widgets: [
        {
          id: 'box-dev-tools',
          pluginId: 'com.stellar.icon-box',
          title: '开发工具',
          col: 1,
          row: 1,
          w: 6,
          h: 6,
          viewMode: 'grid',
          itemPaths: [],
        },
      ],
    },
  ],
};

const MOCK_ITEMS: DesktopItem[] = [
  {
    path: 'C:\\Users\\Demo\\Desktop\\Visual Studio Code.lnk',
    name: 'Visual Studio Code',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: Date.now() - 3600_000,
  },
  {
    path: 'C:\\Users\\Public\\Desktop\\Microsoft Edge.lnk',
    name: 'Microsoft Edge',
    extension: 'lnk',
    source: 'public_desktop',
    isDir: false,
    modifiedMs: Date.now() - 7200_000,
  },
  {
    path: 'C:\\Users\\Demo\\Desktop\\微信.lnk',
    name: '微信',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: Date.now() - 5400_000,
  },
  {
    path: 'C:\\Users\\Demo\\Desktop\\项目规划.md',
    name: '项目规划.md',
    extension: 'md',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: Date.now() - 1800_000,
  },
  {
    path: 'C:\\Users\\Demo\\Desktop\\工作资料',
    name: '工作资料',
    extension: '',
    source: 'user_desktop',
    isDir: true,
    modifiedMs: Date.now() - 86400_000,
  },
  {
    path: 'https://github.com',
    name: 'GitHub',
    extension: 'url',
    source: 'external_ref',
    isDir: false,
    modifiedMs: Date.now() - 900_000,
  },
];

const LS_CONFIG_KEY = 'stellar_workbench_config_v1';
const LS_WORKSPACES_KEY = 'stellar_workbench_workspaces_v1';

export const tauriBridge = {
  async scanDesktopItems(): Promise<DesktopItem[]> {
    if (isTauriRuntime()) {
      return invokeTauri<DesktopItem[]>('scan_desktop_items');
    }
    return MOCK_ITEMS;
  },

  async getItemIcons(
    items: Array<{ path: string; modifiedMs: number }>,
  ): Promise<Record<string, string>> {
    if (isTauriRuntime()) {
      return invokeTauri<Record<string, string>>('get_item_icons', { items });
    }
    return {};
  },

  async onDesktopChanged(cb: () => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen('stellar://desktop-changed', () => cb());
    }
    return () => {};
  },

  async getAutostart(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('get_autostart');
    }
    return false;
  },

  async setAutostart(enabled: boolean): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('set_autostart', { enabled });
    }
  },

  async launchItem(path: string, asAdmin = false): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('launch_item', { path, asAdmin });
      return;
    }
    console.info('[Mock] launchItem:', { path, asAdmin });
  },

  async revealInExplorer(path: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('reveal_in_explorer', { path });
      return;
    }
    console.info('[Mock] revealInExplorer:', path);
  },

  async toggleWorkbench(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('toggle_workbench');
    }
    return true;
  },

  async dropWorkbench(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('drop_workbench');
    }
  },

  async setWorkbenchMode(mode: WorkbenchMode): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('set_workbench_mode', { mode });
    }
  },

  async setFloatingBallVisible(visible: boolean): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('set_floating_ball_visible', { visible });
    }
  },

  async snapFloatingBallToEdge(): Promise<'left' | 'right'> {
    if (isTauriRuntime()) {
      const side = await invokeTauri<string>('snap_floating_ball_to_edge');
      return side === 'right' ? 'right' : 'left';
    }
    return 'left';
  },

  async updateGlobalHotkey(enabled: boolean, hotkey: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('update_global_hotkey', { enabled, hotkey });
    }
  },

  async onElevationChanged(cb: (elevated: boolean) => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<boolean>('stellar://elevation-changed', (ev) => cb(Boolean(ev.payload)));
    }
    return () => {};
  },

  async toggleNativeDesktopIcons(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('toggle_native_desktop_icons');
    }
    return true;
  },

  async loadConfig(): Promise<WorkbenchConfig> {
    if (isTauriRuntime()) {
      return invokeTauri<WorkbenchConfig>('load_config');
    }
    const raw = localStorage.getItem(LS_CONFIG_KEY);
    return raw ? (JSON.parse(raw) as WorkbenchConfig) : structuredClone(DEFAULT_CONFIG);
  },

  async saveConfig(config: WorkbenchConfig): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('save_config', { config });
      return;
    }
    localStorage.setItem(LS_CONFIG_KEY, JSON.stringify(config));
  },

  async loadWorkspaces(): Promise<WorkspacesData> {
    if (isTauriRuntime()) {
      return invokeTauri<WorkspacesData>('load_workspaces');
    }
    const raw = localStorage.getItem(LS_WORKSPACES_KEY);
    return raw ? (JSON.parse(raw) as WorkspacesData) : structuredClone(DEFAULT_WORKSPACES);
  },

  async saveWorkspaces(data: WorkspacesData): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('save_workspaces', { data });
      return;
    }
    localStorage.setItem(LS_WORKSPACES_KEY, JSON.stringify(data));
  },

  async getDataPaths(): Promise<DataPathsInfo> {
    if (isTauriRuntime()) {
      return invokeTauri<DataPathsInfo>('get_data_paths');
    }
    return { dataDir: '%APPDATA%\\StellarWorkbench (Browser Mock)', isPortable: false };
  },

  async exportBackupJson(): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('export_backup_json');
    }
    const [config, workspaces] = await Promise.all([this.loadConfig(), this.loadWorkspaces()]);
    return JSON.stringify(
      { schemaVersion: 1, exportedAtMs: Date.now(), config, workspaces },
      null,
      2,
    );
  },

  async importBackupJson(rawJson: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('import_backup_json', { rawJson });
      return;
    }
    const parsed = JSON.parse(rawJson) as {
      config?: WorkbenchConfig;
      workspaces?: WorkspacesData;
    };
    if (parsed.config) await this.saveConfig(parsed.config);
    if (parsed.workspaces) await this.saveWorkspaces(parsed.workspaces);
  },

  async showOrbContextMenu(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('show_orb_context_menu');
    }
  },

  async quitApp(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('quit_app');
    }
  },
};
