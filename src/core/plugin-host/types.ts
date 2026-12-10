export type WorkbenchMode = 'desktop-pinned' | 'background-hidden';

export type DesktopSource = 'user_desktop' | 'public_desktop' | 'external_ref';

export interface DesktopItem {
  /** Canonical path or URL used as stable unique key */
  path: string;
  name: string;
  extension: string;
  source: DesktopSource;
  isDir: boolean;
  modifiedMs: number;
  alias?: string;
  iconDataUrl?: string;
}

export interface AutoRouteRule {
  id: string;
  name: string;
  enabled: boolean;
  extensions?: string[];
  keyword?: string;
  onlyDir?: boolean;
  targetBoxId: string;
}

export interface WorkbenchConfig {
  schemaVersion: number;
  mode: WorkbenchMode;
  hotkeyEnabled: boolean;
  hotkey: string;
  floatingBallEnabled: boolean;
  autoStart: boolean;
  restoreNativeIconsOnExit: boolean;
  autoRouteEnabled: boolean;
  autoRouteRules: AutoRouteRule[];
  useBuiltinBackdrop: boolean;
  showClock?: boolean;
  searchDirs?: string[];
}

export interface GridWidgetPlacement {
  id: string;
  pluginId: string;
  title: string;
  col: number;
  row: number;
  w: number;
  h: number;
  collapsed?: boolean;
  autoRollup?: boolean;
  viewMode?: 'grid' | 'list';
  isInbox?: boolean;
  itemPaths: string[];
}

export interface WorkspacePage {
  id: string;
  name: string;
  widgets: GridWidgetPlacement[];
}

export interface WorkspacesData {
  schemaVersion: number;
  activeWorkspaceId: string;
  workspaces: WorkspacePage[];
  itemAliases?: Record<string, string>;
  externalEntries?: DesktopItem[];
  seenPaths?: string[];
  pinnedPaths?: string[];
  launchCounts?: Record<string, number>;
  hiddenPaths?: string[];
}

export interface IndexedFile {
  path: string;
  name: string;
  extension: string;
  isDir: boolean;
  category: 'app' | 'doc' | 'folder' | 'file';
  parentDir: string;
  modifiedMs: number;
}

export interface IndexStats {
  totalFiles: number;
  indexing: boolean;
}

export interface DataPathsInfo {
  dataDir: string;
  isPortable: boolean;
}

export type PluginPermission =
  | 'desktop:read'
  | 'shell:open'
  | 'storage:local'
  | 'system:info'
  | 'clipboard:read'
  | 'network:http'
  | 'command:exec';

export interface PluginManifest {
  id: string;
  name: string;
  version: string;
  sdkVersion: '1.0';
  type: 'widget' | 'extension';
  offlineCapable: boolean;
  defaultSize: {
    w: number;
    h: number;
    minW?: number;
    minH?: number;
  };
  permissions: PluginPermission[];
}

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
