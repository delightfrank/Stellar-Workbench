export type DesktopSource = 'user_desktop' | 'public_desktop' | 'external_ref' | 'folder_map';

export interface DesktopItem {
  /** Canonical path or URL used as stable unique key */
  path: string;
  name: string;
  extension: string;
  source: DesktopSource;
  isDir: boolean;
  modifiedMs: number;
  targetPath?: string;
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

export type ThemeId =
  | 'starlight-mist'
  | 'aurora-cyan'
  | 'warm-amber'
  | 'frost-light'
  | 'midnight-obsidian'
  | 'frosted-slate';
export type IconSizePreset = 'compact' | 'standard' | 'large';
export type FontScalePreset = 'small' | 'standard' | 'large';
export type OrbStylePreset = 'orb' | 'pill' | 'cpu-ring';
export type WorkbenchMode = 'glass' | 'stellar';
export type StellarWallpaperId = 'milky-way' | 'orion-nebula' | 'polar-cosmos' | 'system';

export interface WorkflowScene {
  id: string;
  name: string;
  icon: string;
  targets: string[];
}

export interface WorkbenchConfig {
  schemaVersion: number;
  hotkeyEnabled: boolean;
  hotkey: string;
  floatingBallEnabled: boolean;
  autoStart: boolean;
  hideNativeIconsOnStart?: boolean;
  fullscreenQuietMode?: boolean;
  dailyAutoSnapshot?: boolean;
  restoreNativeIconsOnExit: boolean;
  autoRouteEnabled: boolean;
  autoRouteRules: AutoRouteRule[];
  showClock?: boolean;
  showDock?: boolean;
  searchDirs?: string[];
  themeId?: ThemeId;
  glassOpacity?: number;
  glassBlur?: number;
  iconSize?: IconSizePreset;
  orbX?: number;
  orbY?: number;
  orbSide?: string;
  wallpaperDim?: number;
  cardRadius?: number;
  cardShadow?: number;
  dockShadow?: number;
  fontScale?: FontScalePreset;
  orbStyle?: OrbStylePreset;
  aiEnabled?: boolean;
  privacyPin?: string;
  preferredMonitorIndex?: number | null;
  onboardingCompleted?: boolean;
  minimalChrome?: boolean;
  starfieldEnabled?: boolean;
  starfieldIntensity?: number;
  workbenchMode?: WorkbenchMode;
  stellarWallpaperId?: StellarWallpaperId;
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
  viewMode?: 'grid' | 'list' | 'orbit';
  isInbox?: boolean;
  accentColor?: string;
  locked?: boolean;
  mappedFolderPath?: string;
  tabGroupId?: string;
  customOpacity?: number;
  boxIcon?: string;
  itemPaths: string[];
}

export interface MediaSessionInfo {
  title: string;
  artist: string;
  album?: string;
  status: string;
  sourceApp: string;
  positionSec?: number;
  durationSec?: number;
  coverDataUrl?: string | null;
}

export interface WorkspaceBackground {
  mode: 'system' | 'gradient' | 'image';
  gradientId?: string;
  imagePath?: string;
  dim?: number;
}

export interface WidgetBoundsSnapshot {
  col: number;
  row: number;
  w: number;
  h: number;
}

export interface WorkspacePage {
  id: string;
  name: string;
  accentColor?: string;
  background?: WorkspaceBackground;
  topologyLayouts?: Record<string, Record<string, WidgetBoundsSnapshot>>;
  widgets: GridWidgetPlacement[];
}

export interface WorkspacesData {
  schemaVersion: number;
  activeWorkspaceId: string;
  workspaces: WorkspacePage[];
  workflows?: WorkflowScene[];
  itemAliases?: Record<string, string>;
  externalEntries?: DesktopItem[];
  seenPaths?: string[];
  pinnedPaths?: string[];
  dockExcludedPaths?: string[];
  launchCounts?: Record<string, number>;
  hiddenPaths?: string[];
  customIcons?: Record<string, string>;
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
  version?: number;
  everythingAvailable?: boolean;
}

export interface DiskMetric {
  drive: string;
  freeGb: number;
  totalGb: number;
  usedPercent: number;
}

export interface SystemMetrics {
  cpuPercent: number;
  memUsedGb: number;
  memTotalGb: number;
  memPercent: number;
  disks: DiskMetric[];
}

export interface PluginAgentToolSpec {
  name: string;
  description: string;
  risk: 'safe' | 'confirm';
  paramsHint?: string;
}

export interface ExternalPluginMeta {
  id: string;
  name: string;
  version: string;
  sdkVersion: string;
  type: 'widget' | 'extension';
  offlineCapable: boolean;
  description: string;
  defaultSize: { w: number; h: number };
  permissions: PluginPermission[];
  agentTools?: PluginAgentToolSpec[];
}

export interface ExternalWindowInfo {
  hwnd: number;
  title: string;
  isTopmost: boolean;
  isMinimized: boolean;
  pid: number;
}

export interface FilePreviewData {
  kind: 'text' | 'image' | 'dir' | 'binary';
  name: string;
  path: string;
  sizeBytes: number;
  textContent?: string;
  imageDataUrl?: string;
  dirEntries?: Array<{ name: string; path: string; isDir: boolean }>;
  truncated: boolean;
}

export interface ScriptRunOutput {
  stdout: string;
  stderr: string;
  exitCode: number;
  durationMs: number;
}

export interface PortEntry {
  protocol: string;
  localAddr: string;
  port: number;
  state: string;
  pid: number;
  processName: string;
}

export interface ComPortEntry {
  portName: string;
  deviceName: string;
}

export interface MonitorInfo {
  index: number;
  name: string;
  width: number;
  height: number;
  isPrimary: boolean;
}

export interface WebEntryMeta {
  title: string;
  iconDataUrl?: string | null;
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
  registerAgentTool?: (
    name: string,
    handler: (args: Record<string, unknown>) => Promise<string> | string,
  ) => void;
}
