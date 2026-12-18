import type {
  ComPortEntry,
  DataPathsInfo,
  DesktopItem,
  ExternalPluginMeta,
  ExternalWindowInfo,
  FilePreviewData,
  IndexedFile,
  IndexStats,
  MonitorInfo,
  PortEntry,
  ScriptRunOutput,
  WebEntryMeta,
  SystemMetrics,
  WorkbenchConfig,
  WorkspacesData,
  MediaSessionInfo,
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
  schemaVersion: 4,
  hotkeyEnabled: true,
  hotkey: 'Alt+Space',
  floatingBallEnabled: true,
  autoStart: false,
  hideNativeIconsOnStart: true,
  fullscreenQuietMode: true,
  dailyAutoSnapshot: true,
  restoreNativeIconsOnExit: true,
  autoRouteEnabled: true,
  showClock: true,
  autoRouteRules: [
    {
      id: 'rule-folders',
      name: '桌面文件夹',
      enabled: true,
      onlyDir: true,
      targetBoxId: 'box-quick-files',
    },
    {
      id: 'rule-cad3d',
      name: '3D 建模与打印',
      enabled: true,
      keyword: 'solidworks|autocad|freecad|bambu|bambu studio|creality|blender|maya|rhino|sketchup|fusion 360|cura|prusaslicer|zbrush|cinema 4d|c4d|3ds max',
      targetBoxId: 'box-cad3d',
    },
    {
      id: 'rule-embedded',
      name: '嵌入式与硬件 EDA',
      enabled: true,
      keyword: 'keil|altium|嘉立创|lceda|proteus|multisim|arduino|aurix|memtool|stm32|cubeide|cubemx|esp-idf|j-link|st-link|串口|xcom|vofa|sscom|hmi|guider|逐飞|上位机|raspberry|balena|matlab|labview|kicad',
      targetBoxId: 'box-embedded',
    },
    {
      id: 'rule-coding',
      name: '编程与 AI 开发',
      enabled: true,
      keyword: 'visual studio|vs code|vscode|android studio|pycharm|git|github|sourcetree|trae|antigravity|opencode|zcode|python|nodejs|docker|intellij|idea|webstorm|cursor|windsurf|clion|goland|datagrip|postman|apifox|navicat|dbeaver|finalshell|xshell|mobaxterm',
      targetBoxId: 'box-coding',
    },
    {
      id: 'rule-games',
      name: '游戏与启动器',
      enabled: true,
      keyword: 'steam|steam://|epic games|wegame|5e|完美世界|明日方舟|鹰角|hmcl|minecraft|plain craft|pcl|maa|genshin|原神|崩坏|星穹铁道|绝区零|鸣潮|英雄联盟|lol|valorant|无畏契约|battle.net|战网|ubisoft|ea app|xbox',
      targetBoxId: 'box-games',
    },
    {
      id: 'rule-media',
      name: '影音与辅助',
      enabled: true,
      keyword: '加速器|uu加速器|雷神|watt toolkit|wallpaper|音乐|obs|obs studio|kook|oopz|discord|网易云|qq音乐|酷狗|酷我|bilibili|哔哩哔哩|potplayer|spotify|vlc|格式工厂|剪映|premiere|photoshop|lightroom|after effects|davinci|sunshine|moonlight',
      targetBoxId: 'box-media',
    },
    {
      id: 'rule-daily',
      name: '日常通讯与 AI',
      enabled: true,
      keyword: '微信|wechat|qq|tim|edge|chrome|firefox|arc|brave|豆包|gemini|deepseek|chatgpt|claude|kimi|夸克|学习通|网盘|百度网盘|阿里云盘|夸克网盘|翻译|deepl|飞书|钉钉|企业微信|腾讯会议|notion|obsidian|typora|wps|office|word|excel|powerpoint',
      targetBoxId: 'box-daily',
    },
    {
      id: 'rule-docs',
      name: '文档与压缩包',
      enabled: true,
      extensions: ['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'md', 'csv', 'json', 'wps', 'et', 'dps', 'zip', 'rar', '7z', 'tar', 'gz'],
      targetBoxId: 'box-docs',
    },
    {
      id: 'rule-sys',
      name: '系统与工具',
      enabled: true,
      keyword: '向日葵|todesk|rustdesk|teamviewer|anydesk|everything|listary|7-zip|winrar|bandizip|clash|v2ray|mihomo|flclash|utools|powertoys|snipaste|pixpin|sharex|geek|dism|rufus|cpu-z|gpu-z|hwinfo|aida64|图吧工具箱|火绒|卡巴斯基|任务管理器|控制面板|terminal|powershell|wt',
      targetBoxId: 'box-sys',
    },
  ],
  searchDirs: [],
};

const DEFAULT_WORKSPACES: WorkspacesData = {
  schemaVersion: 4,
  activeWorkspaceId: 'ws-home',
  itemAliases: {},
  externalEntries: [],
  seenPaths: [],
  pinnedPaths: [],
  launchCounts: {},
  hiddenPaths: [],
  workspaces: [
    {
      id: 'ws-home',
      name: '星穹首页',
      widgets: [
        { id: 'box-daily', pluginId: 'com.stellar.icon-box', title: '日常与 AI', col: 1, row: 1, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-quick-files', pluginId: 'com.stellar.icon-box', title: '常用目录与文件', col: 7, row: 1, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-inbox', pluginId: 'com.stellar.icon-box', title: '星尘收件箱', col: 9, row: 5, w: 4, h: 3, viewMode: 'grid', autoRollup: false, isInbox: true, itemPaths: [] },
      ],
    },
    {
      id: 'ws-engineering',
      name: '工程星域',
      widgets: [
        { id: 'box-coding', pluginId: 'com.stellar.icon-box', title: '编程与 AI 开发', col: 1, row: 1, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-embedded', pluginId: 'com.stellar.icon-box', title: '嵌入式与硬件 EDA', col: 7, row: 1, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-cad3d', pluginId: 'com.stellar.icon-box', title: '3D 建模与打印', col: 1, row: 5, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-sys', pluginId: 'com.stellar.icon-box', title: '系统与远程工具', col: 7, row: 5, w: 6, h: 4, viewMode: 'grid', autoRollup: false, itemPaths: [] },
      ],
    },
    {
      id: 'ws-fun',
      name: '娱乐星域',
      widgets: [
        { id: 'box-games', pluginId: 'com.stellar.icon-box', title: '游戏与启动器', col: 1, row: 1, w: 7, h: 5, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-media', pluginId: 'com.stellar.icon-box', title: '影音与辅助', col: 8, row: 1, w: 5, h: 5, viewMode: 'grid', autoRollup: false, itemPaths: [] },
      ],
    },
    {
      id: 'ws-files',
      name: '资料星域',
      widgets: [
        { id: 'box-folders', pluginId: 'com.stellar.icon-box', title: '文件夹直达', col: 1, row: 1, w: 6, h: 5, viewMode: 'grid', autoRollup: false, itemPaths: [] },
        { id: 'box-docs', pluginId: 'com.stellar.icon-box', title: '文档与工程文件', col: 7, row: 1, w: 6, h: 5, viewMode: 'grid', autoRollup: false, itemPaths: [] },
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

  async inspectExternalPaths(paths: string[]): Promise<DesktopItem[]> {
    if (isTauriRuntime()) {
      return invokeTauri<DesktopItem[]>('inspect_external_paths', { paths });
    }
    return [];
  },

  async onExternalDragDrop(
    cb: (ev: { type: 'enter' | 'over' | 'drop' | 'leave'; paths?: string[]; x?: number; y?: number }) => void,
  ): Promise<() => void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      return getCurrentWindow().onDragDropEvent((event) => {
        const p = event.payload;
        if (p.type === 'enter' || p.type === 'over') {
          cb({ type: p.type, x: p.position.x, y: p.position.y, paths: 'paths' in p ? p.paths : undefined });
        } else if (p.type === 'drop') {
          cb({ type: 'drop', x: p.position.x, y: p.position.y, paths: p.paths });
        } else {
          cb({ type: 'leave' });
        }
      });
    }
    return () => {};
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

  async moveToRecycleBin(path: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('move_to_recycle_bin', { path });
      return;
    }
    console.info('[Mock] moveToRecycleBin:', path);
  },

  async rebuildFileIndex(dirs: string[]): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('rebuild_file_index', { dirs });
    }
  },

  async searchIndexedFiles(
    query: string,
    category = 'all',
    limit = 40,
  ): Promise<IndexedFile[]> {
    if (isTauriRuntime()) {
      return invokeTauri<IndexedFile[]>('search_indexed_files', { query, category, limit });
    }
    const q = query.trim().toLowerCase();
    if (!q) return [];
    return MOCK_ITEMS.filter((i) => i.name.toLowerCase().includes(q)).map((i) => ({
      path: i.path,
      name: i.name,
      extension: i.extension,
      isDir: i.isDir,
      category: i.isDir ? 'folder' : 'app',
      parentDir: 'C:\\Users\\Demo\\Desktop',
      modifiedMs: i.modifiedMs,
    }));
  },

  async getIndexStats(): Promise<IndexStats> {
    if (isTauriRuntime()) {
      return invokeTauri<IndexStats>('get_index_stats');
    }
    return { totalFiles: MOCK_ITEMS.length, indexing: false, version: 1 };
  },

  async getRecentFiles(limit = 25): Promise<IndexedFile[]> {
    if (isTauriRuntime()) {
      return invokeTauri<IndexedFile[]>('get_recent_files', { limit });
    }
    return [];
  },

  async runSystemAction(action: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('run_system_action', { action });
    }
  },

  async onConfigUpdated(cb: (cfg: WorkbenchConfig) => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<WorkbenchConfig>('stellar://config-updated', (ev) => cb(ev.payload));
    }
    return () => {};
  },

  async onOpenAiAssistant(cb: () => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen('stellar://open-ai-assistant', () => cb());
    }
    return () => {};
  },

  async getIndexedFilesSnapshot(limit = 10_000): Promise<IndexedFile[]> {
    if (isTauriRuntime()) {
      return invokeTauri<IndexedFile[]>('get_indexed_files_snapshot', { limit });
    }
    return [];
  },

  async pickPathDialog(pickFolder: boolean): Promise<string | null> {
    if (isTauriRuntime()) {
      return invokeTauri<string | null>('pick_path_dialog', { pickFolder });
    }
    return null;
  },

  async getSystemMetrics(): Promise<SystemMetrics> {
    if (isTauriRuntime()) {
      return invokeTauri<SystemMetrics>('get_system_metrics');
    }
    return {
      cpuPercent: 18.4,
      memUsedGb: 8.6,
      memTotalGb: 16.0,
      memPercent: 54,
      disks: [{ drive: 'C:', freeGb: 128.5, totalGb: 512.0, usedPercent: 75 }],
    };
  },

  async readClipboardText(): Promise<[number, string] | null> {
    if (isTauriRuntime()) {
      return invokeTauri<[number, string] | null>('read_clipboard_text');
    }
    return null;
  },

  async writeClipboardText(text: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('write_clipboard_text', { text });
    } else if (navigator.clipboard) {
      await navigator.clipboard.writeText(text);
    }
  },

  async listExternalPlugins(): Promise<ExternalPluginMeta[]> {
    if (isTauriRuntime()) {
      return invokeTauri<ExternalPluginMeta[]>('list_external_plugins');
    }
    return [];
  },

  async loadExternalPluginCode(pluginId: string): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('load_external_plugin_code', { pluginId });
    }
    return '';
  },

  async pluginStorageGet<T = unknown>(pluginId: string, key: string): Promise<T | null> {
    if (isTauriRuntime()) {
      return invokeTauri<T | null>('plugin_storage_get', { pluginId, key });
    }
    const raw = localStorage.getItem(`sw_plugin_${pluginId}_${key}`);
    return raw ? (JSON.parse(raw) as T) : null;
  },

  async pluginStorageSet<T = unknown>(pluginId: string, key: string, value: T): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('plugin_storage_set', { pluginId, key, value });
      return;
    }
    localStorage.setItem(`sw_plugin_${pluginId}_${key}`, JSON.stringify(value));
  },

  async openPluginsFolder(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('open_plugins_folder');
    }
  },

  async createExternalPluginTemplate(
    pluginId: string,
    name: string,
    description: string,
  ): Promise<ExternalPluginMeta> {
    if (isTauriRuntime()) {
      return invokeTauri<ExternalPluginMeta>('create_external_plugin_template', {
        pluginId,
        name,
        description,
      });
    }
    throw new Error('需要在桌面端运行环境创建插件模板');
  },

  async importExternalPluginZip(zipPath: string): Promise<ExternalPluginMeta> {
    if (isTauriRuntime()) {
      return invokeTauri<ExternalPluginMeta>('import_external_plugin_zip', { zipPath });
    }
    throw new Error('需要在桌面端运行环境导入插件包');
  },

  async uninstallExternalPlugin(pluginId: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('uninstall_external_plugin', { pluginId });
    }
  },

  async listExternalWindows(): Promise<ExternalWindowInfo[]> {
    if (isTauriRuntime()) {
      return invokeTauri<ExternalWindowInfo[]>('list_external_windows');
    }
    return [];
  },

  async controlExternalWindow(hwnd: number, action: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('control_external_window', { hwnd, action });
    }
  },

  async previewFileQuick(path: string): Promise<FilePreviewData> {
    if (isTauriRuntime()) {
      return invokeTauri<FilePreviewData>('preview_file_quick', { path });
    }
    return {
      kind: 'text',
      name: path.split(/[\\/]/).pop() || path,
      path,
      sizeBytes: 128,
      textContent: '// Mock preview content',
      truncated: false,
    };
  },

  async copyFilesToClipboard(paths: string[]): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('copy_files_to_clipboard', { paths });
    }
  },

  async runCustomScript(
    command: string,
    cwd: string | null,
    detachTerminal: boolean,
  ): Promise<ScriptRunOutput> {
    if (isTauriRuntime()) {
      return invokeTauri<ScriptRunOutput>('run_custom_script', {
        command,
        cwd,
        detachTerminal,
      });
    }
    return { stdout: '[Mock] OK', stderr: '', exitCode: 0, durationMs: 12 };
  },

  async listTcpPorts(): Promise<PortEntry[]> {
    if (isTauriRuntime()) {
      return invokeTauri<PortEntry[]>('list_tcp_ports');
    }
    return [];
  },

  async listComPorts(): Promise<ComPortEntry[]> {
    if (isTauriRuntime()) {
      return invokeTauri<ComPortEntry[]>('list_com_ports');
    }
    return [];
  },

  async killProcessByPid(pid: number): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('kill_process_by_pid', { pid });
    }
  },

  async toggleWorkbench(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('toggle_workbench');
    }
    return true;
  },

  async hideWorkbench(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('hide_workbench');
    }
  },

  async dropWorkbench(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('drop_workbench');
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

  async getOrbDragAnchor(): Promise<[number, number, number, number]> {
    if (isTauriRuntime()) {
      return invokeTauri<[number, number, number, number]>('get_orb_drag_anchor');
    }
    return [0, 0, 0, 0];
  },

  async moveOrbToCursor(offsetX: number, offsetY: number): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('move_orb_to_cursor', { offsetX, offsetY });
    }
  },

  async setOrbDockState(tucked: boolean, savePos = false): Promise<'left' | 'right'> {
    if (isTauriRuntime()) {
      const side = await invokeTauri<string>('set_orb_dock_state', { tucked, savePos });
      return side === 'right' ? 'right' : 'left';
    }
    return 'right';
  },

  async isCursorOverOrb(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('is_cursor_over_orb');
    }
    return false;
  },

  async listMonitors(): Promise<MonitorInfo[]> {
    if (isTauriRuntime()) {
      return invokeTauri<MonitorInfo[]>('list_monitors');
    }
    return [{ index: 0, name: '主显示器', width: 1920, height: 1080, isPrimary: true }];
  },

  async moveWorkbenchToMonitor(monitorIndex: number | null): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('move_workbench_to_monitor', { monitorIndex });
    }
  },

  async fetchWebEntryMeta(url: string): Promise<WebEntryMeta> {
    if (isTauriRuntime()) {
      return invokeTauri<WebEntryMeta>('fetch_web_entry_meta', { url });
    }
    return { title: url, iconDataUrl: null };
  },

  async readLocalImageDataUrl(path: string): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('read_local_image_data_url', { path });
    }
    return '';
  },

  async updateGlobalHotkey(enabled: boolean, hotkey: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('update_global_hotkey', { enabled, hotkey });
    }
  },

  async onElevationChanged(
    cb: (payload: { elevated: boolean; openPalette: boolean }) => void,
  ): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<boolean | { elevated: boolean; openPalette: boolean }>(
        'stellar://elevation-changed',
        (ev) => {
          if (typeof ev.payload === 'boolean') {
            cb({ elevated: ev.payload, openPalette: false });
          } else {
            cb({
              elevated: Boolean(ev.payload?.elevated),
              openPalette: Boolean(ev.payload?.openPalette),
            });
          }
        },
      );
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

  async listDirectoryEntries(dirPath: string): Promise<DesktopItem[]> {
    if (isTauriRuntime()) {
      return invokeTauri<DesktopItem[]>('list_directory_entries', { dirPath });
    }
    return [];
  },

  async getMediaSession(): Promise<MediaSessionInfo | null> {
    if (isTauriRuntime()) {
      return invokeTauri<MediaSessionInfo | null>('get_media_session');
    }
    return null;
  },

  async sendMediaCommand(action: 'play_pause' | 'next' | 'prev'): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('send_media_command', { action });
    }
  },

  async emptyRecycleBin(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('empty_recycle_bin');
    }
  },

  async syncWatchedFolders(paths: string[]): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('sync_watched_folders', { paths });
    }
  },

  async onFolderChanged(cb: (dirPath: string) => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<string>('stellar://folder-changed', (ev) => cb(ev.payload));
    }
    return () => {};
  },

  async readClipboardImage(): Promise<{
    seq: number;
    filePath: string;
    thumbDataUrl: string;
  } | null> {
    if (isTauriRuntime()) {
      return invokeTauri<{ seq: number; filePath: string; thumbDataUrl: string } | null>(
        'read_clipboard_image',
      );
    }
    return null;
  },

  async writeClipboardImage(filePath: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('write_clipboard_image', { filePath });
    }
  },

  async downloadAndApplyUpdate(
    urls: string[],
    isPortable: boolean,
    version: string,
    expectedSha256?: string,
  ): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('download_and_apply_update', {
        urls,
        isPortable,
        version,
        expectedSha256: expectedSha256 ?? null,
      });
    }
  },

  async onUpdateProgress(
    cb: (payload: {
      stage: string;
      percent: number;
      downloadedBytes: number;
      totalBytes: number;
      sourceLabel: string;
      message: string;
    }) => void,
  ): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<{
        stage: string;
        percent: number;
        downloadedBytes: number;
        totalBytes: number;
        sourceLabel: string;
        message: string;
      }>('stellar://update-progress', (ev) => cb(ev.payload));
    }
    return () => {};
  },

  async isProcessElevated(): Promise<boolean> {
    if (isTauriRuntime()) {
      return invokeTauri<boolean>('is_process_elevated');
    }
    return false;
  },

  async relaunchNonElevated(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('relaunch_non_elevated');
    }
  },

  async healWindowBounds(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('heal_window_bounds');
    }
  },

  async onDisplayTopologyChanged(cb: () => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import('@tauri-apps/api/event');
      return listen<void>('stellar://display-topology-changed', () => cb());
    }
    return () => {};
  },

  async exportDiagnosticBundle(): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('export_diagnostic_bundle');
    }
    throw new Error('仅支持桌面端导出诊断包');
  },

  async getCacheStats(): Promise<{
    iconCacheBytes: number;
    clipboardCacheBytes: number;
    totalFiles: number;
  }> {
    if (isTauriRuntime()) {
      return invokeTauri('get_cache_stats');
    }
    return { iconCacheBytes: 0, clipboardCacheBytes: 0, totalFiles: 0 };
  },

  async clearAppCaches(): Promise<number> {
    if (isTauriRuntime()) {
      return invokeTauri<number>('clear_app_caches');
    }
    return 0;
  },

  async getInstallMode(): Promise<{
    mode: 'installed' | 'portable' | 'standalone';
    exeDir: string;
    dataDir: string;
    hasUninstaller: boolean;
  }> {
    if (isTauriRuntime()) {
      return invokeTauri('get_install_mode');
    }
    return { mode: 'standalone', exeDir: '.', dataDir: '.', hasUninstaller: false };
  },

  async uninstallWorkbench(deleteUserData: boolean): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('uninstall_workbench', { deleteUserData });
    }
  },

  async listSnapshotBackups(): Promise<
    Array<{ filename: string; createdAtMs: number; sizeBytes: number }>
  > {
    if (isTauriRuntime()) {
      return invokeTauri('list_snapshot_backups');
    }
    return [];
  },

  async createSnapshotBackup(): Promise<{
    filename: string;
    createdAtMs: number;
    sizeBytes: number;
  }> {
    if (isTauriRuntime()) {
      return invokeTauri('create_snapshot_backup');
    }
    throw new Error('仅支持桌面端创建快照');
  },

  async restoreSnapshotBackup(filename: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('restore_snapshot_backup', { filename });
    }
  },

  async deleteSnapshotBackup(filename: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('delete_snapshot_backup', { filename });
    }
  },

  async checkRecoveryPrompt(): Promise<{
    filename: string;
    createdAtMs: number;
    sizeBytes: number;
  } | null> {
    if (isTauriRuntime()) {
      return invokeTauri('check_recovery_prompt');
    }
    return null;
  },

  async dismissRecoveryPrompt(): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri<void>('dismiss_recovery_prompt');
    }
  },

  async transferFilesToFolder(
    sourcePaths: string[],
    targetDir: string,
    mode: 'copy' | 'move',
  ): Promise<number> {
    if (isTauriRuntime()) {
      return invokeTauri<number>('transfer_files_to_folder', { sourcePaths, targetDir, mode });
    }
    return 0;
  },

  async exportMigrationBundle(): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('export_migration_bundle');
    }
    throw new Error('仅支持桌面端导出迁移包');
  },

  async importMigrationBundle(rawJson: string): Promise<{
    workspacesCount: number;
    keptWebEntries: number;
    filteredLocalPaths: number;
  }> {
    if (isTauriRuntime()) {
      return invokeTauri('import_migration_bundle', { rawJson });
    }
    throw new Error('仅支持桌面端导入迁移包');
  },
};
