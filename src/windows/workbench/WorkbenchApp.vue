<script setup lang="ts">
import { computed, defineAsyncComponent, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue';
import { initWorkbenchVisibilityListener } from '@/core/ui/useWindowVisibility';
import milkyWayBg from '@/assets/wallpapers/milky-way.jpg';
import orionNebulaBg from '@/assets/wallpapers/orion-nebula.jpg';
import polarCosmosBg from '@/assets/wallpapers/polar-cosmos.jpg';
import {
  applyPageTopologySnapshot,
  buildTopologyKey,
  capturePageTopologySnapshot,
} from '@/core/workspace/topologyLayout';
import GridCanvas from '@/core/canvas/GridCanvas.vue';
import { findNextOpenSlot, moveWidgetToCell, resizeWidgetSpan } from '@/core/canvas/layoutMath';
import { pointerDragState } from '@/core/canvas/usePointerItemDrag';
import { tauriBridge } from '@/core/tauri-bridge';
import {
  applyAutoRouteToInbox,
  computeDockItems,
  computeRuleReorgPlan,
  deleteWidgetSafely,
  deleteWorkspaceSafely,
  hideItemsInWorkbench,
  matchAutoRouteRule,
  mergeDesktopAndExternal,
  moveItemsToBox,
  moveWidgetToWorkspace,
  moveWorkspacePage,
  reconcileWorkspaceState,
  renameWorkspacePage,
  reorderItemInBox,
  sortItemsInBox,
  unhideItemInWorkbench,
  type BoxSortMode,
  type RuleReorgSuggestion,
} from '@/core/workspace/reconciler';
import { parseNetscapeBookmarksHtml, type ParsedBookmark } from '@/core/workspace/bookmarkImporter';
import { UndoStack } from '@/core/workspace/undoHistory';
import CommandPalette from '@/widgets/command-palette/CommandPalette.vue';
import StarlightDock from '@/widgets/hero-dock/StarlightDock.vue';
import PluginHubModal from '@/widgets/plugin-hub/PluginHubModal.vue';
import WorkflowPopover from '@/widgets/workflows/WorkflowPopover.vue';
import AiAssistantDrawer, { type AgentExecutionResult } from '@/widgets/ai-assistant/AiAssistantDrawer.vue';
import QuickLookModal from '@/widgets/quick-look/QuickLookModal.vue';
import QuickPasteModal from '@/widgets/clipboard/QuickPasteModal.vue';
import OnboardingModal from '@/widgets/onboarding/OnboardingModal.vue';
import ExternalEntryModal, {
  type ExternalEntryDraft,
} from '@/windows/workbench/components/ExternalEntryModal.vue';
import ShortcutsModal from '@/windows/workbench/components/ShortcutsModal.vue';
import {
  buildPresetState,
  enrichAutoRouteRulesWithBuiltins,
  type IdentityPresetId,
} from '@/core/workspace/presets';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import FluentBadgeIcon from '@/core/ui/FluentBadgeIcon.vue';
import ToggleSwitch from '@/core/ui/ToggleSwitch.vue';
import { applyThemeToRoot, BOX_ACCENT_COLORS, THEME_PRESETS, WORKSPACE_GRADIENTS } from '@/core/theme/themes';
import {
  checkLatestRelease,
  GITEE_RELEASES_URL,
  GITEE_REPO_URL,
  RELEASES_URL,
  REPO_URL,
  type UpdateCheckResult,
} from '@/core/update/versionCheck';
import pkg from '../../../package.json';
import { applyLayoutPreset, compactLayoutWidgets, type LayoutPresetId } from '@/core/canvas/layoutMath';
import { BUILTIN_WIDGET_CATALOG } from '@/core/plugin-host/registry';
import { pluginActionBus } from '@/core/plugin-host/actionBus';
import { registerBuiltinPluginTools } from '@/core/plugin-host/builtinTools';
import type { AiCategorizeSuggestion, AiConfig } from '@/core/ai/aiClient';
import type { WorkbenchAction, WorkbenchAgentContext } from '@/core/ai/workbenchAgent';
import type {
  AutoRouteRule,
  DataPathsInfo,
  DesktopItem,
  ExternalPluginMeta,
  IndexStats,
  MonitorInfo,
  ThemeId,
  WorkbenchConfig,
  WorkflowScene,
  WorkspacesData,
} from '@/core/plugin-host/types';

const paletteOpen = ref(false);
const hubOpen = ref(false);
const workflowOpen = ref(false);
const aiOpen = ref(false);
const aiInitialPrompt = ref('');
const aiCategorizeTrigger = ref(0);
const settingsOpen = ref(false);
const settingsTab = ref<'general' | 'appearance' | 'search' | 'rules' | 'update' | 'about'>('general');
const settingsSearch = ref('');
const expandedAppearance = ref<Record<string, boolean>>({
  theme: true,
  material: false,
  background: false,
  density: false,
});

const SETTINGS_SEARCH_INDEX: Array<{
  tab: 'general' | 'appearance' | 'search' | 'rules' | 'update' | 'about';
  label: string;
  keywords: string;
}> = [
  { tab: 'general', label: '极简时钟 / 高频星轨', keywords: '时钟 星轨 dock 常规' },
  { tab: 'general', label: '开机静默自启 / 全局快捷键', keywords: '开机 自启 快捷键 悬浮球 隐私锁 pin 备份' },
  { tab: 'appearance', label: '毛玻璃主题皮肤 (6套)', keywords: '主题 皮肤 浅雾白 磨砂浅灰 极光青 暖琥珀 曜石' },
  { tab: 'appearance', label: '透明度 / 模糊度 / 圆角 / 阴影', keywords: '透明度 模糊度 圆角 阴影 壁纸压暗' },
  { tab: 'appearance', label: '当前星域背景 / 壁纸', keywords: '背景 壁纸 渐变' },
  { tab: 'appearance', label: '图标尺寸密度 / 字号 / 悬浮球形态', keywords: '图标 尺寸 密度 字号 悬浮球' },
  { tab: 'search', label: '文件检索索引目录 / 重建索引', keywords: '搜索 检索 索引 目录' },
  { tab: 'rules', label: '自动分流规则 / 已隐藏图标', keywords: '分流 规则 隐藏 恢复' },
  { tab: 'update', label: '检查更新 / 一键静默更新', keywords: '更新 升级 码云 github' },
  { tab: 'about', label: '关于星空工作台 / 免责声明', keywords: '关于 作者 免责' },
];

const settingsSearchHits = computed(() => {
  const q = settingsSearch.value.trim().toLowerCase();
  if (!q) return [];
  return SETTINGS_SEARCH_INDEX.filter(
    (item) => item.label.toLowerCase().includes(q) || item.keywords.toLowerCase().includes(q),
  ).slice(0, 6);
});
const appVersion = pkg.version;
const updateState = ref<UpdateCheckResult>({
  status: 'idle',
  currentVersion: appVersion,
});
const updateProgress = ref({
  active: false,
  stage: '',
  percent: 0,
  downloadedBytes: 0,
  totalBytes: 0,
  sourceLabel: '',
  message: '',
  error: '',
});
let unlistenUpdateProgress: (() => void) | null = null;

async function handleCheckUpdate(): Promise<void> {
  updateState.value = { status: 'checking', currentVersion: appVersion };
  updateProgress.value.error = '';
  updateState.value = await checkLatestRelease(appVersion);
}

async function handleOneClickUpdate(): Promise<void> {
  if (updateProgress.value.active) return;
  const isPortable = Boolean(dataPaths.value?.isPortable);
  const urls = isPortable
    ? updateState.value.portableUrls ?? []
    : updateState.value.installerUrls ?? [];
  if (urls.length === 0) {
    showToast('当前版本暂无直链附件，已为您打开发布页');
    await openExternalUrl(updateState.value.releaseUrl || RELEASES_URL);
    return;
  }
  updateProgress.value = {
    active: true,
    stage: 'downloading',
    percent: 0,
    downloadedBytes: 0,
    totalBytes: 0,
    sourceLabel: updateState.value.source === 'gitee' ? '码云国内高速源' : 'GitHub 源',
    message: '正在准备下载更新…',
    error: '',
  };
  try {
    const expectedSha256 = isPortable
      ? updateState.value.portableSha256
      : updateState.value.installerSha256;
    await tauriBridge.downloadAndApplyUpdate(
      urls,
      isPortable,
      updateState.value.latestVersion || 'latest',
      expectedSha256,
    );
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    updateProgress.value.active = false;
    updateProgress.value.error = msg;
    showToast(`一键更新失败：${msg}`);
  }
}

async function openExternalUrl(url: string): Promise<void> {
  try {
    await tauriBridge.launchItem(url, false);
  } catch {
    window.open(url, '_blank', 'noopener');
  }
}
const addMenuOpen = ref(false);
const isElevated = ref(false);
const selectedPaths = ref<Set<string>>(new Set());
const statusToast = ref<string | null>(null);
const toastUndoAvailable = ref(false);
const undoStack = new UndoStack(15);
const externalHoverBoxId = ref<string | null>(null);
const pinModal = ref<{ widgetId: string; draft: string; error: string } | null>(null);

const scannedItems = ref<DesktopItem[]>([]);
const iconCache = shallowRef<Record<string, string>>({});
const newPaths = ref<Set<string>>(new Set());

const config = ref<WorkbenchConfig | null>(null);
const workspacesData = ref<WorkspacesData | null>(null);
const dataPaths = ref<DataPathsInfo | null>(null);
const indexStats = ref<IndexStats>({ totalFiles: 0, indexing: false });
const newSearchDirDraft = ref('');

// Workspace tab inline rename & context menu
const editingWorkspaceId = ref<string | null>(null);
const workspaceTitleDraft = ref('');
const wsContextMenu = ref<{ id: string; name: string; x: number; y: number } | null>(null);
const canvasContextMenu = ref<{ x: number; y: number } | null>(null);

const allCurrentBoxesCollapsed = computed(() => {
  const boxes = activeWorkspace.value?.widgets.filter((w) => w.pluginId === 'com.stellar.icon-box') ?? [];
  return boxes.length > 0 && boxes.every((w) => Boolean(w.collapsed));
});

function openCanvasContextMenu(e: MouseEvent): void {
  const target = e.target as HTMLElement | null;
  if (
    target?.closest(
      '.icon-box, .widget-card, .topbar, .dock-rail, .modal-mask, .ws-ctx-menu, .canvas-ctx-menu, .batch-action-bar, input, textarea, select',
    )
  ) {
    return;
  }
  e.preventDefault();
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  const menuW = 224;
  const menuH = 420;
  canvasContextMenu.value = {
    x: Math.max(8, Math.min(e.clientX, window.innerWidth - menuW - 8)),
    y: Math.max(8, Math.min(e.clientY, window.innerHeight - menuH - 8)),
  };
}

async function handleToggleAllBoxesCollapse(): Promise<void> {
  if (!activeWorkspace.value) return;
  const nextCollapsed = !allCurrentBoxesCollapsed.value;
  pushUndo(nextCollapsed ? '全部折叠分类盒' : '全部展开分类盒');
  for (const w of activeWorkspace.value.widgets) {
    if (w.pluginId === 'com.stellar.icon-box') {
      w.collapsed = nextCollapsed;
    }
  }
  await persistWorkspaces();
  showToast(nextCollapsed ? '已折叠当前星域全部分类盒' : '已展开当前星域全部分类盒');
}
const deleteWorkspaceModal = ref<{ id: string; name: string } | null>(null);

// Item modals
const aliasModal = ref<{ item: DesktopItem; draft: string } | null>(null);
const recycleConfirmModal = ref<DesktopItem | null>(null);

const externalModal = ref<{
  open: boolean;
  path: string;
  name: string;
  isDir: boolean;
  targetBoxId: string;
}>({
  open: false,
  path: '',
  name: '',
  isDir: false,
  targetBoxId: '',
});

const newRuleDraft = ref<{
  name: string;
  extensions: string;
  keyword: string;
  onlyDir: boolean;
  targetBoxId: string;
}>({
  name: '',
  extensions: '',
  keyword: '',
  onlyDir: false,
  targetBoxId: 'box-docs',
});

let unlistenDesktopChanged: (() => void) | null = null;
let unlistenElevationChanged: (() => void) | null = null;
let unlistenOpenAi: (() => void) | null = null;

const quickLookPath = ref<string | null>(null);
const quickPasteOpen = ref(false);
const peekDesktop = ref(false);
const zenMode = ref(false);
const monitors = ref<MonitorInfo[]>([]);
const fetchedWebIcon = ref<string | null>(null);
const workspaceBgImageUrl = ref<string | null>(null);
const onboardingOpen = ref(false);
const shortcutsOpen = ref(false);
const externalEntryOpen = ref(false);
const externalEntryDraft = ref<ExternalEntryDraft>({
  path: '',
  name: '',
  isDir: false,
  targetBoxId: '',
  iconDataUrl: null,
});
let unlistenExternalDrop: (() => void) | null = null;
let toastTimer: ReturnType<typeof setTimeout> | null = null;

function showToast(msg: string, withUndo = false): void {
  statusToast.value = msg;
  toastUndoAvailable.value = withUndo && undoStack.canUndo();
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    statusToast.value = null;
    toastUndoAvailable.value = false;
  }, withUndo ? 4500 : 2600);
}

function pushUndo(label: string): void {
  if (workspacesData.value) {
    undoStack.push(label, workspacesData.value);
  }
}

async function performUndo(): Promise<void> {
  const entry = undoStack.pop();
  if (!entry) return;
  workspacesData.value = entry.snapshot;
  await persistWorkspaces();
  showToast(`已撤销：${entry.label}`);
}

const activeWorkspace = computed(() => {
  if (!workspacesData.value) return null;
  return (
    workspacesData.value.workspaces.find(
      (w) => w.id === workspacesData.value?.activeWorkspaceId,
    ) ?? workspacesData.value.workspaces[0] ?? null
  );
});

const isHomeWorkspace = computed(() => activeWorkspace.value?.id === 'ws-home');

const allCategoryBoxes = computed(() => {
  if (!workspacesData.value) return [];
  return workspacesData.value.workspaces.flatMap((ws) =>
    ws.widgets
      .filter((w) => !w.isInbox)
      .map((w) => ({ id: w.id, label: `${ws.name} · ${w.title}` })),
  );
});

const hiddenPathsList = computed(() => workspacesData.value?.hiddenPaths ?? []);

const allItemsForSearch = computed<DesktopItem[]>(() => {
  const aliases = workspacesData.value?.itemAliases ?? {};
  const external = workspacesData.value?.externalEntries ?? [];
  const merged = mergeDesktopAndExternal(scannedItems.value, external, aliases, []);
  const customIcons = workspacesData.value?.customIcons ?? {};
  return merged.map((item) => ({
    ...item,
    iconDataUrl: customIcons[item.path] || iconCache.value[item.path] || item.iconDataUrl,
  }));
});

const mergedItems = computed<DesktopItem[]>(() => {
  const aliases = workspacesData.value?.itemAliases ?? {};
  const external = workspacesData.value?.externalEntries ?? [];
  const hidden = workspacesData.value?.hiddenPaths ?? [];
  const merged = mergeDesktopAndExternal(scannedItems.value, external, aliases, hidden);
  const customIcons = workspacesData.value?.customIcons ?? {};
  return merged.map((item) => ({
    ...item,
    iconDataUrl: customIcons[item.path] || iconCache.value[item.path] || item.iconDataUrl,
  }));
});

const mappedFolderPaths = computed(() =>
  Array.from(
    new Set(
      (workspacesData.value?.workspaces ?? [])
        .flatMap((ws) => ws.widgets)
        .map((w) => w.mappedFolderPath?.trim())
        .filter((p): p is string => Boolean(p)),
    ),
  ),
);

watch(
  mappedFolderPaths,
  (paths) => {
    void tauriBridge.syncWatchedFolders(paths);
  },
  { immediate: true },
);

const pinnedPaths = computed(() => workspacesData.value?.pinnedPaths ?? []);

const dockItems = computed(() =>
  computeDockItems(
    mergedItems.value,
    workspacesData.value?.pinnedPaths ?? [],
    workspacesData.value?.launchCounts ?? {},
    10,
    workspacesData.value?.dockExcludedPaths ?? [],
  ),
);

const itemsByWidget = computed<Record<string, DesktopItem[]>>(() => {
  const map: Record<string, DesktopItem[]> = {};
  if (!activeWorkspace.value) return map;

  const itemLookup = new Map(mergedItems.value.map((i) => [i.path, i]));
  const assignedPaths = new Set<string>();
  for (const ws of workspacesData.value?.workspaces ?? []) {
    for (const w of ws.widgets) {
      if (!w.isInbox) {
        w.itemPaths.forEach((p) => assignedPaths.add(p));
      }
    }
  }

  for (const widget of activeWorkspace.value.widgets) {
    map[widget.id] = widget.isInbox
      ? mergedItems.value.filter((item) => !assignedPaths.has(item.path))
      : widget.itemPaths
          .map((p) => itemLookup.get(p))
          .filter((v): v is DesktopItem => Boolean(v));
  }
  return map;
});

async function persistWorkspaces(): Promise<void> {
  if (workspacesData.value) {
    await tauriBridge.saveWorkspaces(workspacesData.value);
  }
}

async function hydrateIcons(items: DesktopItem[]): Promise<void> {
  const pending = items
    .filter((i) => !i.path.startsWith('http://') && !i.path.startsWith('https://'))
    .filter((i) => !iconCache.value[i.path])
    .map((i) => ({ path: i.path, modifiedMs: i.modifiedMs }));

  if (pending.length === 0) return;
  const fetched = await tauriBridge.getItemIcons(pending);
  if (Object.keys(fetched).length > 0) {
    iconCache.value = { ...iconCache.value, ...fetched };
  }
}

function mergeIconCache(icons: Record<string, string>): void {
  const next: Record<string, string> = { ...iconCache.value, ...icons };
  if (Object.keys(next).length > 300) {
    const keep = new Set<string>();
    for (const item of scannedItems.value) keep.add(item.path);
    for (const item of workspacesData.value?.externalEntries ?? []) keep.add(item.path);
    for (const key of Object.keys(icons)) keep.add(key);
    const pruned: Record<string, string> = {};
    for (const [k, v] of Object.entries(next)) {
      if (keep.has(k)) pruned[k] = v;
    }
    iconCache.value = pruned;
    return;
  }
  iconCache.value = next;
}

async function refreshDesktopItems(isLiveRefresh = false): Promise<void> {
  try {
    scannedItems.value = await tauriBridge.scanDesktopItems();

    if (workspacesData.value && config.value) {
      const aliases = workspacesData.value.itemAliases ?? {};
      const external = workspacesData.value.externalEntries ?? [];
      const hidden = workspacesData.value.hiddenPaths ?? [];
      const merged = mergeDesktopAndExternal(scannedItems.value, external, aliases, hidden);
      const result = reconcileWorkspaceState(workspacesData.value, merged, config.value, {
        isLiveRefresh,
      });

      const prevJson = JSON.stringify(workspacesData.value);
      const nextJson = JSON.stringify(result.data);
      if (isLiveRefresh && result.autoRoutedEvents.length > 0) {
        undoStack.push('自动归类新图标', workspacesData.value);
      }
      workspacesData.value = result.data;

      if (result.newInboxPaths.length > 0) {
        const nextNew = new Set(newPaths.value);
        result.newInboxPaths.forEach((p) => nextNew.add(p));
        newPaths.value = nextNew;
      }

      if (prevJson !== nextJson) {
        await persistWorkspaces();
      }

      if (isLiveRefresh && result.autoRoutedEvents.length > 0) {
        const first = result.autoRoutedEvents[0];
        const msg =
          result.autoRoutedEvents.length === 1
            ? `已自动归入「${first.targetBoxTitle}」：${first.name}`
            : `已自动归类 ${result.autoRoutedEvents.length} 个新桌面图标`;
        showToast(msg, true);
      } else if (result.autoRoutedCount > 0) {
        showToast(`已自动分类 ${result.autoRoutedCount} 个桌面图标`);
      }
    }
  } catch (err) {
    showToast(`扫描或整理失败：${err instanceof Error ? err.message : String(err)}`);
  } finally {
    void hydrateIcons(mergedItems.value);
  }
}

function handleSelectItem(path: string | null, multi: boolean): void {
  if (!path) {
    if (selectedPaths.value.size > 0) {
      selectedPaths.value = new Set();
    }
    return;
  }
  if (multi) {
    const next = new Set(selectedPaths.value);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    selectedPaths.value = next;
  } else {
    selectedPaths.value = new Set([path]);
  }
}

const recentLaunchMap = new Map<string, number>();

async function handleLaunch(path: string, asAdmin: boolean): Promise<void> {
  const key = `${path}::${asAdmin ? '1' : '0'}`;
  const now = Date.now();
  const prev = recentLaunchMap.get(key) ?? 0;
  if (now - prev < 800) {
    return;
  }
  recentLaunchMap.set(key, now);

  if (newPaths.value.has(path)) {
    const next = new Set(newPaths.value);
    next.delete(path);
    newPaths.value = next;
  }
  if (workspacesData.value) {
    const counts = { ...(workspacesData.value.launchCounts ?? {}) };
    counts[path] = (counts[path] ?? 0) + 1;
    workspacesData.value.launchCounts = counts;
    void persistWorkspaces();
  }
  await tauriBridge.launchItem(path, asAdmin);
  if (isElevated.value) {
    isElevated.value = false;
    await tauriBridge.dropWorkbench();
  }
}

async function handleReveal(path: string): Promise<void> {
  await tauriBridge.revealInExplorer(path);
}

async function handleMoveItems(itemPaths: string[], targetWidgetId: string): Promise<void> {
  if (!workspacesData.value) return;
  const targetBox = workspacesData.value.workspaces
    .flatMap((ws) => ws.widgets)
    .find((w) => w.id === targetWidgetId);
  if (targetBox?.mappedFolderPath) {
    showToast('映射文件夹盒仅支持从外部资源管理器拖入文件，不支持拖入工作台内图标');
    return;
  }
  pushUndo('移动图标');
  workspacesData.value = moveItemsToBox(workspacesData.value, itemPaths, targetWidgetId);
  selectedPaths.value = new Set();
  await persistWorkspaces();
  showToast(itemPaths.length > 1 ? `已批量移动 ${itemPaths.length} 个图标` : '已移动图标', true);
}

async function handleReorderItem(
  widgetId: string,
  draggedPath: string,
  targetPath: string,
): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value = reorderItemInBox(workspacesData.value, widgetId, draggedPath, targetPath);
  await persistWorkspaces();
}

async function handleTogglePin(path: string): Promise<void> {
  if (!workspacesData.value) return;
  const current = workspacesData.value.pinnedPaths ?? [];
  if (current.includes(path)) {
    workspacesData.value.pinnedPaths = current.filter((p) => p !== path);
    showToast('已取消星轨固定');
  } else {
    workspacesData.value.pinnedPaths = [...current, path];
    if (workspacesData.value.dockExcludedPaths?.includes(path)) {
      workspacesData.value.dockExcludedPaths = workspacesData.value.dockExcludedPaths.filter((p) => p !== path);
    }
    showToast('已固定到高频星轨');
  }
  await persistWorkspaces();
}

async function handlePinDropPaths(paths: string[]): Promise<void> {
  if (!workspacesData.value || paths.length === 0) return;
  const current = new Set(workspacesData.value.pinnedPaths ?? []);
  const excluded = new Set(workspacesData.value.dockExcludedPaths ?? []);
  let added = 0;
  for (const p of paths) {
    excluded.delete(p);
    if (!current.has(p)) {
      current.add(p);
      added += 1;
    }
  }
  workspacesData.value.dockExcludedPaths = Array.from(excluded);
  if (added > 0) {
    workspacesData.value.pinnedPaths = Array.from(current);
    await persistWorkspaces();
    showToast(`已固定 ${added} 个图标到高频星轨`);
  }
}

async function handleRemoveFromDock(path: string): Promise<void> {
  if (!workspacesData.value) return;
  pushUndo('从高频星轨移除');
  workspacesData.value.pinnedPaths = (workspacesData.value.pinnedPaths ?? []).filter((p) => p !== path);
  const excluded = new Set(workspacesData.value.dockExcludedPaths ?? []);
  excluded.add(path);
  workspacesData.value.dockExcludedPaths = Array.from(excluded);
  await persistWorkspaces();
  showToast('已从高频星轨移除', true);
}

async function handleReturnToInbox(itemPath: string): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value = moveItemsToBox(workspacesData.value, [itemPath], 'box-inbox');
  await persistWorkspaces();
  showToast('已移回星尘收件箱');
}

async function handleHideItems(paths: string[]): Promise<void> {
  if (!workspacesData.value || paths.length === 0) return;
  pushUndo('隐藏图标');
  workspacesData.value = hideItemsInWorkbench(workspacesData.value, paths);
  selectedPaths.value = new Set();
  await persistWorkspaces();
  showToast(`已从工作台隐藏 ${paths.length} 项（原文件未删）`, true);
}

async function handleUnhideItem(path: string): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value = unhideItemInWorkbench(workspacesData.value, path);
  await persistWorkspaces();
  await refreshDesktopItems();
  showToast('已恢复显示');
}

async function confirmRecycleBin(): Promise<void> {
  const item = recycleConfirmModal.value;
  if (!item) return;
  recycleConfirmModal.value = null;
  try {
    await tauriBridge.moveToRecycleBin(item.path);
    if (workspacesData.value) {
      workspacesData.value = moveItemsToBox(workspacesData.value, [item.path], 'box-inbox');
    }
    await refreshDesktopItems();
    void refreshCacheStats();
    showToast(`已将「${item.alias || item.name}」移入 Windows 回收站`);
  } catch (err) {
    showToast(`移入回收站失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

async function handleToggleCollapse(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.collapsed = !widget.collapsed;
  await persistWorkspaces();
}

async function handleToggleAutoRollup(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.autoRollup = !widget.autoRollup;
  await persistWorkspaces();
  showToast(widget.autoRollup ? '已开启自动卷帘（移开自动收起）' : '已关闭自动卷帘');
}

async function handleToggleViewMode(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.viewMode = widget.viewMode === 'list' ? 'grid' : 'list';
  await persistWorkspaces();
}

async function handleRenameBox(widgetId: string, title: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget || widget.isInbox) return;
  widget.title = title;
  await persistWorkspaces();
}

async function handleMoveWidget(widgetId: string, col: number, row: number): Promise<void> {
  if (!activeWorkspace.value) return;
  activeWorkspace.value.widgets = moveWidgetToCell(activeWorkspace.value.widgets, widgetId, col, row);
  if (currentTopologyKey.value) {
    capturePageTopologySnapshot(activeWorkspace.value, currentTopologyKey.value);
  }
  await persistWorkspaces();
}

async function handleResizeWidget(widgetId: string, w: number, h: number): Promise<void> {
  if (!activeWorkspace.value) return;
  activeWorkspace.value.widgets = resizeWidgetSpan(activeWorkspace.value.widgets, widgetId, w, h);
  if (currentTopologyKey.value) {
    capturePageTopologySnapshot(activeWorkspace.value, currentTopologyKey.value);
  }
  await persistWorkspaces();
}

async function handleDeleteBox(widgetId: string): Promise<void> {
  if (!workspacesData.value || !activeWorkspace.value) return;
  pushUndo('移除分类盒');
  workspacesData.value = deleteWidgetSafely(
    workspacesData.value,
    activeWorkspace.value.id,
    widgetId,
  );
  await persistWorkspaces();
  showToast('已移除卡片，图标已自动回流至星尘收件箱', true);
}

async function handleSortBox(widgetId: string, mode: BoxSortMode): Promise<void> {
  if (!workspacesData.value) return;
  pushUndo('盒内排序');
  const lookup = new Map(mergedItems.value.map((i) => [i.path, i]));
  workspacesData.value = sortItemsInBox(
    workspacesData.value,
    widgetId,
    mode,
    lookup,
    workspacesData.value.launchCounts ?? {},
  );
  await persistWorkspaces();
  const label = mode === 'name' ? '名称' : mode === 'freq' ? '使用频率' : '最近修改';
  showToast(`已按${label}排序`, true);
}

async function handleToggleLock(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget || widget.isInbox) return;
  if (!widget.locked) {
    widget.locked = true;
    await persistWorkspaces();
    showToast(`已为「${widget.title}」开启隐私保护`);
    return;
  }
  const pin = config.value?.privacyPin?.trim();
  if (pin) {
    pinModal.value = { widgetId, draft: '', error: '' };
  } else {
    widget.locked = false;
    await persistWorkspaces();
  }
}

async function confirmPinUnlock(): Promise<void> {
  if (!pinModal.value) return;
  const expected = config.value?.privacyPin?.trim() ?? '';
  if (pinModal.value.draft.trim() !== expected) {
    pinModal.value.error = 'PIN 码不正确';
    return;
  }
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === pinModal.value?.widgetId);
  if (widget) {
    widget.locked = false;
    await persistWorkspaces();
  }
  pinModal.value = null;
}

async function handleSetBoxColor(widgetId: string, color: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.accentColor = color;
  await persistWorkspaces();
}

async function handleSetBoxAppearance(
  widgetId: string,
  patch: { accentColor?: string; boxIcon?: string; customOpacity?: number | null },
): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  if (patch.accentColor !== undefined) widget.accentColor = patch.accentColor;
  if (patch.boxIcon !== undefined) widget.boxIcon = patch.boxIcon;
  if (patch.customOpacity !== undefined) {
    widget.customOpacity = patch.customOpacity === null ? undefined : patch.customOpacity;
  }
  await persistWorkspaces();
}

const cacheStats = ref<{ iconCacheBytes: number; clipboardCacheBytes: number; totalFiles: number } | null>(null);
const clearingCache = ref(false);
const recordingHotkey = ref(false);
const HOTKEY_PRESETS = ['Alt+Space', 'Alt+Q', 'Ctrl+Shift+Space', 'F7'];

function onHotkeyRecordKeydown(e: KeyboardEvent): void {
  if (!recordingHotkey.value) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === 'Escape') {
    recordingHotkey.value = false;
    return;
  }
  const mods: string[] = [];
  if (e.ctrlKey) mods.push('Ctrl');
  if (e.altKey) mods.push('Alt');
  if (e.shiftKey) mods.push('Shift');
  const raw = e.key;
  if (['Control', 'Alt', 'Shift', 'Meta'].includes(raw)) return;
  let mainKey = raw === ' ' ? 'Space' : raw.length === 1 ? raw.toUpperCase() : raw;
  if (/^F\d{1,2}$/i.test(mainKey)) mainKey = mainKey.toUpperCase();
  if (mods.length === 0 && !/^F\d{1,2}$/.test(mainKey)) {
    showToast('组合键需包含 Ctrl / Alt / Shift 或使用 F1–F12');
    return;
  }
  if (!config.value) return;
  config.value.hotkey = [...mods, mainKey].join('+');
  recordingHotkey.value = false;
  void syncHotkey();
}

const snapshotBackups = ref<Array<{ filename: string; createdAtMs: number; sizeBytes: number }>>([]);
const snapshotBusy = ref(false);

async function refreshSnapshotBackups(): Promise<void> {
  snapshotBackups.value = await tauriBridge.listSnapshotBackups().catch(() => []);
}

async function handleCreateSnapshot(): Promise<void> {
  if (snapshotBusy.value) return;
  snapshotBusy.value = true;
  try {
    await tauriBridge.createSnapshotBackup();
    await refreshSnapshotBackups();
    showToast('已创建配置快照');
  } catch (err) {
    showToast(`创建快照失败：${String(err)}`);
  } finally {
    snapshotBusy.value = false;
  }
}

async function handleRestoreSnapshot(filename: string): Promise<void> {
  if (snapshotBusy.value) return;
  snapshotBusy.value = true;
  try {
    await tauriBridge.restoreSnapshotBackup(filename);
    const [loadedConfig, loadedWs] = await Promise.all([
      tauriBridge.loadConfig(),
      tauriBridge.loadWorkspaces(),
    ]);
    config.value = loadedConfig;
    workspacesData.value = loadedWs;
    applyThemeToRoot(loadedConfig, activeWorkspace.value?.accentColor);
    await tauriBridge.setFloatingBallVisible(loadedConfig.floatingBallEnabled);
    await tauriBridge.updateGlobalHotkey(loadedConfig.hotkeyEnabled, loadedConfig.hotkey);
    await refreshDesktopItems();
    await refreshSnapshotBackups();
    showToast('已从快照恢复配置与星域布局');
  } catch (err) {
    showToast(`恢复快照失败：${String(err)}`);
  } finally {
    snapshotBusy.value = false;
  }
}

async function handleDeleteSnapshot(filename: string): Promise<void> {
  if (snapshotBusy.value) return;
  snapshotBusy.value = true;
  try {
    await tauriBridge.deleteSnapshotBackup(filename);
    await refreshSnapshotBackups();
    showToast('已删除该历史快照');
  } catch (err) {
    showToast(`删除快照失败：${String(err)}`);
  } finally {
    snapshotBusy.value = false;
  }
}

const installModeInfo = ref<{
  mode: 'installed' | 'portable' | 'standalone';
  exeDir: string;
  dataDir: string;
  hasUninstaller: boolean;
} | null>(null);
const UninstallModal = defineAsyncComponent(
  () => import('./components/UninstallModal.vue'),
);
const BookmarkImportModal = defineAsyncComponent(
  () => import('./components/BookmarkImportModal.vue'),
);
const RulePreviewModal = defineAsyncComponent(
  () => import('./components/RulePreviewModal.vue'),
);
const MeteorCaptureModal = defineAsyncComponent(
  () => import('@/widgets/meteor-capture/MeteorCaptureModal.vue'),
);
const StellarOrbField = defineAsyncComponent(
  () => import('@/core/canvas/StellarOrbField.vue'),
);
const meteorCaptureOpen = ref(false);
const starFormation = ref<'wings' | 'arc' | 'ring'>('wings');
const uninstallModalOpen = ref(false);
const uninstallDeleteData = ref(false);
const uninstallConfirmInput = ref('');
const uninstallCountdown = ref(0);
let uninstallTimer: ReturnType<typeof setInterval> | null = null;

async function openUninstallModal(): Promise<void> {
  installModeInfo.value = await tauriBridge.getInstallMode().catch(() => null);
  uninstallDeleteData.value = false;
  uninstallConfirmInput.value = '';
  uninstallCountdown.value = 3;
  uninstallModalOpen.value = true;
  if (uninstallTimer) clearInterval(uninstallTimer);
  uninstallTimer = setInterval(() => {
    if (uninstallCountdown.value > 0) {
      uninstallCountdown.value -= 1;
    } else if (uninstallTimer) {
      clearInterval(uninstallTimer);
      uninstallTimer = null;
    }
  }, 1000);
}

function closeUninstallModal(): void {
  uninstallModalOpen.value = false;
  if (uninstallTimer) {
    clearInterval(uninstallTimer);
    uninstallTimer = null;
  }
}

const canConfirmUninstall = computed(() => {
  if (uninstallCountdown.value > 0) return false;
  if (uninstallDeleteData.value && uninstallConfirmInput.value.trim() !== '卸载') return false;
  return true;
});

async function confirmUninstallWorkbench(): Promise<void> {
  if (!canConfirmUninstall.value) return;
  try {
    await tauriBridge.uninstallWorkbench(uninstallDeleteData.value);
  } catch (err) {
    showToast(`卸载启动失败：${String(err)}`);
  }
}

async function refreshCacheStats(): Promise<void> {
  cacheStats.value = await tauriBridge.getCacheStats().catch(() => null);
}

async function handleClearCaches(): Promise<void> {
  if (clearingCache.value) return;
  clearingCache.value = true;
  try {
    const freed = await tauriBridge.clearAppCaches();
    await refreshCacheStats();
    const mb = (freed / (1024 * 1024)).toFixed(2);
    showToast(`已清理本地缓存，释放 ${mb} MB`);
  } catch (err) {
    showToast(`清理缓存失败：${String(err)}`);
  } finally {
    clearingCache.value = false;
  }
}

const isAdminElevated = ref(false);
const elevatedBannerDismissed = ref(false);
const currentTopologyKey = ref('');
const exportingDiagnostic = ref(false);
let topologyTimer: ReturnType<typeof setTimeout> | null = null;
let unlistenTopology: (() => void) | null = null;

async function handleRelaunchNonElevated(): Promise<void> {
  try {
    await tauriBridge.relaunchNonElevated();
  } catch (err) {
    showToast(`降权重启失败：${String(err)}`);
  }
}

async function handleExportDiagnosticBundle(): Promise<void> {
  if (exportingDiagnostic.value) return;
  exportingDiagnostic.value = true;
  try {
    const outPath = await tauriBridge.exportDiagnosticBundle();
    showToast(`已导出脱敏诊断包：${outPath}`);
  } catch (err) {
    showToast(`导出诊断包失败：${String(err)}`);
  } finally {
    exportingDiagnostic.value = false;
  }
}

async function syncTopologySnapshot(initial = false): Promise<void> {
  if (!workspacesData.value) return;
  const list = await tauriBridge.listMonitors().catch(() => []);
  const nextKey = buildTopologyKey(list);
  if (!currentTopologyKey.value) {
    currentTopologyKey.value = nextKey;
    for (const ws of workspacesData.value.workspaces) {
      if (!ws.topologyLayouts?.[nextKey]) {
        capturePageTopologySnapshot(ws, nextKey);
      }
    }
    if (!initial) await persistWorkspaces();
    return;
  }
  if (nextKey === currentTopologyKey.value) return;

  const prevKey = currentTopologyKey.value;
  for (const ws of workspacesData.value.workspaces) {
    capturePageTopologySnapshot(ws, prevKey);
  }
  currentTopologyKey.value = nextKey;
  await tauriBridge.healWindowBounds().catch(() => {});

  let restoredAny = false;
  for (const ws of workspacesData.value.workspaces) {
    if (applyPageTopologySnapshot(ws, nextKey)) {
      restoredAny = true;
    } else {
      capturePageTopologySnapshot(ws, nextKey);
    }
  }
  await persistWorkspaces();
  showToast(restoredAny ? `已切换至屏幕拓扑布局（${nextKey}）` : `已记忆新屏幕拓扑（${nextKey}）`);
}

function scheduleTopologyHeal(): void {
  if (topologyTimer) clearTimeout(topologyTimer);
  topologyTimer = setTimeout(() => {
    void syncTopologySnapshot(false);
  }, 450);
}

async function handleAddWidget(payload: {
  pluginId: string;
  title: string;
  w: number;
  h: number;
}): Promise<void> {
  if (!workspacesData.value || !activeWorkspace.value) return;
  const widgets = activeWorkspace.value.widgets;
  const { col, row } = findNextOpenSlot(widgets, payload.w, payload.h);
  widgets.push({
    id: `w-${Date.now()}`,
    pluginId: payload.pluginId,
    title: payload.title,
    col,
    row,
    w: payload.w,
    h: payload.h,
    collapsed: false,
    itemPaths: [],
  });
  await persistWorkspaces();
  showToast(`已组装「${payload.title}」到当前星域`);
}

async function handleChangeItemIcon(path: string): Promise<void> {
  if (!workspacesData.value) return;
  const picked = await tauriBridge.pickPathDialog(false);
  if (!picked) return;
  try {
    const dataUrl = await tauriBridge.readLocalImageDataUrl(picked);
    pushUndo('更换图标');
    workspacesData.value.customIcons = {
      ...(workspacesData.value.customIcons ?? {}),
      [path]: dataUrl,
    };
    mergeIconCache({ [path]: dataUrl });
    await persistWorkspaces();
    showToast('已更换图标', true);
  } catch (err) {
    showToast(`读取图标失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

async function handleResetItemIcon(path: string): Promise<void> {
  if (!workspacesData.value?.customIcons?.[path]) return;
  pushUndo('恢复默认图标');
  const next = { ...workspacesData.value.customIcons };
  delete next[path];
  workspacesData.value.customIcons = next;
  await persistWorkspaces();
  showToast('已恢复默认图标', true);
}

function openEditExternalModal(item: DesktopItem): void {
  externalEntryDraft.value = {
    editingPath: item.path,
    path: item.path,
    name: item.alias || item.name,
    isDir: item.isDir,
    targetBoxId: '',
    iconDataUrl: workspacesData.value?.customIcons?.[item.path] || item.iconDataUrl || null,
  };
  externalEntryOpen.value = true;
}

async function handleSaveExternalEntry(draft: ExternalEntryDraft): Promise<void> {
  if (!workspacesData.value) return;
  const rawPath = draft.path.trim();
  if (!rawPath) return;

  const isUrl = rawPath.startsWith('http://') || rawPath.startsWith('https://');
  const inferredName =
    draft.name.trim() ||
    (isUrl
      ? rawPath.replace(/^https?:\/\//, '').split('/')[0] || rawPath
      : rawPath.split(/[\\/]/).filter(Boolean).pop() || rawPath);
  const extMatch = !draft.isDir && !isUrl ? rawPath.split('.').pop() ?? '' : isUrl ? 'url' : '';

  if (draft.editingPath) {
    const oldPath = draft.editingPath;
    pushUndo('编辑外部入口');
    const entries = workspacesData.value.externalEntries ?? [];
    const idx = entries.findIndex((e) => e.path === oldPath);
    const updated: DesktopItem = {
      path: rawPath,
      name: inferredName,
      extension: extMatch,
      source: 'external_ref',
      isDir: draft.isDir && !isUrl,
      iconDataUrl: draft.iconDataUrl ?? undefined,
      modifiedMs: Date.now(),
    };
    if (idx >= 0) entries[idx] = updated;
    else entries.push(updated);
    workspacesData.value.externalEntries = [...entries];

    if (oldPath !== rawPath) {
      for (const ws of workspacesData.value.workspaces) {
        for (const w of ws.widgets) {
          w.itemPaths = w.itemPaths.map((p) => (p === oldPath ? rawPath : p));
        }
      }
      if (workspacesData.value.pinnedPaths) {
        workspacesData.value.pinnedPaths = workspacesData.value.pinnedPaths.map((p) =>
          p === oldPath ? rawPath : p,
        );
      }
    }
    if (draft.iconDataUrl) {
      workspacesData.value.customIcons = {
        ...(workspacesData.value.customIcons ?? {}),
        [rawPath]: draft.iconDataUrl,
      };
      mergeIconCache({ [rawPath]: draft.iconDataUrl });
    }
    externalEntryOpen.value = false;
    await persistWorkspaces();
    showToast(`已更新入口：${updated.name}`, true);
    return;
  }

  externalModal.value = {
    open: false,
    path: rawPath,
    name: draft.name,
    isDir: draft.isDir,
    targetBoxId: draft.targetBoxId,
  };
  fetchedWebIcon.value = draft.iconDataUrl;
  externalEntryOpen.value = false;
  await saveExternalModal();
}

function handleAiCategorizeInbox(): void {
  const inbox = activeWorkspace.value?.widgets.find((w) => w.isInbox);
  const inboxItems = inbox ? itemsByWidget.value[inbox.id] ?? [] : [];
  if (inboxItems.length === 0) {
    showToast('星尘收件箱当前为空');
    return;
  }
  aiInitialPrompt.value = '';
  aiOpen.value = true;
  aiCategorizeTrigger.value += 1;
}

const ruleMatchPreviewMap = computed<Record<string, { count: number; samples: string[] }>>(() => {
  const map: Record<string, { count: number; samples: string[] }> = {};
  const rules = config.value?.autoRouteRules ?? [];
  const validBoxes = new Set(
    (workspacesData.value?.workspaces ?? [])
      .flatMap((ws) => ws.widgets)
      .filter((w) => !w.isInbox)
      .map((w) => w.id),
  );
  for (const rule of rules) {
    const samples: string[] = [];
    let count = 0;
    for (const item of mergedItems.value) {
      if (matchAutoRouteRule(item, [{ ...rule, enabled: true }], validBoxes)) {
        count += 1;
        if (samples.length < 5) samples.push(item.alias || item.name);
      }
    }
    map[rule.id] = { count, samples };
  }
  return map;
});

async function handleSmartOrganize(): Promise<void> {
  if (!workspacesData.value || !config.value) return;
  try {
    const { data, movedCount } = applyAutoRouteToInbox(
      workspacesData.value,
      mergedItems.value,
      config.value.autoRouteRules,
    );
    workspacesData.value = data;
    if (movedCount > 0) {
      await persistWorkspaces();
      showToast(`已按规则整理 ${movedCount} 个图标`);
    } else {
      showToast('当前收件箱暂无匹配规则的图标');
    }
  } catch (err) {
    showToast(`整理失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

async function handleResetAndReorganize(): Promise<void> {
  if (!workspacesData.value || !config.value) return;
  try {
    for (const ws of workspacesData.value.workspaces) {
      for (const w of ws.widgets) {
        if (!w.isInbox) w.itemPaths = [];
      }
    }
    const { data, movedCount } = applyAutoRouteToInbox(
      workspacesData.value,
      mergedItems.value,
      config.value.autoRouteRules,
    );
    workspacesData.value = data;
    await persistWorkspaces();
    showToast(`已按当前规则重新分类 ${movedCount} 个图标`);
  } catch (err) {
    showToast(`重整失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

function openAliasModal(item: DesktopItem): void {
  aliasModal.value = { item, draft: item.alias ?? item.name };
}

async function saveAliasModal(): Promise<void> {
  if (!aliasModal.value || !workspacesData.value) return;
  const { item, draft } = aliasModal.value;
  const nextAliases = { ...(workspacesData.value.itemAliases ?? {}) };
  const trimmed = draft.trim();
  if (!trimmed || trimmed === item.name) {
    delete nextAliases[item.path];
  } else {
    nextAliases[item.path] = trimmed;
  }
  workspacesData.value.itemAliases = nextAliases;
  aliasModal.value = null;
  await persistWorkspaces();
}

function openExternalModal(): void {
  addMenuOpen.value = false;
  externalEntryDraft.value = {
    path: '',
    name: '',
    isDir: false,
    targetBoxId: allCategoryBoxes.value[0]?.id ?? '',
    iconDataUrl: null,
  };
  externalEntryOpen.value = true;
}

async function handleCompleteOnboarding(payload: {
  presetId: IdentityPresetId;
  themeId: ThemeId;
  hideNativeIcons: boolean;
  aiConfig?: AiConfig;
}): Promise<void> {
  if (!config.value || !workspacesData.value) return;
  const result = buildPresetState(
    payload.presetId,
    mergedItems.value,
    workspacesData.value,
    config.value,
  );
  result.config.themeId = payload.themeId;
  result.config.onboardingCompleted = true;
  result.config.restoreNativeIconsOnExit = true;
  config.value = result.config;
  workspacesData.value = result.workspacesData;
  applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
  await Promise.all([tauriBridge.saveConfig(config.value), persistWorkspaces()]);
  if (payload.aiConfig?.apiKey?.trim()) {
    await tauriBridge.pluginStorageSet('com.stellar.ai-copilot', 'config', payload.aiConfig);
  }
  if (payload.hideNativeIcons) {
    await tauriBridge.toggleNativeDesktopIcons();
  }
  onboardingOpen.value = false;
  showToast(`✦ 星空工作台已就绪！已为您自动归类 ${result.organizedCount} 个桌面项目`);
}

async function handleSkipOnboarding(): Promise<void> {
  if (config.value) {
    config.value.onboardingCompleted = true;
    await tauriBridge.saveConfig(config.value);
  }
  onboardingOpen.value = false;
}

function handlePreviewOnboardingTheme(themeId: ThemeId): void {
  if (!config.value) return;
  config.value.themeId = themeId;
  applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
}

const otherWorkspaces = computed(() =>
  (workspacesData.value?.workspaces ?? [])
    .filter((w) => w.id !== activeWorkspace.value?.id)
    .map((w) => ({ id: w.id, name: w.name })),
);

async function handleMoveBoxToWorkspace(widgetId: string, targetWorkspaceId: string): Promise<void> {
  if (!workspacesData.value || !activeWorkspace.value) return;
  const srcBox = activeWorkspace.value.widgets.find((w) => w.id === widgetId);
  const dstWs = workspacesData.value.workspaces.find((w) => w.id === targetWorkspaceId);
  if (!srcBox || !dstWs) return;
  pushUndo(`迁移「${srcBox.title}」到「${dstWs.name}」`);
  const res = moveWidgetToWorkspace(
    workspacesData.value,
    activeWorkspace.value.id,
    widgetId,
    targetWorkspaceId,
  );
  if (res.moved) {
    workspacesData.value = res.data;
    await persistWorkspaces();
    showToast(`已将「${srcBox.title}」连同全部图标迁移至「${dstWs.name}」`, true);
  }
}

async function handleMoveBoxToNewWorkspace(widgetId: string): Promise<void> {
  if (!workspacesData.value || !activeWorkspace.value) return;
  const srcBox = activeWorkspace.value.widgets.find((w) => w.id === widgetId);
  if (!srcBox) return;
  pushUndo(`新建星域并移入「${srcBox.title}」`);
  const newId = `ws-${Date.now().toString(36)}`;
  const newName = `新星域 ${workspacesData.value.workspaces.length + 1}`;
  workspacesData.value.workspaces.push({
    id: newId,
    name: newName,
    widgets: [],
  });
  const res = moveWidgetToWorkspace(
    workspacesData.value,
    activeWorkspace.value.id,
    widgetId,
    newId,
  );
  if (res.moved) {
    workspacesData.value = res.data;
    workspacesData.value.activeWorkspaceId = newId;
    await persistWorkspaces();
    showToast(`已新建「${newName}」并移入「${srcBox.title}」`, true);
  }
}

async function handleAddSystemShortcut(kind: 'this_pc' | 'recycle_bin' | 'task_manager'): Promise<void> {
  if (!workspacesData.value || !activeWorkspace.value) return;
  const presets = {
    this_pc: {
      path: 'shell:MyComputerFolder',
      name: '此电脑',
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><defs><linearGradient id="g" x1="0" y1="0" x2="48" y2="48"><stop offset="0%" stop-color="#38bdf8"/><stop offset="100%" stop-color="#2563eb"/></linearGradient></defs><rect x="6" y="8" width="36" height="25" rx="4" fill="url(#g)"/><rect x="10" y="12" width="28" height="17" rx="2" fill="#e0f2fe"/><path d="M18 37h12M24 33v4" stroke="#94a3b8" stroke-width="3" stroke-linecap="round"/></svg>`,
    },
    recycle_bin: {
      path: 'shell:RecycleBinFolder',
      name: '回收站',
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><defs><linearGradient id="g" x1="0" y1="0" x2="48" y2="48"><stop offset="0%" stop-color="#94a3b8"/><stop offset="100%" stop-color="#475569"/></linearGradient></defs><path d="M14 14h20l-2 26a3 3 0 0 1-3 3H19a3 3 0 0 1-3-3l-2-26z" fill="url(#g)"/><path d="M11 11h26" stroke="#cbd5e1" stroke-width="3.5" stroke-linecap="round"/><path d="M19 7h10" stroke="#94a3b8" stroke-width="3" stroke-linecap="round"/><path d="M20 20v15M24 20v15M28 20v15" stroke="#e2e8f0" stroke-width="2.2" stroke-linecap="round"/></svg>`,
    },
    task_manager: {
      path: 'taskmgr.exe',
      name: '任务管理器',
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><defs><linearGradient id="g" x1="0" y1="0" x2="48" y2="48"><stop offset="0%" stop-color="#34d399"/><stop offset="100%" stop-color="#0d9488"/></linearGradient></defs><rect x="6" y="8" width="36" height="32" rx="6" fill="url(#g)"/><path d="M11 27h6l4-10 5 16 4-9h7" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>`,
    },
  } as const;
  const spec = presets[kind];
  const iconDataUrl = `data:image/svg+xml;utf8,${encodeURIComponent(spec.svg)}`;
  const existing = workspacesData.value.externalEntries ?? [];
  if (!existing.some((e) => e.path === spec.path)) {
    workspacesData.value.externalEntries = [
      ...existing,
      {
        path: spec.path,
        name: spec.name,
        extension: kind === 'task_manager' ? 'exe' : '',
        source: 'external_ref',
        isDir: false,
        iconDataUrl,
        modifiedMs: Date.now(),
      },
    ];
  }
  workspacesData.value.customIcons = {
    ...(workspacesData.value.customIcons ?? {}),
    [spec.path]: iconDataUrl,
  };
  mergeIconCache({ [spec.path]: iconDataUrl });
  const targetBoxId = allCategoryBoxes.value[0]?.id || 'box-inbox';
  workspacesData.value = moveItemsToBox(workspacesData.value, [spec.path], targetBoxId);
  await persistWorkspaces();
  showToast(`已添加系统图标「${spec.name}」`);
}

async function handleCreateMappedFolderBox(): Promise<void> {
  if (!activeWorkspace.value) return;
  const picked = await tauriBridge.pickPathDialog(true);
  if (!picked) return;
  const folderName = picked.split(/[\\/]/).filter(Boolean).pop() || '映射目录';
  pushUndo(`映射文件夹「${folderName}」`);
  const slot = findNextOpenSlot(activeWorkspace.value.widgets, 4, 4);
  activeWorkspace.value.widgets.push({
    id: `box-map-${Date.now().toString(36)}`,
    pluginId: 'com.stellar.icon-box',
    title: folderName,
    col: slot.col,
    row: slot.row,
    w: 4,
    h: 4,
    collapsed: false,
    mappedFolderPath: picked,
    itemPaths: [],
  });
  await persistWorkspaces();
  showToast(`已映射真实文件夹「${folderName}」（只读同步）`, true);
}

async function handleMergeBoxes(widgetId: string, targetWidgetId: string): Promise<void> {
  if (!activeWorkspace.value) return;
  const src = activeWorkspace.value.widgets.find((w) => w.id === widgetId);
  const dst = activeWorkspace.value.widgets.find((w) => w.id === targetWidgetId);
  if (!src || !dst || src.isInbox || dst.isInbox) return;
  pushUndo(`合并「${src.title}」到标签组`);
  const groupId = dst.tabGroupId || `tg-${Date.now().toString(36)}`;
  dst.tabGroupId = groupId;
  src.tabGroupId = groupId;
  src.col = dst.col;
  src.row = dst.row;
  src.w = dst.w;
  src.h = dst.h;
  await persistWorkspaces();
  showToast(`已将「${src.title}」合并至「${dst.title}」标签组`, true);
}

async function handleUngroupBox(widgetId: string): Promise<void> {
  if (!activeWorkspace.value) return;
  const box = activeWorkspace.value.widgets.find((w) => w.id === widgetId);
  if (!box?.tabGroupId) return;
  pushUndo(`拆分「${box.title}」`);
  const slot = findNextOpenSlot(activeWorkspace.value.widgets, box.w, box.h);
  delete box.tabGroupId;
  box.col = slot.col;
  box.row = slot.row;
  await persistWorkspaces();
  showToast(`已将「${box.title}」从标签组拆分`, true);
}

async function handleApplyLayoutPreset(preset: LayoutPresetId): Promise<void> {
  if (!activeWorkspace.value) return;
  pushUndo('一键美学排版');
  activeWorkspace.value.widgets = applyLayoutPreset(activeWorkspace.value.widgets, preset);
  if (currentTopologyKey.value) {
    capturePageTopologySnapshot(activeWorkspace.value, currentTopologyKey.value);
  }
  await persistWorkspaces();
  const label = preset === 'hero-left' ? '左主右辅' : preset === 'three-col' ? '均衡三栏' : '紧凑网格';
  showToast(`已应用排版：${label}`);
}

async function handleCompactAlign(): Promise<void> {
  if (!activeWorkspace.value) return;
  pushUndo('紧凑自动对齐');
  activeWorkspace.value.widgets = compactLayoutWidgets(activeWorkspace.value.widgets);
  if (currentTopologyKey.value) {
    capturePageTopologySnapshot(activeWorkspace.value, currentTopologyKey.value);
  }
  await persistWorkspaces();
  showToast('已完成紧凑自动对齐（Ctrl+Z 可撤销）');
}

const mappedDropModal = ref<{
  paths: string[];
  targetBoxId: string;
  targetDir: string;
  boxTitle: string;
} | null>(null);

async function resolveMappedDrop(mode: 'copy' | 'move' | 'shortcut'): Promise<void> {
  const modal = mappedDropModal.value;
  mappedDropModal.value = null;
  if (!modal || !workspacesData.value) return;
  if (mode === 'shortcut') {
    const entries = await tauriBridge.inspectExternalPaths(modal.paths);
    if (entries.length === 0) return;
    pushUndo('拖入外部快捷方式');
    const existingDesktop = new Set(scannedItems.value.map((i) => i.path));
    const newExt = [...(workspacesData.value.externalEntries ?? [])];
    for (const entry of entries) {
      if (!existingDesktop.has(entry.path) && !newExt.some((e) => e.path === entry.path)) {
        newExt.push(entry);
      }
    }
    workspacesData.value = moveItemsToBox(
      { ...workspacesData.value, externalEntries: newExt },
      entries.map((e) => e.path),
      modal.targetBoxId,
    );
    await persistWorkspaces();
    showToast(`已添加 ${entries.length} 项快捷方式`);
    return;
  }
  try {
    const count = await tauriBridge.transferFilesToFolder(modal.paths, modal.targetDir, mode);
    showToast(`${mode === 'move' ? '移动' : '复制'}了 ${count} 个项目到「${modal.boxTitle}」`);
  } catch (err) {
    showToast(`操作失败：${String(err)}`);
  }
}

const recoverySnapshotModal = ref<{
  filename: string;
  createdAtMs: number;
  sizeBytes: number;
} | null>(null);

async function confirmRecoveryRestore(): Promise<void> {
  const snap = recoverySnapshotModal.value;
  recoverySnapshotModal.value = null;
  if (!snap) return;
  await handleRestoreSnapshot(snap.filename);
  await tauriBridge.dismissRecoveryPrompt().catch(() => {});
}

async function dismissRecoveryModal(): Promise<void> {
  recoverySnapshotModal.value = null;
  await tauriBridge.dismissRecoveryPrompt().catch(() => {});
}

const privacyShieldActive = ref(false);
const privacyShieldPrevUnlockedIds = ref<string[]>([]);

async function handleTogglePrivacyShield(): Promise<void> {
  if (!workspacesData.value) return;
  if (!privacyShieldActive.value) {
    const unlockedIds: string[] = [];
    for (const ws of workspacesData.value.workspaces) {
      for (const w of ws.widgets) {
        if (!w.isInbox && !w.locked) {
          unlockedIds.push(w.id);
          w.locked = true;
        }
      }
    }
    privacyShieldPrevUnlockedIds.value = unlockedIds;
    privacyShieldActive.value = true;
    await persistWorkspaces();
    showToast('已开启一键隐私保护，所有分类盒已遮罩上锁');
  } else {
    const restoreSet = new Set(privacyShieldPrevUnlockedIds.value);
    for (const ws of workspacesData.value.workspaces) {
      for (const w of ws.widgets) {
        if (restoreSet.has(w.id)) {
          w.locked = false;
        }
      }
    }
    privacyShieldPrevUnlockedIds.value = [];
    privacyShieldActive.value = false;
    await persistWorkspaces();
    showToast('已解除一键隐私保护');
  }
}

const migrationBusy = ref(false);
const migrationFileInputRef = ref<HTMLInputElement | null>(null);

async function handleExportMigrationBundle(): Promise<void> {
  if (migrationBusy.value) return;
  migrationBusy.value = true;
  try {
    const outPath = await tauriBridge.exportMigrationBundle();
    showToast(`已导出换机迁移包：${outPath}`);
  } catch (err) {
    showToast(`导出迁移包失败：${String(err)}`);
  } finally {
    migrationBusy.value = false;
  }
}

async function onMigrationFileChange(e: Event): Promise<void> {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  migrationBusy.value = true;
  try {
    const raw = await file.text();
    const report = await tauriBridge.importMigrationBundle(raw);
    const [loadedConfig, loadedWs] = await Promise.all([
      tauriBridge.loadConfig(),
      tauriBridge.loadWorkspaces(),
    ]);
    config.value = loadedConfig;
    workspacesData.value = loadedWs;
    applyThemeToRoot(loadedConfig, activeWorkspace.value?.accentColor);
    await tauriBridge.setFloatingBallVisible(loadedConfig.floatingBallEnabled);
    await tauriBridge.updateGlobalHotkey(loadedConfig.hotkeyEnabled, loadedConfig.hotkey);
    await refreshDesktopItems();
    showToast(
      `已导入 ${report.workspacesCount} 个星域（保留 ${report.keptWebEntries} 个网址，过滤 ${report.filteredLocalPaths} 条本机死链）`,
    );
  } catch (err) {
    showToast(`导入迁移包失败：${String(err)}`);
  } finally {
    migrationBusy.value = false;
    input.value = '';
  }
}

function onBatchMoveSelect(e: Event): void {
  const sel = e.target as HTMLSelectElement;
  const targetId = sel.value;
  sel.value = '';
  if (!targetId || selectedPaths.value.size === 0) return;
  void handleMoveItems(Array.from(selectedPaths.value), targetId);
}

const bookmarkFileInputRef = ref<HTMLInputElement | null>(null);
const bookmarkModal = ref<{
  items: ParsedBookmark[];
  selectedUrls: Set<string>;
  search: string;
  folder: string;
  targetBoxId: string;
} | null>(null);

const bookmarkFolders = computed(() => {
  if (!bookmarkModal.value) return [];
  return Array.from(new Set(bookmarkModal.value.items.map((i) => i.folder)));
});

const filteredBookmarks = computed(() => {
  const m = bookmarkModal.value;
  if (!m) return [];
  const q = m.search.trim().toLowerCase();
  return m.items.filter((item) => {
    if (m.folder !== '__all__' && item.folder !== m.folder) return false;
    if (!q) return true;
    return (
      item.title.toLowerCase().includes(q) ||
      item.url.toLowerCase().includes(q) ||
      item.folder.toLowerCase().includes(q)
    );
  });
});

async function onBookmarkFileChange(e: Event): Promise<void> {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  try {
    const html = await file.text();
    const parsed = parseNetscapeBookmarksHtml(html);
    if (parsed.length === 0) {
      showToast('未在该 HTML 文件中解析到有效书签');
      return;
    }
    const defaultBox =
      allCategoryBoxes.value.find(
        (b) => !workspacesData.value?.workspaces.flatMap((w) => w.widgets).find((x) => x.id === b.id)?.mappedFolderPath,
      )?.id || 'box-inbox';
    bookmarkModal.value = {
      items: parsed,
      selectedUrls: new Set(),
      search: '',
      folder: '__all__',
      targetBoxId: defaultBox,
    };
  } catch (err) {
    showToast(`读取书签失败：${String(err)}`);
  } finally {
    input.value = '';
  }
}

function toggleBookmarkSelect(url: string): void {
  if (!bookmarkModal.value) return;
  const next = new Set(bookmarkModal.value.selectedUrls);
  if (next.has(url)) next.delete(url);
  else next.add(url);
  bookmarkModal.value.selectedUrls = next;
}

function selectAllFilteredBookmarks(): void {
  if (!bookmarkModal.value) return;
  const next = new Set(bookmarkModal.value.selectedUrls);
  for (const b of filteredBookmarks.value) next.add(b.url);
  bookmarkModal.value.selectedUrls = next;
}

async function confirmImportBookmarks(): Promise<void> {
  const m = bookmarkModal.value;
  if (!m || !workspacesData.value || m.selectedUrls.size === 0) return;
  const chosen = m.items.filter((i) => m.selectedUrls.has(i.url));
  const targetBoxId = m.targetBoxId;
  bookmarkModal.value = null;

  pushUndo('导入浏览器书签');
  const existingExt = [...(workspacesData.value.externalEntries ?? [])];
  const existingSet = new Set(existingExt.map((e) => e.path));
  const customIcons = { ...(workspacesData.value.customIcons ?? {}) };
  const addedPaths: string[] = [];

  for (const b of chosen) {
    if (!existingSet.has(b.url)) {
      existingExt.push({
        path: b.url,
        name: b.title,
        extension: 'url',
        source: 'external_ref',
        isDir: false,
        modifiedMs: Date.now(),
      });
      existingSet.add(b.url);
    }
    if (b.iconDataUrl) {
      customIcons[b.url] = b.iconDataUrl;
    }
    addedPaths.push(b.url);
  }

  let nextWs: WorkspacesData = {
    ...workspacesData.value,
    externalEntries: existingExt,
    customIcons,
  };
  nextWs = moveItemsToBox(nextWs, addedPaths, targetBoxId);
  workspacesData.value = nextWs;
  await persistWorkspaces();
  showToast(`已导入 ${addedPaths.length} 个浏览器书签（Ctrl+Z 可撤销）`);
}

const ruleReorgModal = ref<{
  scope: 'inbox' | 'all';
  suggestions: RuleReorgSuggestion[];
  selectedPaths: Set<string>;
} | null>(null);

function loadRuleReorgForScope(scope: 'inbox' | 'all'): RuleReorgSuggestion[] {
  if (!workspacesData.value || !config.value) return [];
  return computeRuleReorgPlan(
    workspacesData.value,
    mergedItems.value,
    config.value,
    scope,
  );
}

function openRuleReorgPreview(preferredScope: 'inbox' | 'all' = 'inbox'): void {
  let scope: 'inbox' | 'all' = preferredScope;
  let suggestions = loadRuleReorgForScope(scope);
  if (suggestions.length === 0 && scope === 'inbox') {
    const allSuggestions = loadRuleReorgForScope('all');
    if (allSuggestions.length > 0) {
      scope = 'all';
      suggestions = allSuggestions;
    }
  }
  if (suggestions.length === 0) {
    showToast('当前桌面图标均已符合最新分流规则，无需调整');
    return;
  }
  ruleReorgModal.value = {
    scope,
    suggestions,
    selectedPaths: new Set(suggestions.map((s) => s.path)),
  };
}

function switchRuleReorgScope(scope: 'inbox' | 'all'): void {
  if (!ruleReorgModal.value) return;
  const suggestions = loadRuleReorgForScope(scope);
  ruleReorgModal.value = {
    scope,
    suggestions,
    selectedPaths: new Set(suggestions.map((s) => s.path)),
  };
}

function toggleRuleReorgSelect(path: string): void {
  if (!ruleReorgModal.value) return;
  const next = new Set(ruleReorgModal.value.selectedPaths);
  if (next.has(path)) next.delete(path);
  else next.add(path);
  ruleReorgModal.value.selectedPaths = next;
}

async function applyRuleReorgPlan(): Promise<void> {
  const m = ruleReorgModal.value;
  if (!m || !workspacesData.value || m.selectedPaths.size === 0) return;
  const chosen = m.suggestions.filter((s) => m.selectedPaths.has(s.path));
  ruleReorgModal.value = null;

  pushUndo('规则预览智能重排');
  const grouped = new Map<string, string[]>();
  for (const s of chosen) {
    const list = grouped.get(s.toBoxId) ?? [];
    list.push(s.path);
    grouped.set(s.toBoxId, list);
  }
  let nextWs = workspacesData.value;
  for (const [boxId, paths] of grouped.entries()) {
    nextWs = moveItemsToBox(nextWs, paths, boxId);
  }
  workspacesData.value = nextWs;
  await persistWorkspaces();
  showToast(`已按规则归类 ${chosen.length} 个图标（Ctrl+Z 可撤销）`);
}

async function handleWorkbenchPaletteAction(actionId: string): Promise<void> {
  switch (actionId) {
    case 'compact-align':
      await handleCompactAlign();
      break;
    case 'clear-cache':
      await handleClearCaches();
      break;
    case 'create-snapshot':
      await handleCreateSnapshot();
      break;
    case 'export-diagnostic':
      await handleExportDiagnosticBundle();
      break;
    case 'open-settings':
      settingsTab.value = 'general';
      settingsOpen.value = true;
      break;
    case 'toggle-theme':
      if (config.value) {
        config.value.themeId = config.value.themeId === 'frost-light' ? 'starlight-mist' : 'frost-light';
        applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
        await updateConfig();
        showToast(`已切换为${config.value.themeId === 'frost-light' ? '浅雾白' : '星雾深空'}主题`);
      }
      break;
    case 'toggle-minimal-chrome':
      if (config.value) {
        config.value.minimalChrome = !config.value.minimalChrome;
        await updateConfig();
        showToast(config.value.minimalChrome ? '已进入观星沉浸态（鼠标贴顶可呼出顶栏）' : '已退出观星沉浸态');
      }
      break;
    case 'toggle-workbench-mode':
      if (config.value) {
        await setWorkbenchMode(config.value.workbenchMode === 'stellar' ? 'glass' : 'stellar');
      }
      break;
    case 'open-meteor-capture':
      meteorCaptureOpen.value = true;
      break;
    case 'toggle-native-icons':
      await tauriBridge.toggleNativeDesktopIcons();
      break;
    case 'toggle-privacy-shield':
      await handleTogglePrivacyShield();
      break;
    case 'preview-rule-reorg':
      openRuleReorgPreview();
      break;
    case 'import-bookmarks':
      bookmarkFileInputRef.value?.click();
      break;
  }
}

async function setWorkspaceBackground(bg: { mode: 'system' | 'gradient' | 'image'; gradientId?: string; imagePath?: string; dim?: number }): Promise<void> {
  if (!activeWorkspace.value) return;
  activeWorkspace.value.background = bg;
  await persistWorkspaces();
}

async function pickWorkspaceBgImage(): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(false);
  if (!picked) return;
  await setWorkspaceBackground({ mode: 'image', imagePath: picked, dim: activeWorkspace.value?.background?.dim ?? 25 });
}

const workspaceBgStyle = computed(() => {
  const bg = activeWorkspace.value?.background;
  if (!bg || bg.mode === 'system') return {};
  if (bg.mode === 'gradient') {
    const g = WORKSPACE_GRADIENTS.find((x) => x.id === bg.gradientId) ?? WORKSPACE_GRADIENTS[0];
    return { background: g.css };
  }
  if (bg.mode === 'image' && workspaceBgImageUrl.value) {
    return {
      backgroundImage: `url("${workspaceBgImageUrl.value}")`,
      backgroundSize: 'cover',
      backgroundPosition: 'center',
    };
  }
  return {};
});

watch(
  () => activeWorkspace.value?.background,
  async (bg) => {
    if (bg?.mode === 'image' && bg.imagePath) {
      try {
        workspaceBgImageUrl.value = await tauriBridge.readLocalImageDataUrl(bg.imagePath);
      } catch {
        workspaceBgImageUrl.value = null;
      }
    } else {
      workspaceBgImageUrl.value = null;
    }
  },
  { immediate: true, deep: true },
);

async function saveExternalModal(): Promise<void> {
  if (!workspacesData.value) return;
  const rawPath = externalModal.value.path.trim();
  if (!rawPath) return;

  const isUrl = rawPath.startsWith('http://') || rawPath.startsWith('https://');
  const inferredName =
    externalModal.value.name.trim() ||
    (isUrl
      ? rawPath.replace(/^https?:\/\//, '').split('/')[0] || rawPath
      : rawPath.split(/[\\/]/).filter(Boolean).pop() || rawPath);

  const extMatch = !externalModal.value.isDir && !isUrl ? rawPath.split('.').pop() ?? '' : isUrl ? 'url' : '';
  const entry: DesktopItem = {
    path: rawPath,
    name: inferredName,
    extension: extMatch === rawPath ? '' : extMatch,
    source: 'external_ref',
    isDir: externalModal.value.isDir && !isUrl,
    iconDataUrl: fetchedWebIcon.value ?? undefined,
    modifiedMs: Date.now(),
  };

  const existing = workspacesData.value.externalEntries ?? [];
  if (!existing.some((e) => e.path === entry.path)) {
    workspacesData.value.externalEntries = [...existing, entry];
  }

  if (externalModal.value.targetBoxId) {
    const target = workspacesData.value.workspaces
      .flatMap((ws) => ws.widgets)
      .find((w) => w.id === externalModal.value.targetBoxId && !w.isInbox);
    if (target && !target.itemPaths.includes(entry.path)) {
      target.itemPaths.push(entry.path);
    }
  }

  externalModal.value.open = false;
  if (fetchedWebIcon.value) {
    mergeIconCache({ [entry.path]: fetchedWebIcon.value });
  }
  fetchedWebIcon.value = null;
  await persistWorkspaces();
  void hydrateIcons([entry]);
  showToast(`已添加外部入口：${entry.name}`);
}

async function handleRemoveExternal(itemPath: string): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value.externalEntries = (workspacesData.value.externalEntries ?? []).filter(
    (e) => e.path !== itemPath,
  );
  for (const ws of workspacesData.value.workspaces) {
    for (const w of ws.widgets) {
      w.itemPaths = w.itemPaths.filter((p) => p !== itemPath);
    }
  }
  await persistWorkspaces();
  showToast('已移除外部快捷入口');
}

async function createCategoryBox(): Promise<void> {
  addMenuOpen.value = false;
  if (!workspacesData.value || !activeWorkspace.value) return;
  const widgets = activeWorkspace.value.widgets;
  const { col, row } = findNextOpenSlot(widgets, 4, 5);

  widgets.push({
    id: `box-${Date.now()}`,
    pluginId: 'com.stellar.icon-box',
    title: `新分类盒 ${widgets.length + 1}`,
    col,
    row,
    w: 4,
    h: 5,
    viewMode: 'grid',
    autoRollup: false,
    isInbox: false,
    itemPaths: [],
  });
  await persistWorkspaces();
}

async function createWorkspacePage(): Promise<void> {
  if (!workspacesData.value) return;
  const idx = workspacesData.value.workspaces.length + 1;
  const newId = `ws-${Date.now()}`;
  workspacesData.value.workspaces.push({
    id: newId,
    name: `星域 ${idx}`,
    widgets: [
      {
        id: `box-${Date.now()}`,
        pluginId: 'com.stellar.icon-box',
        title: '快捷分组',
        col: 1,
        row: 1,
        w: 6,
        h: 5,
        viewMode: 'grid',
        autoRollup: false,
        isInbox: false,
        itemPaths: [],
      },
    ],
  });
  workspacesData.value.activeWorkspaceId = newId;
  await persistWorkspaces();
}

async function switchWorkspace(id: string): Promise<void> {
  if (!workspacesData.value || workspacesData.value.activeWorkspaceId === id) return;
  workspacesData.value.activeWorkspaceId = id;
  selectedPaths.value = new Set();
  if (config.value) {
    applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
  }
  await persistWorkspaces();
}

async function setWorkspaceAccentColor(id: string, color?: string): Promise<void> {
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  const ws = workspacesData.value?.workspaces.find((w) => w.id === id);
  if (!ws) return;
  ws.accentColor = color;
  if (config.value && activeWorkspace.value?.id === id) {
    applyThemeToRoot(config.value, color);
  }
  await persistWorkspaces();
}

async function handleRunWorkflow(scene: WorkflowScene): Promise<void> {
  for (const target of scene.targets) {
    await tauriBridge.launchItem(target, false);
  }
  showToast(`已启动工作流「${scene.name}」(${scene.targets.length} 项)`);
}

async function handleSaveWorkflow(scene: WorkflowScene): Promise<void> {
  if (!workspacesData.value) return;
  const list = workspacesData.value.workflows ?? [];
  workspacesData.value.workflows = [...list, scene];
  await persistWorkspaces();
  showToast(`已保存工作流场景「${scene.name}」`);
}

async function handleDeleteWorkflow(id: string): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value.workflows = (workspacesData.value.workflows ?? []).filter((w) => w.id !== id);
  await persistWorkspaces();
}

function handleAskAiFromPalette(prompt: string): void {
  aiInitialPrompt.value = prompt;
  aiOpen.value = true;
}

async function handleQuickCapture(payload: { kind: 'todo' | 'note'; text: string }): Promise<void> {
  const notesWidget = workspacesData.value?.workspaces
    .flatMap((ws) => ws.widgets)
    .find((w) => w.pluginId === 'com.stellar.sticky-notes');
  const storageId = notesWidget ? `notes_${notesWidget.id}` : 'notes_default';
  const saved =
    (await tauriBridge.pluginStorageGet<{
      mode?: 'note' | 'todo';
      noteText?: string;
      todos?: Array<{ id: string; text: string; done: boolean; priority?: string }>;
    }>(storageId, 'state')) ?? {};

  if (payload.kind === 'todo') {
    const todos = [
      { id: String(Date.now()), text: payload.text, done: false, priority: 'normal' },
      ...(saved.todos ?? []),
    ];
    await tauriBridge.pluginStorageSet(storageId, 'state', {
      mode: 'todo',
      noteText: saved.noteText ?? '',
      todos,
    });
    showToast(`已添加待办：${payload.text}`);
  } else {
    const stamp = new Date().toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' });
    const line = `[${stamp}] ${payload.text}`;
    const noteText = saved.noteText ? `${saved.noteText}\n${line}` : line;
    await tauriBridge.pluginStorageSet(storageId, 'state', {
      mode: 'note',
      noteText,
      todos: saved.todos ?? [],
    });
    showToast(`已记录便签：${payload.text}`);
  }
  pluginActionBus.emitPluginDataChanged('com.stellar.sticky-notes');
}

const externalPluginsMeta = ref<ExternalPluginMeta[]>([]);

const aiAgentContext = computed<WorkbenchAgentContext>(() => {
  const busTools = pluginActionBus.listTools().map((t) => ({
    toolId: t.toolId,
    pluginId: t.pluginId,
    pluginName: t.pluginName,
    description: t.description,
    risk: t.risk,
    paramsHint: t.paramsHint,
  }));
  const busIds = new Set(busTools.map((t) => t.toolId));
  for (const ext of externalPluginsMeta.value) {
    for (const spec of ext.agentTools ?? []) {
      const toolId = `${ext.id}.${spec.name}`;
      if (!busIds.has(toolId)) {
        busTools.push({
          toolId,
          pluginId: ext.id,
          pluginName: ext.name,
          description: spec.description,
          risk: spec.risk === 'safe' ? 'safe' : 'confirm',
          paramsHint: spec.paramsHint,
        });
      }
    }
  }
  return {
    activeWorkspaceId: activeWorkspace.value?.id ?? '',
    workspaces: (workspacesData.value?.workspaces ?? []).map((w) => ({ id: w.id, name: w.name })),
    boxes: allCategoryBoxes.value.map((b) => ({ id: b.id, title: b.label })),
    items: mergedItems.value.map((i) => ({
      path: i.path,
      name: i.alias || i.name,
      alias: i.alias,
      category: i.isDir ? 'folder' : (i.extension === 'lnk' || i.extension === 'exe' ? 'app' : 'doc'),
    })),
    workflows: (workspacesData.value?.workflows ?? []).map((w) => ({ id: w.id, name: w.name })),
    widgets: BUILTIN_WIDGET_CATALOG.map((w) => ({
      pluginId: w.pluginId,
      name: w.name,
      defaultW: w.defaultW,
      defaultH: w.defaultH,
    })),
    themes: THEME_PRESETS.map((t) => ({ id: t.id, name: t.name })),
    activePluginIds: (activeWorkspace.value?.widgets ?? []).map((w) => w.pluginId),
    pluginTools: busTools,
  };
});

async function executeAgentActions(actions: WorkbenchAction[]): Promise<AgentExecutionResult[]> {
  const logs: AgentExecutionResult[] = [];
  for (const act of actions) {
    try {
    if (act.type === 'launch_items') {
      for (const p of act.paths) {
        await handleLaunch(p, false);
      }
      logs.push({ text: act.summary });
    } else if (act.type === 'run_workflow') {
      const wf = workspacesData.value?.workflows?.find((w) => w.id === act.workflowId);
      if (wf) {
        await handleRunWorkflow(wf);
        logs.push({ text: act.summary });
      }
    } else if (act.type === 'pin_dock') {
      await handlePinDropPaths(act.paths);
      logs.push({ text: act.summary });
    } else if (act.type === 'switch_workspace') {
      await switchWorkspace(act.workspaceId);
      logs.push({ text: act.summary });
    } else if (act.type === 'create_workspace') {
      if (workspacesData.value) {
        const id = `ws-${Date.now().toString(36)}`;
        workspacesData.value.workspaces.push({
          id,
          name: act.name,
          widgets: [
            {
              id: `box-${Date.now().toString(36)}`,
              pluginId: 'com.stellar.icon-box',
              title: `${act.name}收纳盒`,
              col: 1,
              row: 1,
              w: 4,
              h: 4,
              itemPaths: [],
            },
          ],
        });
        workspacesData.value.activeWorkspaceId = id;
        await persistWorkspaces();
        logs.push({ text: act.summary });
      }
    } else if (act.type === 'create_box') {
      if (activeWorkspace.value) {
        pushUndo(`新建分类盒「${act.title}」`);
        const slot = findNextOpenSlot(activeWorkspace.value.widgets, 4, 4);
        activeWorkspace.value.widgets.push({
          id: `box-${Date.now().toString(36)}`,
          pluginId: 'com.stellar.icon-box',
          title: act.title,
          col: slot.col,
          row: slot.row,
          w: 4,
          h: 4,
          itemPaths: [],
        });
        await persistWorkspaces();
        logs.push({ text: act.summary });
      }
    } else if (act.type === 'add_widget') {
      await handleAddWidget({ pluginId: act.pluginId, title: act.title, w: act.w, h: act.h });
      logs.push({ text: act.summary });
    } else if (act.type === 'set_theme') {
      if (config.value) {
        config.value.themeId = act.themeId;
        applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
        await tauriBridge.saveConfig(config.value);
        logs.push({ text: act.summary });
      }
    } else if (act.type === 'toggle_native_icons') {
      await tauriBridge.toggleNativeDesktopIcons();
      logs.push({ text: act.summary });
    } else if (act.type === 'hide_workbench') {
      await handleOneClickHide();
      logs.push({ text: act.summary });
    } else if (act.type === 'move_items') {
      await handleMoveItems(act.paths, act.targetBoxId);
      logs.push({ text: act.summary });
    } else if (act.type === 'smart_organize') {
      await handleSmartOrganize();
      logs.push({ text: act.summary });
    } else if (act.type === 'invoke_plugin_tool') {
      try {
        const resultText = await pluginActionBus.invoke(act.toolId, act.args);
        const isMounted = (activeWorkspace.value?.widgets ?? []).some(
          (w) => w.pluginId === act.pluginId,
        );
        logs.push({
          text: resultText,
          suggestPinPluginId: isMounted ? undefined : act.pluginId,
          suggestPinTitle: isMounted ? undefined : act.pluginName,
        });
      } catch (err) {
        logs.push({
          text: `插件执行失败：${err instanceof Error ? err.message : String(err)}`,
        });
      }
    }
    } catch (err) {
      logs.push({
        text: `执行「${act.type}」失败：${err instanceof Error ? err.message : String(err)}`,
      });
    }
  }
  return logs;
}

async function handleApplyAiCategorize(plan: AiCategorizeSuggestion[]): Promise<void> {
  if (!workspacesData.value) return;
  pushUndo('AI 智能归类');
  let realMoved = 0;
  for (const step of plan) {
    const targetBox = workspacesData.value.workspaces
      .flatMap((ws) => ws.widgets)
      .find((w) => !w.isInbox && w.id === step.boxId);
    if (!targetBox) continue;
    const before = new Set(targetBox.itemPaths);
    workspacesData.value = moveItemsToBox(workspacesData.value, step.itemPaths, step.boxId);
    const afterBox = workspacesData.value.workspaces
      .flatMap((ws) => ws.widgets)
      .find((w) => w.id === step.boxId);
    if (afterBox) {
      for (const p of afterBox.itemPaths) {
        if (!before.has(p)) realMoved += 1;
      }
    }
  }
  if (realMoved > 0) {
    await persistWorkspaces();
    showToast(`AI 已将 ${realMoved} 个图标整理到对应分类盒`, true);
  } else {
    showToast('未匹配到可移动的图标或目标分类盒，请重试 AI 归类');
  }
}

function startRenameWorkspace(id: string, currentName: string): void {
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  editingWorkspaceId.value = id;
  workspaceTitleDraft.value = currentName;
}

async function commitRenameWorkspace(): Promise<void> {
  const id = editingWorkspaceId.value;
  if (!id || !workspacesData.value) {
    editingWorkspaceId.value = null;
    return;
  }
  editingWorkspaceId.value = null;
  workspacesData.value = renameWorkspacePage(workspacesData.value, id, workspaceTitleDraft.value);
  await persistWorkspaces();
}

function openWorkspaceContextMenu(e: MouseEvent, ws: { id: string; name: string }): void {
  e.preventDefault();
  const maxX = Math.max(8, window.innerWidth - 156);
  const maxY = Math.max(8, window.innerHeight - 160);
  wsContextMenu.value = {
    id: ws.id,
    name: ws.name,
    x: Math.min(e.clientX, maxX),
    y: Math.min(e.clientY + 6, maxY),
  };
}

async function handleMoveWorkspace(id: string, dir: -1 | 1): Promise<void> {
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  if (!workspacesData.value) return;
  workspacesData.value = moveWorkspacePage(workspacesData.value, id, dir);
  await persistWorkspaces();
}

function requestDeleteWorkspace(id: string, name: string): void {
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  if (id === 'ws-home') {
    showToast('「星穹首页」受保护，不可删除');
    return;
  }
  deleteWorkspaceModal.value = { id, name };
}

async function confirmDeleteWorkspace(): Promise<void> {
  const target = deleteWorkspaceModal.value;
  if (!target || !workspacesData.value) return;
  deleteWorkspaceModal.value = null;
  workspacesData.value = deleteWorkspaceSafely(workspacesData.value, target.id);
  await persistWorkspaces();
  showToast(`已删除「${target.name}」，图标已安全回流至收件箱`);
}

async function handleImportBackup(e: Event): Promise<void> {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  try {
    const raw = await file.text();
    await tauriBridge.importBackupJson(raw);
    const [loadedConfig, loadedWs] = await Promise.all([
      tauriBridge.loadConfig(),
      tauriBridge.loadWorkspaces(),
    ]);
    config.value = loadedConfig;
    workspacesData.value = loadedWs;
    await tauriBridge.setFloatingBallVisible(loadedConfig.floatingBallEnabled);
    await tauriBridge.updateGlobalHotkey(loadedConfig.hotkeyEnabled, loadedConfig.hotkey);
    await refreshDesktopItems();
    void refreshCacheStats();
    showToast('已成功恢复配置与星域布局');
  } catch (err) {
    showToast(`导入失败：${err instanceof Error ? err.message : String(err)}`);
  } finally {
    input.value = '';
  }
}

async function updateConfig(): Promise<void> {
  if (config.value) {
    applyThemeToRoot(config.value);
    await tauriBridge.saveConfig(config.value);
  }
}

async function setWorkbenchMode(mode: 'glass' | 'stellar'): Promise<void> {
  if (!config.value) return;
  config.value.workbenchMode = mode;
  config.value.minimalChrome = mode === 'stellar';
  await updateConfig();
  showToast(
    mode === 'stellar'
      ? '已切换至「✦ 星空工作台」（已默认开启观星沉浸态）'
      : '已切换至「▣ 毛玻璃分类盒」',
  );
}

const STELLAR_WALLPAPERS: Array<{ id: 'milky-way' | 'orion-nebula' | 'polar-cosmos' | 'system'; name: string; url?: string }> = [
  { id: 'milky-way', name: '深空银河', url: milkyWayBg },
  { id: 'orion-nebula', name: '猎户星云', url: orionNebulaBg },
  { id: 'polar-cosmos', name: '极夜星穹', url: polarCosmosBg },
  { id: 'system', name: '透出系统壁纸' },
];

const activeStellarWallpaperUrl = computed(() => {
  const id = config.value?.stellarWallpaperId ?? 'milky-way';
  if (id === 'system') return '';
  return STELLAR_WALLPAPERS.find((w) => w.id === id)?.url ?? milkyWayBg;
});

const topFrequentPaths = computed<Set<string>>(() => {
  const counts = workspacesData.value?.launchCounts ?? {};
  const sorted = Object.entries(counts)
    .filter(([, c]) => c > 0)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 6)
    .map(([p]) => p);
  return new Set(sorted);
});

async function pickSearchDir(): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(true);
  if (picked) {
    newSearchDirDraft.value = picked;
    await addSearchDir();
  }
}

async function toggleAutoStart(): Promise<void> {
  if (!config.value) return;
  await tauriBridge.setAutostart(config.value.autoStart);
  await updateConfig();
}

async function syncHotkey(): Promise<void> {
  if (!config.value) return;
  try {
    await tauriBridge.updateGlobalHotkey(config.value.hotkeyEnabled, config.value.hotkey);
    await updateConfig();
    showToast(config.value.hotkeyEnabled ? `快捷键已更新为 ${config.value.hotkey}` : '已关闭全局快捷键');
  } catch (err) {
    showToast(`快捷键注册失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

async function toggleFloatingBall(): Promise<void> {
  if (!config.value) return;
  await tauriBridge.setFloatingBallVisible(config.value.floatingBallEnabled);
  await updateConfig();
}

async function addSearchDir(): Promise<void> {
  if (!config.value) return;
  const trimmed = newSearchDirDraft.value.trim();
  if (!trimmed) return;
  const dirs = config.value.searchDirs ?? [];
  if (!dirs.includes(trimmed)) {
    config.value.searchDirs = [...dirs, trimmed];
    await updateConfig();
    await rebuildIndexNow();
  }
  newSearchDirDraft.value = '';
}

async function removeSearchDir(dir: string): Promise<void> {
  if (!config.value) return;
  config.value.searchDirs = (config.value.searchDirs ?? []).filter((d) => d !== dir);
  await updateConfig();
  await rebuildIndexNow();
}

async function rebuildIndexNow(): Promise<void> {
  if (!config.value) return;
  await tauriBridge.rebuildFileIndex(config.value.searchDirs ?? []);
  setTimeout(async () => {
    indexStats.value = await tauriBridge.getIndexStats();
  }, 600);
  showToast('已开始后台重建文件索引');
}

async function handleExportBackup(): Promise<void> {
  const json = await tauriBridge.exportBackupJson();
  const blob = new Blob([json], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `stellar-workbench-backup-${new Date().toISOString().slice(0, 10)}.json`;
  a.click();
  URL.revokeObjectURL(url);
  showToast('已导出配置备份（同时已存至 backups/ 目录）');
}

async function addAutoRouteRule(): Promise<void> {
  if (!config.value) return;
  const name = newRuleDraft.value.name.trim();
  if (!name || !newRuleDraft.value.targetBoxId) return;

  const exts = newRuleDraft.value.extensions
    .split(/[,，\s]+/)
    .map((s) => s.trim().toLowerCase().replace(/^\./, ''))
    .filter(Boolean);
  const kw = newRuleDraft.value.keyword.trim();
  if (!newRuleDraft.value.onlyDir && exts.length === 0 && !kw) return;

  const rule: AutoRouteRule = {
    id: `rule-${Date.now()}`,
    name,
    enabled: true,
    extensions: exts.length > 0 ? exts : undefined,
    keyword: kw || undefined,
    onlyDir: newRuleDraft.value.onlyDir || undefined,
    targetBoxId: newRuleDraft.value.targetBoxId,
  };
  config.value.autoRouteRules.push(rule);
  newRuleDraft.value = {
    name: '',
    extensions: '',
    keyword: '',
    onlyDir: false,
    targetBoxId: allCategoryBoxes.value[0]?.id ?? 'box-docs',
  };
  await updateConfig();
}

async function deleteAutoRouteRule(ruleId: string): Promise<void> {
  if (!config.value) return;
  config.value.autoRouteRules = config.value.autoRouteRules.filter((r) => r.id !== ruleId);
  await updateConfig();
}

async function handleOneClickHide(): Promise<void> {
  settingsOpen.value = false;
  addMenuOpen.value = false;
  paletteOpen.value = false;
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  isElevated.value = false;
  await tauriBridge.hideWorkbench();
}

function onShellClick(): void {
  selectedPaths.value = new Set();
  addMenuOpen.value = false;
  wsContextMenu.value = null;
  canvasContextMenu.value = null;
  if (isElevated.value) {
    isElevated.value = false;
    void tauriBridge.dropWorkbench();
  }
}

function onEmptyDoubleClick(): void {
  if (isElevated.value) {
    isElevated.value = false;
    void tauriBridge.dropWorkbench();
  } else {
    void handleOneClickHide();
  }
}

function onGlobalKeydown(e: KeyboardEvent): void {
  const activeTag = (document.activeElement as HTMLElement | null)?.tagName;
  const isTyping = activeTag === 'INPUT' || activeTag === 'TEXTAREA' || activeTag === 'SELECT';

  if ((e.ctrlKey && e.key.toLowerCase() === 'k') || (e.key === '/' && !isTyping)) {
    e.preventDefault();
    paletteOpen.value = true;
  } else if (e.altKey && e.key.toLowerCase() === 'q' && !isTyping) {
    e.preventDefault();
    meteorCaptureOpen.value = !meteorCaptureOpen.value;
  } else if (e.ctrlKey && e.key.toLowerCase() === 'z' && !isTyping) {
    e.preventDefault();
    void performUndo();
  } else if (e.ctrlKey && /^[1-9]$/.test(e.key) && !isTyping) {
    const idx = Number.parseInt(e.key, 10) - 1;
    const targetWs = workspacesData.value?.workspaces[idx];
    if (targetWs) {
      e.preventDefault();
      void switchWorkspace(targetWs.id);
    }
  } else if (e.ctrlKey && e.key === 'Tab' && !isTyping) {
    const list = workspacesData.value?.workspaces ?? [];
    if (list.length > 1) {
      e.preventDefault();
      const curIdx = list.findIndex((w) => w.id === workspacesData.value?.activeWorkspaceId);
      const nextIdx = e.shiftKey
        ? (curIdx - 1 + list.length) % list.length
        : (curIdx + 1) % list.length;
      void switchWorkspace(list[nextIdx].id);
    }
  } else if (e.key === '?' && !isTyping && !paletteOpen.value) {
    e.preventDefault();
    shortcutsOpen.value = !shortcutsOpen.value;
  } else if (e.altKey && e.key.toLowerCase() === 'v' && !isTyping) {
    e.preventDefault();
    quickPasteOpen.value = !quickPasteOpen.value;
  } else if (e.altKey && /^[1-9]$/.test(e.key) && !isTyping) {
    const idx = Number.parseInt(e.key, 10) - 1;
    const targetItem = dockItems.value[idx];
    if (targetItem) {
      e.preventDefault();
      void handleLaunch(targetItem.path, false);
    }
  } else if (e.key === 'Delete' && !isTyping && selectedPaths.value.size > 0 && !paletteOpen.value) {
    e.preventDefault();
    void handleHideItems(Array.from(selectedPaths.value));
  } else if (
    e.code === 'Space' &&
    !isTyping &&
    !paletteOpen.value &&
    !quickLookPath.value &&
    selectedPaths.value.size === 1
  ) {
    e.preventDefault();
    quickLookPath.value = Array.from(selectedPaths.value)[0];
  } else if (e.key === 'Escape') {
    if (paletteOpen.value) {
      paletteOpen.value = false;
    } else if (quickPasteOpen.value) {
      quickPasteOpen.value = false;
    } else if (recycleConfirmModal.value) {
      recycleConfirmModal.value = null;
    } else if (deleteWorkspaceModal.value) {
      deleteWorkspaceModal.value = null;
    } else if (aliasModal.value) {
      aliasModal.value = null;
    } else if (shortcutsOpen.value) {
      shortcutsOpen.value = false;
    } else if (externalEntryOpen.value) {
      externalEntryOpen.value = false;
    } else if (externalModal.value.open) {
      externalModal.value.open = false;
    } else if (wsContextMenu.value) {
      wsContextMenu.value = null;
  canvasContextMenu.value = null;
    } else if (canvasContextMenu.value) {
      canvasContextMenu.value = null;
    } else if (addMenuOpen.value) {
      addMenuOpen.value = false;
    } else if (settingsOpen.value) {
      settingsOpen.value = false;
    } else if (isElevated.value) {
      isElevated.value = false;
      void tauriBridge.dropWorkbench();
    }
  }
}

let unlistenVisibility: (() => void) | null = null;
let bgClipTimer: ReturnType<typeof setInterval> | null = null;
let bgLastClipSeq = -1;

async function pollBackgroundClipboard(): Promise<void> {
  try {
    const img = await tauriBridge.readClipboardImage();
    if (img && img.seq !== bgLastClipSeq) {
      bgLastClipSeq = img.seq;
      const saved =
        (await tauriBridge.pluginStorageGet<
          Array<{ id: string; kind?: string; text: string; imagePath?: string; thumbDataUrl?: string; pinned: boolean }>
        >('com.stellar.clipboard', 'history')) ?? [];
      const filtered = saved.filter((e) => !(e.kind === 'image' && e.imagePath === img.filePath));
      filtered.unshift({
        id: String(Date.now()),
        kind: 'image',
        text: `截图 #${img.seq}`,
        imagePath: img.filePath,
        thumbDataUrl: img.thumbDataUrl,
        pinned: false,
      });
      await tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', filtered.slice(0, 25));
      return;
    }
    const txt = await tauriBridge.readClipboardText();
    if (txt && txt[0] !== bgLastClipSeq && txt[1]?.trim()) {
      bgLastClipSeq = txt[0];
      const saved =
        (await tauriBridge.pluginStorageGet<
          Array<{ id: string; kind?: string; text: string; imagePath?: string; thumbDataUrl?: string; pinned: boolean }>
        >('com.stellar.clipboard', 'history')) ?? [];
      const filtered = saved.filter((e) => !(e.kind !== 'image' && e.text === txt[1]));
      filtered.unshift({ id: String(Date.now()), kind: 'text', text: txt[1], pinned: false });
      await tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', filtered.slice(0, 25));
    }
  } catch {
    // Ignore transient clipboard lock
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onGlobalKeydown);
  window.addEventListener('mousedown', onGlobalMouseDown, { capture: true });
  window.addEventListener('blur', onGlobalBlur);
  unlistenVisibility = await initWorkbenchVisibilityListener();
  registerBuiltinPluginTools(
    (pluginId) => activeWorkspace.value?.widgets.find((w) => w.pluginId === pluginId)?.id ?? null,
  );
  void tauriBridge.listExternalPlugins().then((list) => {
    externalPluginsMeta.value = list;
  });
  void tauriBridge.listMonitors().then((list) => {
    monitors.value = list;
  });
  try {
    const [loadedConfig, loadedWs, paths, actualAutostart, stats] = await Promise.all([
      tauriBridge.loadConfig(),
      tauriBridge.loadWorkspaces(),
      tauriBridge.getDataPaths(),
      tauriBridge.getAutostart(),
      tauriBridge.getIndexStats(),
    ]);
    loadedConfig.autoStart = actualAutostart;
    loadedConfig.autoRouteRules = enrichAutoRouteRulesWithBuiltins(
      loadedConfig.autoRouteRules ?? [],
    ).map((r) => {
      if (r.id === 'rule-sys' && r.extensions && r.extensions.includes('lnk')) {
        return {
          ...r,
          extensions: undefined,
          keyword:
            '向日葵|todesk|rustdesk|teamviewer|anydesk|everything|listary|7-zip|winrar|bandizip|clash|v2ray|mihomo|flclash|utools|powertoys|snipaste|pixpin|sharex|geek|dism|rufus|cpu-z|gpu-z|hwinfo|aida64|图吧工具箱|火绒|卡巴斯基|任务管理器|控制面板|terminal|powershell|wt',
        };
      }
      return r;
    });
    if (!loadedConfig.onboardingCompleted) {
      onboardingOpen.value = true;
    }
    config.value = loadedConfig;
    workspacesData.value = loadedWs;
    applyThemeToRoot(loadedConfig, activeWorkspace.value?.accentColor);
    dataPaths.value = paths;
    indexStats.value = stats;
    await refreshDesktopItems();
    void refreshCacheStats();
    isAdminElevated.value = await tauriBridge.isProcessElevated().catch(() => false);
    const pendingRecovery = await tauriBridge.checkRecoveryPrompt().catch(() => null);
    if (pendingRecovery) {
      recoverySnapshotModal.value = pendingRecovery;
    }
    await syncTopologySnapshot(true);
    window.addEventListener('resize', scheduleTopologyHeal);
    unlistenTopology = await tauriBridge.onDisplayTopologyChanged(scheduleTopologyHeal);
    unlistenDesktopChanged = await tauriBridge.onDesktopChanged(() => {
      void refreshDesktopItems(true);
    });
    unlistenOpenAi = await tauriBridge.onOpenAiAssistant(() => {
      aiOpen.value = true;
    });
    bgClipTimer = setInterval(() => {
      void pollBackgroundClipboard();
    }, 4000);
    unlistenUpdateProgress = await tauriBridge.onUpdateProgress((p) => {
      updateProgress.value = {
        active: p.stage === 'downloading' || p.stage === 'installing',
        stage: p.stage,
        percent: p.percent,
        downloadedBytes: p.downloadedBytes,
        totalBytes: p.totalBytes,
        sourceLabel: p.sourceLabel,
        message: p.message,
        error: p.stage === 'error' ? p.message : '',
      };
    });
    const findDropBoxAtPoint = (x?: number, y?: number): string | null => {
      if (x == null || y == null) return null;
      const dpr = window.devicePixelRatio || 1;
      const candidates = [
        [x / dpr, y / dpr],
        [x, y],
      ];
      for (const [px, py] of candidates) {
        const els = document.elementsFromPoint(px, py);
        for (const el of els) {
          const hit = (el as HTMLElement).closest?.('[data-drop-box]') as HTMLElement | null;
          if (hit?.dataset?.dropBox) return hit.dataset.dropBox;
        }
      }
      return null;
    };

    unlistenExternalDrop = await tauriBridge.onExternalDragDrop(async (ev) => {
      if (ev.type === 'enter' || ev.type === 'over') {
        externalHoverBoxId.value = findDropBoxAtPoint(ev.x, ev.y);
      } else if (ev.type === 'leave') {
        externalHoverBoxId.value = null;
      } else if (ev.type === 'drop') {
        const fallbackBoxId = activeWorkspace.value?.widgets[0]?.id || 'box-inbox';
        const targetBoxId = findDropBoxAtPoint(ev.x, ev.y) || externalHoverBoxId.value || fallbackBoxId;
        externalHoverBoxId.value = null;
        const paths = ev.paths ?? [];
        if (paths.length === 0 || !workspacesData.value) return;
        const targetBox = activeWorkspace.value?.widgets.find((w) => w.id === targetBoxId);
        if (targetBox?.mappedFolderPath) {
          mappedDropModal.value = {
            paths,
            targetBoxId,
            targetDir: targetBox.mappedFolderPath,
            boxTitle: targetBox.title,
          };
          return;
        }
        const entries = await tauriBridge.inspectExternalPaths(paths);
        if (entries.length === 0) return;

        pushUndo('拖入外部文件');
        const existingDesktop = new Set(scannedItems.value.map((i) => i.path));
        const existingExt = workspacesData.value.externalEntries ?? [];
        const newExt = [...existingExt];
        for (const entry of entries) {
          if (!existingDesktop.has(entry.path) && !newExt.some((e) => e.path === entry.path)) {
            newExt.push(entry);
          }
        }
        workspacesData.value.externalEntries = newExt;
        workspacesData.value = moveItemsToBox(
          workspacesData.value,
          entries.map((e) => e.path),
          targetBoxId,
        );
        await persistWorkspaces();
        void hydrateIcons(entries);
        showToast(`已收录 ${entries.length} 个外部项目`, true);
      }
    });
    unlistenElevationChanged = await tauriBridge.onElevationChanged(({ elevated, openPalette }) => {
      isElevated.value = elevated;
      if (elevated) {
        if (openPalette) {
          paletteOpen.value = true;
        }
      } else {
        paletteOpen.value = false;
      }
    });
  } catch (err) {
    showToast(`初始化失败：${err instanceof Error ? err.message : String(err)}`);
  }
});

function onGlobalMouseDown(e: MouseEvent): void {
  const target = e.target as HTMLElement | null;
  if (canvasContextMenu.value && !target?.closest('.canvas-ctx-menu')) {
    canvasContextMenu.value = null;
  }
  if (wsContextMenu.value && !target?.closest('.ws-context-menu')) {
    wsContextMenu.value = null;
  }
}

function onGlobalBlur(): void {
  canvasContextMenu.value = null;
  wsContextMenu.value = null;
}

let wheelZoomAt = 0;
function onShellWheel(e: WheelEvent): void {
  if (!e.ctrlKey || !config.value) return;
  if (settingsOpen.value || paletteOpen.value || hubOpen.value || quickLookPath.value) return;
  e.preventDefault();
  const now = Date.now();
  if (now - wheelZoomAt < 240) return;
  wheelZoomAt = now;

  const order: Array<'compact' | 'standard' | 'large'> = ['compact', 'standard', 'large'];
  const labels: Record<'compact' | 'standard' | 'large', string> = {
    compact: '紧凑',
    standard: '标准',
    large: '大图标',
  };
  const cur = (config.value.iconSize ?? 'standard') as 'compact' | 'standard' | 'large';
  const idx = order.indexOf(cur);
  const nextIdx = e.deltaY < 0 ? Math.min(order.length - 1, idx + 1) : Math.max(0, idx - 1);
  if (nextIdx === idx) return;
  const nextSize = order[nextIdx];
  config.value.iconSize = nextSize;
  applyThemeToRoot(config.value, activeWorkspace.value?.accentColor);
  void updateConfig();
  showToast(`图标尺寸：${labels[nextSize]}`);
}

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
  window.removeEventListener('mousedown', onGlobalMouseDown, { capture: true });
  window.removeEventListener('blur', onGlobalBlur);
  if (unlistenDesktopChanged) unlistenDesktopChanged();
  if (unlistenTopology) unlistenTopology();
  window.removeEventListener('resize', scheduleTopologyHeal);
  if (unlistenElevationChanged) unlistenElevationChanged();
  if (unlistenOpenAi) unlistenOpenAi();
  if (unlistenUpdateProgress) unlistenUpdateProgress();
  if (unlistenExternalDrop) unlistenExternalDrop();
  if (unlistenVisibility) unlistenVisibility();
  if (bgClipTimer) clearInterval(bgClipTimer);
  if (toastTimer) clearTimeout(toastTimer);
});
</script>

<template>
  <div
    class="workbench-shell"
    :class="{
      'is-elevated': isElevated,
      'is-minimal-chrome': Boolean(config?.minimalChrome),
      'is-stellar-mode': config?.workbenchMode === 'stellar',
    }"
    @click="onShellClick"
    @dblclick.self="onEmptyDoubleClick"
    @contextmenu="openCanvasContextMenu"
    @wheel="onShellWheel"
  >
    <div v-if="activeWorkspace?.background && activeWorkspace.background.mode !== 'system'" class="workspace-bg-layer" :style="workspaceBgStyle" />
    <div
      v-if="config?.workbenchMode === 'stellar' && activeStellarWallpaperUrl"
      class="stellar-wallpaper-layer"
      :style="{ backgroundImage: `url(${activeStellarWallpaperUrl})` }"
    />
    <!-- Topbar (always visible) -->
    <div class="top-dock-area">
      <header class="topbar is-visible" @click.stop>
        <nav v-if="workspacesData" class="workspace-tabs">
          <template v-for="ws in workspacesData.workspaces" :key="ws.id">
            <input
              v-if="editingWorkspaceId === ws.id"
              v-model="workspaceTitleDraft"
              class="tab-rename-input"
              type="text"
              autofocus
              @blur="commitRenameWorkspace"
              @keydown.enter="commitRenameWorkspace"
              @keydown.esc="editingWorkspaceId = null"
            />
            <button
              v-else
              type="button"
              class="tab-btn"
              :class="{
                active: ws.id === activeWorkspace?.id,
                'is-drop-target': pointerDragState.active && pointerDragState.hoveredWorkspaceId === ws.id,
              }"
              :data-drop-workspace="ws.id"
              title="单击切换 · 双击重命名 · 右键管理星域"
              @click="switchWorkspace(ws.id)"
              @dblclick.stop="startRenameWorkspace(ws.id, ws.name)"
              @contextmenu.stop="openWorkspaceContextMenu($event, ws)"
            >
              {{ ws.name }}
            </button>
          </template>
          <button class="tab-btn add-tab" type="button" title="新建星域分页" @click="createWorkspacePage">
            +
          </button>
        </nav>

        <div class="search-wrap">
          <button
            class="unified-search-btn"
            type="button"
            title="打开全局软件与文件极速指挥台 (Ctrl+K / Alt+Space)"
            @click="paletteOpen = true"
          >
            <span class="brand-star"><MinimalIcon name="search" :size="14" /></span>
            <span class="search-placeholder">搜索软件、拼音首字母、文档或文件夹…</span>
            <kbd class="search-kbd">Ctrl K</kbd>
          </button>
        </div>

        <div class="top-actions">
          <div class="add-menu-wrap">
            <button
              class="icon-pill-btn"
              type="button"
              title="一键工作流场景"
              @click.stop="workflowOpen = !workflowOpen"
            >
              <MinimalIcon name="workflow" :size="14" />
            </button>
            <WorkflowPopover
              :open="workflowOpen"
              :workflows="workspacesData?.workflows ?? []"
              :desktop-items="mergedItems"
              @close="workflowOpen = false"
              @run-workflow="handleRunWorkflow"
              @save-workflow="handleSaveWorkflow"
              @delete-workflow="handleDeleteWorkflow"
            />
          </div>

          <button
            v-if="config?.aiEnabled !== false"
            class="icon-pill-btn"
            type="button"
            title="AI 工作台副驾"
            @click.stop="aiOpen = !aiOpen"
          >
            <MinimalIcon name="sparkle" :size="14" />
          </button>

          <button
            class="icon-pill-btn"
            type="button"
            title="星域组装中心（新建分类盒 / 添加组件与插件）"
            @click.stop="hubOpen = true"
          >
            <MinimalIcon name="plus" :size="15" />
          </button>

          <button
            class="icon-pill-btn"
            :class="{ active: zenMode }"
            type="button"
            title="禅模式 (只留时钟、今日聚焦与 Dock)"
            @click.stop="zenMode = !zenMode"
          >
            <MinimalIcon name="zen" :size="14" />
          </button>
          <button
            class="icon-pill-btn"
            :class="{ active: privacyShieldActive }"
            type="button"
            title="一键隐私保护（投屏 / 离席防社死）"
            @click.stop="handleTogglePrivacyShield"
          >
            <MinimalIcon :name="privacyShieldActive ? 'lock' : 'unlock'" :size="14" />
          </button>
          <button
            class="icon-pill-btn"
            type="button"
            title="一键隐藏工作台（双击空白处也可隐藏，点悬浮球或 Alt+Space 恢复）"
            @click="handleOneClickHide"
          >
            <MinimalIcon name="eye-off" :size="14" />
          </button>
          <button
            class="icon-pill-btn"
            type="button"
            title="工作台设置"
            @click="settingsOpen = !settingsOpen"
          >
            <MinimalIcon name="settings" :size="14" />
          </button>
        </div>
      </header>
      <div v-if="isAdminElevated && !elevatedBannerDismissed" class="elevation-banner" @click.stop>
        <span>当前以管理员权限运行，Windows UIPI 会拦截来自资源管理器/微信/浏览器的文件拖放。</span>
        <div class="elevation-actions">
          <button type="button" class="mini-pill" @click="handleRelaunchNonElevated">
            一键以普通权限重启
          </button>
          <button type="button" class="mini-pill ghost" @click="elevatedBannerDismissed = true">
            暂不提示
          </button>
        </div>
      </div>
    </div>

    <!-- Workspace Tab Right-Click Menu -->
    <Teleport to="body">
    <!-- Canvas Empty Area Context Menu -->
    <Teleport to="body">
      <div
        v-if="canvasContextMenu"
        class="canvas-ctx-menu"
        :style="{ left: `${canvasContextMenu.x}px`, top: `${canvasContextMenu.y}px` }"
        @click.stop
        @contextmenu.prevent
      >
        <button
          v-if="config?.minimalChrome"
          type="button"
          @click="config.minimalChrome = false; updateConfig(); canvasContextMenu = null"
        >
          <span>退出观星沉浸态</span>
        </button>
        <div v-if="config?.minimalChrome" class="ctx-divider" />
        <button
          type="button"
          @click="setWorkbenchMode(config?.workbenchMode === 'stellar' ? 'glass' : 'stellar'); canvasContextMenu = null"
        >
          <span>{{ config?.workbenchMode === 'stellar' ? '▣ 切换为毛玻璃分类盒' : '✦ 切换为星空工作台' }}</span>
        </button>
        <template v-if="config?.workbenchMode === 'stellar'">
          <button type="button" @click="starFormation = 'wings'; canvasContextMenu = null">
            <span>阵型：双翼环抱{{ starFormation === 'wings' ? ' ✓' : '' }}</span>
          </button>
          <button type="button" @click="starFormation = 'arc'; canvasContextMenu = null">
            <span>阵型：星穹弧线{{ starFormation === 'arc' ? ' ✓' : '' }}</span>
          </button>
          <button type="button" @click="starFormation = 'ring'; canvasContextMenu = null">
            <span>阵型：环形星阵{{ starFormation === 'ring' ? ' ✓' : '' }}</span>
          </button>
        </template>
        <button type="button" @click="hubOpen = true; canvasContextMenu = null">
          <span>星域组装中心（新建盒/组件）</span>
        </button>
        <button type="button" @click="externalEntryOpen = true; canvasContextMenu = null">
          <span>添加网址 / 外部入口</span>
        </button>
        <div class="ctx-divider" />
        <button type="button" @click="handleCompactAlign(); canvasContextMenu = null">
          <span>紧凑自动对齐（消空隙）</span>
        </button>
        <button type="button" @click="handleToggleAllBoxesCollapse(); canvasContextMenu = null">
          <span>{{ allCurrentBoxesCollapsed ? '全部展开分类盒' : '全部折叠分类盒' }}</span>
        </button>
        <button type="button" @click="refreshDesktopItems(true); canvasContextMenu = null">
          <span>刷新桌面图标</span>
        </button>
        <button
          v-if="!config?.minimalChrome"
          type="button"
          @click="if (config) { config.minimalChrome = true; updateConfig(); } canvasContextMenu = null"
        >
          <span>观星沉浸态</span>
        </button>
        <div class="ctx-divider" />
        <button type="button" @click="paletteOpen = true; canvasContextMenu = null">
          <span>超级命令台</span>
          <kbd class="ctx-kbd">Ctrl+K</kbd>
        </button>
        <button type="button" @click="quickPasteOpen = true; canvasContextMenu = null">
          <span>图文剪贴板</span>
          <kbd class="ctx-kbd">Alt+V</kbd>
        </button>
        <button type="button" @click="meteorCaptureOpen = true; canvasContextMenu = null">
          <span>流星速记（灵感胶囊）</span>
          <kbd class="ctx-kbd">Alt+Q</kbd>
        </button>
        <button type="button" @click="aiOpen = true; canvasContextMenu = null">
          <span>AI 工作台助手</span>
        </button>
        <div class="ctx-divider" />
        <button type="button" @click="handleTogglePrivacyShield(); canvasContextMenu = null">
          <span>{{ privacyShieldActive ? '解除一键隐私保护' : '一键隐私保护' }}</span>
        </button>
        <button type="button" @click="tauriBridge.toggleNativeDesktopIcons(); canvasContextMenu = null">
          <span>显示 / 隐藏原生桌面图标</span>
        </button>
        <button type="button" @click="settingsOpen = true; canvasContextMenu = null">
          <span>打开设置中心</span>
        </button>
        <button type="button" @click="onEmptyDoubleClick(); canvasContextMenu = null">
          <span>隐藏工作台</span>
        </button>
      </div>
    </Teleport>

      <div
        v-if="wsContextMenu"
        class="ws-context-menu"
        :style="{ left: `${wsContextMenu.x}px`, top: `${wsContextMenu.y}px` }"
        @mousedown.stop
        @click.stop
      >
        <button type="button" @click="startRenameWorkspace(wsContextMenu.id, wsContextMenu.name)">
          重命名星域
        </button>
        <button type="button" @click="handleMoveWorkspace(wsContextMenu.id, -1)">
          向左移动
        </button>
        <button type="button" @click="handleMoveWorkspace(wsContextMenu.id, 1)">
          向右移动
        </button>
        <div class="ws-color-row">
          <button
            v-for="c in BOX_ACCENT_COLORS"
            :key="c.id"
            type="button"
            class="ws-color-dot"
            :style="{ background: c.color }"
            :title="`星域专属色：${c.label}`"
            @click="setWorkspaceAccentColor(wsContextMenu.id, c.color)"
          />
          <button
            type="button"
            class="ws-color-reset"
            title="跟随全局主题色"
            @click="setWorkspaceAccentColor(wsContextMenu.id, undefined)"
          >
            ↺
          </button>
        </div>
        <button type="button" @click="handleApplyLayoutPreset('hero-left'); wsContextMenu = null">
          排版：左主右辅
        </button>
        <button type="button" @click="handleApplyLayoutPreset('three-col'); wsContextMenu = null">
          排版：均衡三栏
        </button>
        <button type="button" @click="handleApplyLayoutPreset('compact-grid'); wsContextMenu = null">
          排版：紧凑网格
        </button>
        <button type="button" @click="handleCompactAlign(); wsContextMenu = null">
          排版：紧凑对齐（保序消空隙）
        </button>
        <button
          v-if="wsContextMenu.id !== 'ws-home'"
          class="danger-item"
          type="button"
          @click="requestDeleteWorkspace(wsContextMenu.id, wsContextMenu.name)"
        >
          删除星域…
        </button>
      </div>
    </Teleport>

    <!-- Floating Pointer Drag Ghost -->
    <Teleport to="body">
      <div
        v-if="pointerDragState.active"
        class="pointer-drag-ghost"
        :style="{ left: `${pointerDragState.x + 14}px`, top: `${pointerDragState.y + 14}px` }"
      >
        <img
          v-if="pointerDragState.primaryIconUrl"
          class="ghost-icon"
          :src="pointerDragState.primaryIconUrl"
          alt=""
        />
        <span v-else class="ghost-fallback">{{ pointerDragState.isDir ? '📁' : '✦' }}</span>
        <span class="ghost-name">{{ pointerDragState.primaryName }}</span>
        <span v-if="pointerDragState.paths.length > 1" class="ghost-count">
          ×{{ pointerDragState.paths.length }}
        </span>
      </div>
    </Teleport>

    <div v-if="statusToast" class="toast-banner">
      <span>{{ statusToast }}</span>
      <button v-if="toastUndoAvailable" type="button" class="undo-btn" @click="performUndo">
        ↩ 撤销
      </button>
    </div>

    <StarlightDock
      v-if="(isHomeWorkspace || zenMode) && config"
      :items="dockItems"
      :pinned-paths="pinnedPaths"
      :show-clock="config.showClock !== false"
      :show-dock="config.showDock !== false"
      :zen-mode="zenMode"
      :is-stellar-mode="config.workbenchMode === 'stellar'"
      @launch="handleLaunch"
      @reveal="handleReveal"
      @toggle-pin="handleTogglePin"
      @remove-from-dock="handleRemoveFromDock"
      @exit-zen="zenMode = false"
    />

    <StellarOrbField
      v-if="activeWorkspace && !zenMode && config?.workbenchMode === 'stellar'"
      :workspace-id="activeWorkspace.id"
      :widgets="activeWorkspace.widgets"
      :items-by-widget="itemsByWidget"
      :all-boxes="allCategoryBoxes"
      :formation="starFormation"
      :external-hover-box-id="externalHoverBoxId"
      @launch="handleLaunch"
      @reveal="handleReveal"
      @move-items="handleMoveItems"
      @hide-items="handleHideItems"
      @toggle-pin="handleTogglePin"
      @delete-box="handleDeleteBox"
      @rename-box="handleRenameBox"
      @sort-box="handleSortBox"
      @auto-route-inbox="handleResetAndReorganize"
    />

    <GridCanvas
      v-else-if="activeWorkspace && !zenMode"
      :widgets="activeWorkspace.widgets"
      :items-by-widget="itemsByWidget"
      :new-paths="newPaths"
      :selected-paths="selectedPaths"
      :pinned-paths="pinnedPaths"
      :all-boxes="allCategoryBoxes"
      :other-workspaces="otherWorkspaces"
      :search-active="false"
      :external-hover-box-id="externalHoverBoxId"
      :is-stellar-mode="config?.workbenchMode === 'stellar'"
      :top-frequent-paths="topFrequentPaths"
      @select-item="handleSelectItem"
      @launch="handleLaunch"
      @reveal="handleReveal"
      @toggle-collapse="handleToggleCollapse"
      @toggle-auto-rollup="handleToggleAutoRollup"
      @toggle-view-mode="handleToggleViewMode"
      @toggle-lock="handleToggleLock"
      @sort-box="handleSortBox"
      @move-items="handleMoveItems"
      @reorder-item="handleReorderItem"
      @pin-dock="handlePinDropPaths"
      @switch-workspace="switchWorkspace"
      @rename-box="handleRenameBox"
      @delete-box="handleDeleteBox"
      @move-box-to-workspace="handleMoveBoxToWorkspace"
      @move-box-to-new-workspace="handleMoveBoxToNewWorkspace"
      @merge-into-box="handleMergeBoxes"
      @ungroup-box="handleUngroupBox"
      @smart-organize="handleSmartOrganize"
      @ai-categorize-inbox="handleAiCategorizeInbox"
      @set-box-color="handleSetBoxColor"
      @set-box-appearance="handleSetBoxAppearance"
      @edit-alias="openAliasModal"
      @change-icon="handleChangeItemIcon"
      @reset-icon="handleResetItemIcon"
      @edit-external="openEditExternalModal"
      @toggle-pin="handleTogglePin"
      @return-to-inbox="handleReturnToInbox"
      @hide-item="(p) => handleHideItems([p])"
      @request-recycle="(item) => (recycleConfirmModal = item)"
      @remove-external="handleRemoveExternal"
      @move-widget="handleMoveWidget"
      @resize-widget="handleResizeWidget"
      @dblclick-empty="onEmptyDoubleClick"
    />

    <PluginHubModal
      :open="hubOpen"
      @close="hubOpen = false"
      @create-box="createCategoryBox"
      @create-mapped-folder-box="handleCreateMappedFolderBox"
      @add-system-shortcut="handleAddSystemShortcut"
      @open-external="openExternalModal"
      @add-widget="handleAddWidget"
      @apply-layout="handleApplyLayoutPreset"
    />

    <CommandPalette
      :open="paletteOpen"
      :desktop-items="allItemsForSearch"
      :icon-cache="iconCache"
      :workflows="workspacesData?.workflows ?? []"
      @close="paletteOpen = false"
      @launch="handleLaunch"
      @reveal="handleReveal"
      @icons-loaded="mergeIconCache"
      @run-workflow="handleRunWorkflow"
      @ask-ai="handleAskAiFromPalette"
      @quick-capture="handleQuickCapture"
      @run-workbench-action="handleWorkbenchPaletteAction"
      @quick-look="(p) => { quickLookPath = p; }"
      @pin-to-dock="handleTogglePin"
    />

    <QuickLookModal
      :path="quickLookPath"
      @close="quickLookPath = null"
    />

    <QuickPasteModal
      :open="quickPasteOpen"
      @close="quickPasteOpen = false"
      @copied="(msg) => showToast(msg)"
    />

    <OnboardingModal
      :open="onboardingOpen"
      :desktop-count="mergedItems.length"
      :current-theme-id="config?.themeId ?? 'starlight-mist'"
      @preview-theme="handlePreviewOnboardingTheme"
      @complete="handleCompleteOnboarding"
      @close="handleSkipOnboarding"
    />

    <AiAssistantDrawer
      :open="aiOpen"
      :initial-prompt="aiInitialPrompt"
      :categorize-trigger="aiCategorizeTrigger"
      :inbox-items="itemsByWidget['box-inbox'] ?? []"
      :all-boxes="allCategoryBoxes"
      :agent-context="aiAgentContext"
      :execute-actions="executeAgentActions"
      @close="aiOpen = false; aiInitialPrompt = ''"
      @apply-categorize="handleApplyAiCategorize"
    />

    <Transition name="sw-modal">
      <div
        v-if="settingsOpen && config"
        class="settings-backdrop"
        :class="{ 'is-peeking': peekDesktop }"
        @click.self="settingsOpen = false"
      >
        <div class="settings-modal" @click.stop>
          <aside class="settings-sidebar">
            <div class="settings-brand">
              <MinimalIcon name="sparkle" :size="15" />
              <span>工作台设置</span>
            </div>
            <div class="settings-search-wrap">
              <input
                v-model="settingsSearch"
                class="settings-search-input"
                type="text"
                placeholder="搜索设置项…"
              />
              <div v-if="settingsSearchHits.length > 0" class="settings-search-hits">
                <button
                  v-for="hit in settingsSearchHits"
                  :key="hit.label"
                  type="button"
                  class="settings-search-hit"
                  @click="settingsTab = hit.tab; settingsSearch = ''"
                >
                  {{ hit.label }}
                </button>
              </div>
            </div>
            <nav class="settings-nav">
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'general' }"
                @click="settingsTab = 'general'"
              >
                <FluentBadgeIcon name="general" :size="17" />
                <span>常规设置</span>
              </button>
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'appearance' }"
                @click="settingsTab = 'appearance'"
              >
                <FluentBadgeIcon name="appearance" :size="17" />
                <span>外观与材质</span>
              </button>
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'search' }"
                @click="settingsTab = 'search'"
              >
                <FluentBadgeIcon name="search" :size="17" />
                <span>文件检索</span>
              </button>
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'rules' }"
                @click="settingsTab = 'rules'"
              >
                <FluentBadgeIcon name="rules" :size="17" />
                <span>分流与隐藏</span>
              </button>
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'update' }"
                @click="settingsTab = 'update'; void refreshCacheStats(); void refreshSnapshotBackups()"
              >
                <FluentBadgeIcon name="update" :size="17" />
                <span>更新与维护</span>
              </button>
              <button
                type="button"
                class="settings-nav-btn"
                :class="{ active: settingsTab === 'about' }"
                @click="settingsTab = 'about'"
              >
                <FluentBadgeIcon name="about" :size="17" />
                <span>关于</span>
              </button>
            </nav>
            <div class="settings-sidebar-footer">
              <span class="sidebar-app-name">Stellar Workbench</span>
              <span class="sidebar-app-ver">v{{ appVersion }}</span>
            </div>
          </aside>

          <main class="settings-main">
            <header class="settings-main-header">
              <h2>
                {{
                  settingsTab === 'general'
                    ? '常规设置'
                    : settingsTab === 'appearance'
                      ? '外观与材质'
                      : settingsTab === 'search'
                        ? '文件检索'
                        : settingsTab === 'rules'
                          ? '分流与隐藏'
                          : settingsTab === 'update'
                            ? '更新与维护'
                            : '关于星空工作台'
                }}
              </h2>
              <div class="settings-header-actions">
                <button
                  v-if="settingsTab === 'appearance'"
                  type="button"
                  class="mini-pill"
                  title="按住实时透视背后桌面效果"
                  @mousedown="peekDesktop = true"
                  @mouseup="peekDesktop = false"
                  @mouseleave="peekDesktop = false"
                >
                  按住透视桌面
                </button>
                <button class="close-btn" type="button" @click="settingsOpen = false">
                  <MinimalIcon name="close" :size="14" />
                </button>
              </div>
            </header>

            <div class="settings-main-body">
              <template v-if="settingsTab === 'general'">
                <div class="settings-group">
                  <div class="mode-selector-grid">
                    <button
                      type="button"
                      class="mode-card"
                      :class="{ active: (config.workbenchMode ?? 'glass') === 'glass' }"
                      @click="setWorkbenchMode('glass')"
                    >
                      <div class="mode-card-preview glass-preview">
                        <span class="mp-box" />
                        <span class="mp-box" />
                      </div>
                      <div class="mode-card-info">
                        <strong>▣ 毛玻璃分类盒</strong>
                        <span>经典 Win11 磨砂质感，稳健克制</span>
                      </div>
                    </button>
                    <button
                      type="button"
                      class="mode-card"
                      :class="{ active: config.workbenchMode === 'stellar' }"
                      @click="setWorkbenchMode('stellar')"
                    >
                      <div class="mode-card-preview stellar-preview">
                        <span class="mp-orbit" />
                        <span class="mp-star" />
                      </div>
                      <div class="mode-card-info">
                        <strong>✦ 星空工作台</strong>
                        <span>星图仪边框 · 星轨环绕 · 星座/引力/流星</span>
                      </div>
                    </button>
                  </div>
                  <div v-if="config.workbenchMode === 'stellar'" class="stellar-wp-picker">
                    <span class="stellar-wp-label">星空模式专属壁纸</span>
                    <div class="stellar-wp-grid">
                      <button
                        v-for="wp in STELLAR_WALLPAPERS"
                        :key="wp.id"
                        type="button"
                        class="stellar-wp-btn"
                        :class="{ active: (config.stellarWallpaperId ?? 'milky-way') === wp.id }"
                        @click="config.stellarWallpaperId = wp.id; updateConfig()"
                      >
                        <span
                          class="stellar-wp-thumb"
                          :style="wp.url ? { backgroundImage: `url(${wp.url})` } : undefined"
                        />
                        <span>{{ wp.name }}</span>
                      </button>
                    </div>
                  </div>
                </div>
                <div class="settings-group">
                  <div class="quick-tools-grid">
                    <button class="pill-btn" type="button" @click="shortcutsOpen = true">快捷键一览 (?)</button>
                    <button class="pill-btn" type="button" @click="refreshDesktopItems(true)">刷新桌面图标</button>
                    <button class="pill-btn" type="button" @click="tauriBridge.toggleNativeDesktopIcons()">
                      原生桌面图标开关
                    </button>
                    <button class="pill-btn" type="button" @click="handleResetAndReorganize">
                      按规则重整全部图标
                    </button>
                    <button
                      class="pill-btn"
                      type="button"
                      @click="settingsOpen = false; onboardingOpen = true"
                    >
                      ✨ 重新运行开箱引导
                    </button>
                  </div>
                </div>

                <div class="settings-group">
                  <div class="setting-row">
                    <span>显示首页极简时钟</span>
                    <ToggleSwitch v-model="config.showClock" @change="updateConfig" />
                  </div>
                  <div class="setting-row">
                    <span>显示高频星轨</span>
                    <ToggleSwitch
                      :model-value="config.showDock !== false"
                      @update:model-value="config.showDock = $event; updateConfig()"
                    />
                  </div>
                  <div class="setting-row">
                    <span>开机静默自启</span>
                    <ToggleSwitch v-model="config.autoStart" @change="toggleAutoStart" />
                  </div>
                  <div class="setting-row">
                    <span>全局快捷键唤出</span>
                    <ToggleSwitch v-model="config.hotkeyEnabled" @change="syncHotkey" />
                  </div>
                  <div v-if="config.hotkeyEnabled" class="hotkey-row" style="flex-direction: column; align-items: stretch; gap: 6px;">
                    <div style="display: flex; gap: 6px; align-items: center;">
                      <input
                        v-model="config.hotkey"
                        type="text"
                        placeholder="如 Alt+Space"
                        :readonly="recordingHotkey"
                        @keydown="onHotkeyRecordKeydown"
                      />
                      <button
                        class="mini-pill"
                        :class="{ primary: recordingHotkey }"
                        type="button"
                        @click="recordingHotkey = !recordingHotkey"
                      >
                        {{ recordingHotkey ? '请按键 (Esc取消)' : '按住录制' }}
                      </button>
                      <button class="mini-pill" type="button" @click="syncHotkey">应用</button>
                    </div>
                    <div style="display: flex; gap: 6px; flex-wrap: wrap;">
                      <button
                        v-for="hk in HOTKEY_PRESETS"
                        :key="hk"
                        type="button"
                        class="mini-pill"
                        @click="config.hotkey = hk; syncHotkey()"
                      >
                        {{ hk }}
                      </button>
                    </div>
                  </div>
                  <div class="setting-row">
                    <span>启用悬浮球唤出</span>
                    <ToggleSwitch v-model="config.floatingBallEnabled" @change="toggleFloatingBall" />
                  </div>
                  <div class="setting-row">
                    <span>启动时自动隐藏原生桌面图标</span>
                    <ToggleSwitch v-model="config.hideNativeIconsOnStart" @change="updateConfig" />
                  </div>
                  <div class="setting-row">
                    <span>全屏游戏 / 演示时自动静默（防误触）</span>
                    <ToggleSwitch v-model="config.fullscreenQuietMode" @change="updateConfig" />
                  </div>
                  <div class="setting-row">
                    <span>退出时恢复原生桌面图标</span>
                    <ToggleSwitch v-model="config.restoreNativeIconsOnExit" @change="updateConfig" />
                  </div>
                  <div v-if="monitors.length > 0" class="setting-row">
                    <span>显示所在屏幕</span>
                    <select
                      :value="config.preferredMonitorIndex ?? ''"
                      style="padding: 4px 8px; border-radius: 8px; border: 1px solid var(--sw-border); background: var(--sw-panel-inset); font-size: 12px;"
                      @change="tauriBridge.moveWorkbenchToMonitor(($event.target as HTMLSelectElement).value === '' ? null : Number(($event.target as HTMLSelectElement).value))"
                    >
                      <option value="">默认主显示器</option>
                      <option v-for="m in monitors" :key="m.index" :value="m.index">
                        {{ m.name }} ({{ m.width }}×{{ m.height }})
                      </option>
                    </select>
                  </div>
                </div>

                <div class="settings-group">
                  <div class="hotkey-row">
                    <input
                      v-model="config.privacyPin"
                      type="password"
                      maxlength="8"
                      placeholder="隐私锁 PIN 码（留空则单击解锁）"
                    />
                    <button class="mini-pill" type="button" @click="updateConfig">保存 PIN</button>
                  </div>
                  <div class="backup-actions">
                    <button class="mini-pill" type="button" @click="handleExportBackup">导出配置备份</button>
                    <label class="mini-pill import-label">
                      导入配置恢复
                      <input type="file" accept=".json" hidden @change="handleImportBackup" />
                    </label>
                  </div>
                </div>

                <div v-if="dataPaths" class="data-path-box">
                  <div class="path-label">
                    数据目录 ({{ dataPaths.isPortable ? '便携模式' : '标准模式' }})
                  </div>
                  <code>{{ dataPaths.dataDir }}</code>
                </div>
              </template>

              <template v-else-if="settingsTab === 'appearance'">
                <div class="settings-group">
                  <button
                    type="button"
                    class="expander-head"
                    @click="expandedAppearance.theme = !expandedAppearance.theme"
                  >
                    <div class="expander-title-wrap">
                      <MinimalIcon name="palette" :size="15" />
                      <div>
                        <div class="expander-title">毛玻璃主题皮肤</div>
                        <div class="expander-sub">
                          当前：{{ THEME_PRESETS.find((t) => t.id === (config?.themeId ?? 'starlight-mist'))?.name ?? '星雾深空' }}
                        </div>
                      </div>
                    </div>
                    <MinimalIcon :name="expandedAppearance.theme ? 'chevron-up' : 'chevron-down'" :size="14" />
                  </button>
                  <div v-if="expandedAppearance.theme" class="theme-preview-grid">
                    <button
                      v-for="t in THEME_PRESETS"
                      :key="t.id"
                      type="button"
                      class="theme-preview-card"
                      :class="{ active: (config.themeId ?? 'starlight-mist') === t.id }"
                      @click="config.themeId = t.id; updateConfig()"
                    >
                      <div
                        class="theme-mini-win"
                        :style="{
                          background: `rgb(${t.surfaceRgb})`,
                          borderColor: t.border,
                        }"
                      >
                        <div
                          class="mini-win-side"
                          :style="{
                            background: t.isLight ? 'rgba(15,23,42,0.06)' : 'rgba(255,255,255,0.05)',
                            borderRightColor: t.border,
                          }"
                        >
                          <span class="mini-dot" :style="{ background: t.accent }" />
                          <span class="mini-line" :style="{ background: t.textMuted }" />
                          <span class="mini-line short" :style="{ background: t.textMuted }" />
                        </div>
                        <div class="mini-win-body">
                          <div class="mini-card" :style="{ background: `rgb(${t.elevatedRgb})`, borderColor: t.border }" />
                          <div class="mini-card" :style="{ background: `rgb(${t.elevatedRgb})`, borderColor: t.border }" />
                        </div>
                        <span
                          v-if="(config.themeId ?? 'starlight-mist') === t.id"
                          class="theme-check-badge"
                          :style="{ background: t.accent, color: t.isLight ? '#fff' : '#090d16' }"
                        >
                          ✓
                        </span>
                      </div>
                      <span class="theme-preview-name">{{ t.name }}</span>
                    </button>
                  </div>
                </div>

                <div class="settings-group">
                  <button
                    type="button"
                    class="expander-head"
                    @click="expandedAppearance.material = !expandedAppearance.material"
                  >
                    <div class="expander-title-wrap">
                      <MinimalIcon name="sliders" :size="15" />
                      <div>
                        <div class="expander-title">材质与光影精调</div>
                        <div class="expander-sub">
                          不透明 {{ config.glassOpacity ?? 48 }}% · 模糊 {{ config.glassBlur ?? 18 }}px · 圆角 {{ config.cardRadius ?? 18 }}px
                        </div>
                      </div>
                    </div>
                    <MinimalIcon :name="expandedAppearance.material ? 'chevron-up' : 'chevron-down'" :size="14" />
                  </button>
                  <template v-if="expandedAppearance.material">
                  <label class="slider-row">
                    <span class="slider-label">卡片不透明度</span>
                    <input
                      v-model.number="config.glassOpacity"
                      class="sw-range"
                      type="range"
                      min="25"
                      max="90"
                      @input="applyThemeToRoot(config)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ config.glassOpacity ?? 48 }}%</span>
                  </label>

                  <label class="slider-row">
                    <span class="slider-label">毛玻璃模糊度</span>
                    <input
                      v-model.number="config.glassBlur"
                      class="sw-range"
                      type="range"
                      min="4"
                      max="32"
                      @input="applyThemeToRoot(config)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ config.glassBlur ?? 18 }}px</span>
                  </label>

                  <label class="slider-row">
                    <span class="slider-label">壁纸压暗柔光</span>
                    <input
                      v-model.number="config.wallpaperDim"
                      class="sw-range"
                      type="range"
                      min="0"
                      max="65"
                      @input="applyThemeToRoot(config, activeWorkspace?.accentColor)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ config.wallpaperDim ?? 0 }}%</span>
                  </label>

                  <label class="slider-row">
                    <span class="slider-label">卡片圆角大小</span>
                    <input
                      v-model.number="config.cardRadius"
                      class="sw-range"
                      type="range"
                      min="8"
                      max="28"
                      @input="applyThemeToRoot(config, activeWorkspace?.accentColor)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ config.cardRadius ?? 18 }}px</span>
                  </label>

                  <label class="slider-row">
                    <span class="slider-label">分类盒边缘阴影</span>
                    <input
                      v-model.number="config.cardShadow"
                      class="sw-range"
                      type="range"
                      min="0"
                      max="100"
                      step="5"
                      @input="applyThemeToRoot(config, activeWorkspace?.accentColor)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ (config.cardShadow ?? 35) === 0 ? '无阴影' : `${config.cardShadow ?? 35}%` }}</span>
                  </label>

                  <label class="slider-row">
                    <span class="slider-label">高频星轨阴影</span>
                    <input
                      v-model.number="config.dockShadow"
                      class="sw-range"
                      type="range"
                      min="0"
                      max="100"
                      step="5"
                      @input="applyThemeToRoot(config, activeWorkspace?.accentColor)"
                      @change="updateConfig"
                    />
                    <span class="slider-val">{{ (config.dockShadow ?? 35) === 0 ? '无阴影' : `${config.dockShadow ?? 35}%` }}</span>
                  </label>
                  <label class="setting-row">
                    <span>观星沉浸态（隐匿顶栏 · 无框浮空）</span>
                    <ToggleSwitch v-model="config.minimalChrome" @change="updateConfig" />
                  </label>
                  </template>
                </div>

                <div class="settings-group">
                  <button
                    type="button"
                    class="expander-head"
                    @click="expandedAppearance.background = !expandedAppearance.background"
                  >
                    <div class="expander-title-wrap">
                      <MinimalIcon name="image" :size="15" />
                      <div>
                        <div class="expander-title">当前星域背景</div>
                        <div class="expander-sub">
                          {{
                            activeWorkspace?.background?.mode === 'gradient'
                              ? '渐变星域壁纸'
                              : activeWorkspace?.background?.mode === 'image'
                                ? '自定义本地壁纸'
                                : '透出系统桌面壁纸'
                          }}
                        </div>
                      </div>
                    </div>
                    <MinimalIcon :name="expandedAppearance.background ? 'chevron-up' : 'chevron-down'" :size="14" />
                  </button>
                  <template v-if="expandedAppearance.background">
                    <div class="theme-grid">
                      <button
                        v-for="g in WORKSPACE_GRADIENTS"
                        :key="g.id"
                        type="button"
                        class="theme-chip"
                        :class="{ active: activeWorkspace?.background?.mode === 'gradient' && activeWorkspace?.background?.gradientId === g.id }"
                        @click="setWorkspaceBackground({ mode: 'gradient', gradientId: g.id })"
                      >
                        <span class="theme-dot" :style="{ background: g.preview }" />
                        <span>{{ g.name }}</span>
                      </button>
                    </div>
                    <div class="backup-actions">
                      <button class="mini-pill" type="button" @click="setWorkspaceBackground({ mode: 'system' })">
                        透出系统壁纸
                      </button>
                      <button class="mini-pill" type="button" @click="pickWorkspaceBgImage">
                        选择本地壁纸图片…
                      </button>
                    </div>
                  </template>
                </div>

                <div class="settings-group">
                  <button
                    type="button"
                    class="expander-head"
                    @click="expandedAppearance.density = !expandedAppearance.density"
                  >
                    <div class="expander-title-wrap">
                      <MinimalIcon name="layout" :size="15" />
                      <div>
                        <div class="expander-title">图标密度、字号与悬浮球形态</div>
                        <div class="expander-sub">
                          {{ config?.iconSize === 'compact' ? '紧凑' : config?.iconSize === 'large' ? '大图标' : '标准' }} ·
                          {{ config?.orbStyle === 'pill' ? '极简胶囊' : config?.orbStyle === 'cpu-ring' ? 'CPU 星环' : '星芒球' }}
                        </div>
                      </div>
                    </div>
                    <MinimalIcon :name="expandedAppearance.density ? 'chevron-up' : 'chevron-down'" :size="14" />
                  </button>
                  <template v-if="expandedAppearance.density">
                  <div class="rules-header"><span>图标尺寸密度</span></div>
                  <div class="density-row">
                    <button
                      v-for="opt in ([
                        ['compact', '紧凑 36px'],
                        ['standard', '标准 48px'],
                        ['large', '大图标 60px'],
                      ] as const)"
                      :key="opt[0]"
                      type="button"
                      class="seg-btn"
                      :class="{ active: (config.iconSize ?? 'standard') === opt[0] }"
                      @click="config.iconSize = opt[0]; updateConfig()"
                    >
                      {{ opt[1] }}
                    </button>
                  </div>

                  <div class="rules-header" style="margin-top: 8px"><span>界面字号缩放</span></div>
                  <div class="density-row">
                    <button
                      v-for="opt in ([
                        ['small', '小号'],
                        ['standard', '标准'],
                        ['large', '大号'],
                      ] as const)"
                      :key="opt[0]"
                      type="button"
                      class="seg-btn"
                      :class="{ active: (config.fontScale ?? 'standard') === opt[0] }"
                      @click="config.fontScale = opt[0]; updateConfig()"
                    >
                      {{ opt[1] }}
                    </button>
                  </div>

                  <div class="rules-header" style="margin-top: 8px"><span>悬浮球外观形态</span></div>
                  <div class="density-row">
                    <button
                      v-for="opt in ([
                        ['orb', '星芒球'],
                        ['pill', '极简胶囊'],
                        ['cpu-ring', 'CPU 星环'],
                      ] as const)"
                      :key="opt[0]"
                      type="button"
                      class="seg-btn"
                      :class="{ active: (config.orbStyle ?? 'orb') === opt[0] }"
                      @click="config.orbStyle = opt[0]; updateConfig()"
                    >
                      {{ opt[1] }}
                    </button>
                  </div>
                  </template>
                </div>
              </template>

              <template v-else-if="settingsTab === 'search'">
                <div class="settings-group">
                  <div class="rules-header">
                    <span>文件检索索引目录 ({{ indexStats.totalFiles }} 文件)</span>
                    <button class="mini-pill" type="button" @click="rebuildIndexNow">重建索引</button>
                  </div>
                  <div v-for="dir in config.searchDirs ?? []" :key="dir" class="rule-item">
                    <span class="dir-text" :title="dir">{{ dir }}</span>
                    <button class="rule-del" type="button" @click="removeSearchDir(dir)">✕</button>
                  </div>
                  <div class="hotkey-row">
                    <input v-model="newSearchDirDraft" type="text" placeholder="添加目录 (如 D:\Projects)" />
                    <button class="mini-pill" type="button" @click="pickSearchDir">浏览…</button>
                    <button class="mini-pill" type="button" @click="addSearchDir">添加</button>
                  </div>
                </div>
              </template>

              <template v-else-if="settingsTab === 'rules'">
                <div class="settings-group">
                  <div class="setting-row">
                    <span>新桌面图标自动规则分流</span>
                    <ToggleSwitch v-model="config.autoRouteEnabled" @change="updateConfig" />
                  </div>
                  <div class="update-actions-row" style="margin-top: 10px;">
                    <button type="button" class="pill-btn primary" @click="openRuleReorgPreview()">
                      按规则预览重排
                    </button>
                    <button type="button" class="pill-btn" @click="bookmarkFileInputRef?.click()">
                      导入浏览器书签
                    </button>
                    <input
                      ref="bookmarkFileInputRef"
                      type="file"
                      accept=".html,.htm"
                      style="display: none;"
                      @change="onBookmarkFileChange"
                    />
                  </div>
                </div>

                <div v-if="hiddenPathsList.length > 0" class="settings-group">
                  <div class="rules-header">
                    <span>已从工作台隐藏 ({{ hiddenPathsList.length }})</span>
                  </div>
                  <div v-for="hp in hiddenPathsList" :key="hp" class="rule-item">
                    <span class="dir-text" :title="hp">{{ hp.split(/[\\/]/).pop() || hp }}</span>
                    <button class="mini-pill" type="button" @click="handleUnhideItem(hp)">恢复</button>
                  </div>
                </div>

                <div class="settings-group">
                  <div class="rules-header">
                    <span>自动分流规则</span>
                    <button class="mini-pill" type="button" @click="handleSmartOrganize">整理收件箱</button>
                  </div>
                  <div v-for="rule in config.autoRouteRules" :key="rule.id" class="rule-item">
                    <label class="rule-check">
                      <input v-model="rule.enabled" type="checkbox" @change="updateConfig" />
                      <span>{{ rule.name }}</span>
                      <span
                        class="mini-pill"
                        style="margin-left: 6px; padding: 1px 6px; font-size: 10.5px;"
                        :title="(ruleMatchPreviewMap[rule.id]?.samples ?? []).join('、') || '暂无命中'"
                      >
                        命中 {{ ruleMatchPreviewMap[rule.id]?.count ?? 0 }} 项
                      </span>
                    </label>
                    <button class="rule-del" type="button" @click="deleteAutoRouteRule(rule.id)">✕</button>
                  </div>

                  <div class="rule-creator">
                    <input v-model="newRuleDraft.name" type="text" placeholder="规则名 (如: 图片)" />
                    <input v-model="newRuleDraft.extensions" type="text" placeholder="扩展名 (如: png,jpg)" />
                    <input v-model="newRuleDraft.keyword" type="text" placeholder="名称关键词 (支持 a|b)" />
                    <div class="setting-row">
                      <span>仅匹配文件夹</span>
                      <ToggleSwitch v-model="newRuleDraft.onlyDir" />
                    </div>
                    <select v-model="newRuleDraft.targetBoxId">
                      <option v-for="box in allCategoryBoxes" :key="box.id" :value="box.id">
                        {{ box.label }}
                      </option>
                    </select>
                    <button class="mini-pill" type="button" @click="addAutoRouteRule">+ 添加规则</button>
                  </div>
                </div>
              </template>
              <template v-else-if="settingsTab === 'update'">
                <div class="settings-group update-status-card">
                  <div class="update-header-row">
                    <div>
                      <div class="update-version-title">当前版本 v{{ appVersion }}</div>
                      <div class="update-version-sub">
                        <template v-if="updateState.status === 'idle'">点击下方按钮检查 GitHub 最新版本</template>
                        <template v-else-if="updateState.status === 'checking'">正在连接 GitHub Releases 检查更新…</template>
                        <template v-else-if="updateState.status === 'up-to-date'">
                          当前已是最新版本（v{{ updateState.latestVersion }}）
                        </template>
                        <template v-else-if="updateState.status === 'update-available'">
                          发现新版本 v{{ updateState.latestVersion }}
                          <span v-if="updateState.publishedAt"> · {{ updateState.publishedAt }}</span>
                        </template>
                        <template v-else>检查失败，请手动前往仓库查看</template>
                      </div>
                    </div>
                    <span class="update-badge" :class="updateState.status">
                      {{
                        updateState.status === 'idle'
                          ? '待检查'
                          : updateState.status === 'checking'
                            ? '检查中'
                            : updateState.status === 'up-to-date'
                              ? '已是最新'
                              : updateState.status === 'update-available'
                                ? '有新版本'
                                : '网络异常'
                      }}
                    </span>
                  </div>

                  <div class="update-actions-row">
                    <button
                      type="button"
                      class="pill-btn"
                      :disabled="updateState.status === 'checking' || updateProgress.active"
                      @click="handleCheckUpdate"
                    >
                      {{ updateState.status === 'checking' ? '检查中…' : '立即检查更新' }}
                    </button>
                    <button
                      v-if="updateState.status === 'update-available'"
                      type="button"
                      class="pill-btn primary"
                      :disabled="updateProgress.active"
                      @click="handleOneClickUpdate"
                    >
                      {{ updateProgress.active ? '正在更新…' : `⚡ 一键静默更新到 v${updateState.latestVersion}` }}
                    </button>
                    <button
                      v-else
                      type="button"
                      class="pill-btn primary"
                      @click="openExternalUrl(updateState.releaseUrl || RELEASES_URL)"
                    >
                      前往仓库查看
                    </button>
                    <button
                      type="button"
                      class="mini-pill"
                      @click="openExternalUrl(REPO_URL)"
                    >
                      GitHub 仓库
                    </button>
                    <button
                      type="button"
                      class="mini-pill"
                      @click="openExternalUrl(GITEE_RELEASES_URL)"
                    >
                      码云国内镜像
                    </button>
                  </div>

                  <div v-if="updateProgress.active" class="update-progress-box">
                    <div class="update-progress-head">
                      <span>{{ updateProgress.message }}</span>
                      <span>{{ updateProgress.percent }}%</span>
                    </div>
                    <div class="update-progress-track">
                      <div class="update-progress-fill" :style="{ width: `${updateProgress.percent}%` }" />
                    </div>
                    <div v-if="updateProgress.totalBytes > 0" class="update-progress-meta">
                      <span>{{ updateProgress.sourceLabel }}</span>
                      <span>
                        {{ (updateProgress.downloadedBytes / 1048576).toFixed(1) }} MB /
                        {{ (updateProgress.totalBytes / 1048576).toFixed(1) }} MB
                      </span>
                    </div>
                  </div>
                  <div v-if="updateProgress.error" class="about-text" style="color: var(--sw-danger)">
                    {{ updateProgress.error }}
                  </div>
                </div>

                <div v-if="updateState.status === 'error' && updateState.errorMessage" class="settings-group update-note-box">
                  <div class="about-text">{{ updateState.errorMessage }}</div>
                </div>

                <div v-if="updateState.status === 'update-available' && updateState.releaseNotes" class="settings-group">
                  <div class="rules-header">
                    <span>{{ updateState.releaseName || `v${updateState.latestVersion}` }} 更新说明</span>
                  </div>
                  <pre class="update-notes-pre">{{ updateState.releaseNotes }}</pre>
                </div>

                <div class="settings-group update-status-card" style="margin-top: 12px;">
                  <div class="update-header-row">
                    <div>
                      <div class="update-version-title">本地缓存与维护</div>
                      <div class="update-version-sub">
                        清理缓存仅删除本地缩略图与临时图标缓存，绝不影响你的桌面原文件、星域布局与配置。
                      </div>
                    </div>
                    <span class="update-badge up-to-date">
                      {{
                        cacheStats
                          ? `${((cacheStats.iconCacheBytes + cacheStats.clipboardCacheBytes) / (1024 * 1024)).toFixed(2)} MB`
                          : '统计中'
                      }}
                    </span>
                  </div>
                  <div v-if="cacheStats" style="display: flex; gap: 16px; font-size: 12px; opacity: 0.85; margin: 8px 0 12px;">
                    <span>图标缓存：{{ (cacheStats.iconCacheBytes / (1024 * 1024)).toFixed(2) }} MB</span>
                    <span>截图缓存：{{ (cacheStats.clipboardCacheBytes / (1024 * 1024)).toFixed(2) }} MB</span>
                    <span>文件总数：{{ cacheStats.totalFiles }} 项</span>
                  </div>
                  <div class="update-actions-row">
                    <button
                      type="button"
                      class="pill-btn primary"
                      :disabled="clearingCache"
                      @click="handleClearCaches"
                    >
                      {{ clearingCache ? '清理中…' : '一键清理缓存' }}
                    </button>
                    <button
                      type="button"
                      class="pill-btn"
                      :disabled="exportingDiagnostic"
                      @click="handleExportDiagnosticBundle"
                    >
                      {{ exportingDiagnostic ? '导出中…' : '导出脱敏诊断包' }}
                    </button>
                  </div>
                </div>

                <div class="settings-group update-status-card" style="margin-top: 12px;">
                  <div class="update-header-row">
                    <div>
                      <div class="update-version-title">配置快照与时光机</div>
                      <div class="update-version-sub">
                        保留最近 10 份本地配置与星域布局快照，误改布局时可一键回退。
                      </div>
                    </div>
                    <button
                      type="button"
                      class="mini-pill"
                      :disabled="snapshotBusy"
                      @click="handleCreateSnapshot"
                    >
                      {{ snapshotBusy ? '处理中…' : '立即创建快照' }}
                    </button>
                  </div>
                  <div class="setting-row" style="margin-top: 8px; padding-bottom: 4px;">
                    <span>每日首次启动自动快照</span>
                    <ToggleSwitch v-model="config.dailyAutoSnapshot" @change="updateConfig" />
                  </div>
                  <div v-if="snapshotBackups.length === 0" style="font-size: 12px; opacity: 0.72; margin-top: 8px;">
                    暂无历史快照，点击右上角「立即创建快照」即可备份当前配置。
                  </div>
                  <div v-else style="display: flex; flex-direction: column; gap: 6px; margin-top: 10px; max-height: 150px; overflow-y: auto;">
                    <div
                      v-for="snap in snapshotBackups"
                      :key="snap.filename"
                      style="display: flex; align-items: center; justify-content: space-between; font-size: 12px; padding: 6px 10px; border-radius: 8px; background: var(--sw-panel-inset);"
                    >
                      <span>
                        {{ new Date(snap.createdAtMs).toLocaleString() }}
                        <small style="opacity: 0.7; margin-left: 6px;">({{ (snap.sizeBytes / 1024).toFixed(1) }} KB)</small>
                      </span>
                      <div style="display: flex; gap: 6px; align-items: center;">
                        <button
                          type="button"
                          class="mini-pill"
                          :disabled="snapshotBusy"
                          @click="handleRestoreSnapshot(snap.filename)"
                        >
                          恢复此快照
                        </button>
                        <button
                          type="button"
                          class="mini-pill danger"
                          :disabled="snapshotBusy"
                          @click="handleDeleteSnapshot(snap.filename)"
                        >
                          删除
                        </button>
                      </div>
                    </div>
                  </div>
                </div>

                <div class="settings-group update-status-card" style="margin-top: 12px;">
                  <div class="update-header-row">
                    <div>
                      <div class="update-version-title">跨机迁移包（智能过滤死链）</div>
                      <div class="update-version-sub">
                        仅迁移主题外观、分流规则、星域结构与网址快捷方式，新电脑导入时自动过滤不存在的本机路径。
                      </div>
                    </div>
                  </div>
                  <div class="update-actions-row">
                    <button
                      type="button"
                      class="pill-btn primary"
                      :disabled="migrationBusy"
                      @click="handleExportMigrationBundle"
                    >
                      {{ migrationBusy ? '处理中…' : '导出换机迁移包' }}
                    </button>
                    <button
                      type="button"
                      class="pill-btn"
                      :disabled="migrationBusy"
                      @click="migrationFileInputRef?.click()"
                    >
                      导入换机迁移包
                    </button>
                    <input
                      ref="migrationFileInputRef"
                      type="file"
                      accept=".json"
                      style="display: none;"
                      @change="onMigrationFileChange"
                    />
                  </div>
                </div>

                <div class="settings-group update-status-card" style="margin-top: 12px; border-color: rgba(255, 123, 138, 0.28);">
                  <div class="update-header-row">
                    <div>
                      <div class="update-version-title">卸载星空工作台</div>
                      <div class="update-version-sub">
                        安全退出并移除工作台程序，自动恢复原生桌面图标，绝不删除桌面原文件。
                      </div>
                    </div>
                    <button type="button" class="mini-pill danger" @click="openUninstallModal">
                      卸载工作台
                    </button>
                  </div>
                </div>
              </template>

              <template v-else-if="settingsTab === 'about'">
                <div class="settings-group about-hero-card">
                  <div>
                    <div class="about-app-name">星空工作台 · Stellar Workbench</div>
                    <div class="about-app-meta">版本 v{{ appVersion }} · 轻量、离线优先、可自由扩展的桌面工作台</div>
                  </div>
                  <div style="display: flex; gap: 6px; flex-shrink: 0;">
                    <button type="button" class="mini-pill" @click="openExternalUrl(REPO_URL)">
                      GitHub 仓库
                    </button>
                    <button type="button" class="mini-pill" @click="openExternalUrl(GITEE_REPO_URL)">
                      码云镜像
                    </button>
                  </div>
                </div>

                <div class="settings-group">
                  <div class="about-section-title">设计初衷</div>
                  <p class="about-text">
                    希望让桌面回归整洁、让常用工具触手可及。工作台坚持「非侵入、只读映射、轻量离线优先、灵活可扩展」原则：不擅自移动或修改桌面原文件，仅为你提供高效分类、全局秒搜与多星域切换；即使退出工作台并恢复原生桌面图标，一切也保持原样。
                  </p>
                </div>

                <div class="settings-group">
                  <div class="about-section-title">作者的话</div>
                  <p class="about-text">
                    感谢你的使用与陪伴。这是一个从个人设想出发、在日常使用中不断打磨的小工具，希望它能在你的工作、学习与创作中带来一份顺手与愉悦。如果遇到问题或有更好的点子，欢迎随时前往 GitHub 仓库反馈交流。
                  </p>
                </div>

                <div class="settings-group">
                  <div class="about-section-title">运行状态与诊断</div>
                  <div class="about-diag-row">
                    <span class="about-text">
                      当前权限：{{ isAdminElevated ? '管理员权限（Windows UIPI 可能拦截外部拖放）' : '普通用户权限（拖放正常）' }}
                    </span>
                    <div class="about-diag-actions">
                      <button
                        v-if="isAdminElevated"
                        type="button"
                        class="mini-pill"
                        @click="handleRelaunchNonElevated"
                      >
                        一键以普通权限重启
                      </button>
                      <button
                        type="button"
                        class="mini-pill"
                        :disabled="exportingDiagnostic"
                        @click="handleExportDiagnosticBundle"
                      >
                        {{ exportingDiagnostic ? '导出中...' : '导出脱敏诊断包' }}
                      </button>
                    </div>
                  </div>
                  <p class="about-text" style="margin-top: 6px; opacity: 0.78;">
                    诊断包仅包含版本、屏幕拓扑、内存与结构统计，绝不包含个人路径、别名、便签、剪贴板或 API 密钥。
                  </p>
                </div>

                <div class="settings-group">
                  <div class="about-section-title">免责声明</div>
                  <ul class="about-disclaimer-list">
                    <li>本软件为开源免费项目，按「现状」提供，不对其在特定环境下的适用性作任何明示或暗示担保。</li>
                    <li>工作台提供的进阶功能（如自定义脚本执行、进程/端口结束、AI 助手操控等）请在确认操作对象后使用，因误操作导致的数据或系统影响需由使用者自行承担。</li>
                    <li>第三方 AI API 服务及外部扩展插件由对应服务商或插件作者提供，其可用性、计费与内容合规性由相应提供方负责。</li>
                    <li>本地优先设计：你的工作台配置与文件索引仅保存在本机，不会主动收集或上传个人隐私数据。</li>
                  </ul>
                </div>
              </template>
            </div>
          </main>
        </div>
      </div>
    </Transition>

    <!-- Multi-select Batch Action Bar -->
    <div v-if="selectedPaths.size >= 2" class="batch-action-bar" @click.stop>
      <span class="batch-count">已选 {{ selectedPaths.size }} 项</span>
      <select class="batch-select" @change="onBatchMoveSelect">
        <option value="">移至分类盒…</option>
        <option
          v-for="b in allCategoryBoxes.filter((x) => !activeWorkspace?.widgets.find((w) => w.id === x.id)?.mappedFolderPath)"
          :key="b.id"
          :value="b.id"
        >
          {{ b.label }}
        </option>
      </select>
      <button
        type="button"
        class="mini-pill"
        @click="handlePinDropPaths(Array.from(selectedPaths)); selectedPaths = new Set()"
      >
        固定到星轨
      </button>
      <button
        type="button"
        class="mini-pill danger"
        @click="handleHideItems(Array.from(selectedPaths))"
      >
        批量隐藏
      </button>
      <button type="button" class="mini-pill" @click="selectedPaths = new Set()">取消选择</button>
    </div>

    <!-- Browser Bookmark Import Modal -->
    <BookmarkImportModal
      v-if="bookmarkModal"
      :total-count="bookmarkModal.items.length"
      :selected-count="bookmarkModal.selectedUrls.size"
      :search="bookmarkModal.search"
      :folder="bookmarkModal.folder"
      :target-box-id="bookmarkModal.targetBoxId"
      :folders="bookmarkFolders"
      :target-boxes="allCategoryBoxes.filter((x) => !workspacesData?.workspaces.flatMap((w) => w.widgets).find((w) => w.id === x.id)?.mappedFolderPath)"
      :filtered-bookmarks="filteredBookmarks"
      :selected-urls="bookmarkModal.selectedUrls"
      @update:search="bookmarkModal.search = $event"
      @update:folder="bookmarkModal.folder = $event"
      @update:target-box-id="bookmarkModal.targetBoxId = $event"
      @select-all="selectAllFilteredBookmarks"
      @clear-selection="bookmarkModal.selectedUrls = new Set()"
      @toggle-select="toggleBookmarkSelect"
      @close="bookmarkModal = null"
      @confirm="confirmImportBookmarks"
    />

    <!-- Rule Reorg Preview Modal -->
    <RulePreviewModal
      v-if="ruleReorgModal"
      :scope="ruleReorgModal.scope"
      :suggestions="ruleReorgModal.suggestions"
      :selected-paths="ruleReorgModal.selectedPaths"
      @switch-scope="switchRuleReorgScope"
      @toggle-select="toggleRuleReorgSelect"
      @close="ruleReorgModal = null"
      @confirm="applyRuleReorgPlan"
    />

    <!-- Mapped Folder Drop Modal -->
    <div v-if="mappedDropModal" class="modal-mask" @click.self="mappedDropModal = null">
      <div class="modal-card" style="max-width: 420px;">
        <h3>拖入映射文件夹「{{ mappedDropModal.boxTitle }}」</h3>
        <p class="modal-hint">
          已拖入 {{ mappedDropModal.paths.length }} 个项目，目标目录：{{ mappedDropModal.targetDir }}
        </p>
        <div class="modal-actions" style="flex-wrap: wrap; justify-content: flex-end;">
          <button type="button" class="pill-btn" @click="mappedDropModal = null">取消</button>
          <button type="button" class="pill-btn" @click="resolveMappedDrop('shortcut')">仅快捷方式</button>
          <button type="button" class="pill-btn" @click="resolveMappedDrop('move')">移动到文件夹</button>
          <button type="button" class="pill-btn primary" @click="resolveMappedDrop('copy')">复制到文件夹</button>
        </div>
      </div>
    </div>

    <!-- Disaster Recovery Modal -->
    <div v-if="recoverySnapshotModal" class="modal-mask" @click.self="dismissRecoveryModal">
      <div class="modal-card" style="max-width: 430px;">
        <h3>检测到配置文件异常</h3>
        <p class="modal-hint" style="line-height: 1.6;">
          工作台检测到上次配置文件损坏并已自动备份。发现可用的最近快照（{{
            new Date(recoverySnapshotModal.createdAtMs).toLocaleString()
          }}），是否立即恢复？
        </p>
        <div class="modal-actions">
          <button type="button" class="pill-btn" @click="dismissRecoveryModal">全新开始</button>
          <button type="button" class="pill-btn primary" @click="confirmRecoveryRestore">一键恢复此快照</button>
        </div>
      </div>
    </div>

    <!-- Uninstall Confirmation Modal -->
    <MeteorCaptureModal
      v-if="meteorCaptureOpen"
      @close="meteorCaptureOpen = false"
      @capture="(payload) => { handleQuickCapture(payload); showToast('✦ 已化作微光收进星笺'); }"
    />

    <UninstallModal
      v-if="uninstallModalOpen"
      :install-mode-info="installModeInfo"
      :delete-data="uninstallDeleteData"
      :confirm-input="uninstallConfirmInput"
      :countdown="uninstallCountdown"
      :can-confirm="canConfirmUninstall"
      @update:delete-data="uninstallDeleteData = $event"
      @update:confirm-input="uninstallConfirmInput = $event"
      @close="closeUninstallModal"
      @confirm="confirmUninstallWorkbench"
    />

    <!-- Virtual Alias Modal -->
    <div v-if="aliasModal" class="modal-mask" @click.self="aliasModal = null">
      <div class="modal-card">
        <h3>设置虚拟显示别名</h3>
        <p class="modal-hint">仅改变工作台内显示名称，绝不修改桌面原文件。</p>
        <input
          v-model="aliasModal.draft"
          class="modal-input"
          type="text"
          placeholder="留空则恢复原名称"
          @keydown.enter="saveAliasModal"
        />
        <div class="modal-actions">
          <button class="pill-btn" type="button" @click="aliasModal = null">取消</button>
          <button class="pill-btn primary" type="button" @click="saveAliasModal">保存</button>
        </div>
      </div>
    </div>

    <ExternalEntryModal
      :open="externalEntryOpen"
      :initial-draft="externalEntryDraft"
      :category-boxes="allCategoryBoxes"
      @close="externalEntryOpen = false"
      @save="handleSaveExternalEntry"
      @toast="showToast"
    />

    <ShortcutsModal
      :open="shortcutsOpen"
      :hotkey="config?.hotkey || 'Alt+Space'"
      @close="shortcutsOpen = false"
    />

    <!-- Confirm Move to Windows Recycle Bin -->
    <div v-if="recycleConfirmModal" class="modal-mask" @click.self="recycleConfirmModal = null">
      <div class="modal-card">
        <h3>移入 Windows 回收站</h3>
        <p class="modal-hint">
          确认将真实桌面项目「{{ recycleConfirmModal.alias || recycleConfirmModal.name }}」移入系统回收站吗？（后续仍可在 Windows 回收站中还原）
        </p>
        <div class="data-path-box">{{ recycleConfirmModal.path }}</div>
        <div class="modal-actions">
          <button class="pill-btn" type="button" @click="recycleConfirmModal = null">取消</button>
          <button class="pill-btn danger-btn" type="button" @click="confirmRecycleBin">
            移入回收站
          </button>
        </div>
      </div>
    </div>

    <!-- Privacy PIN Unlock Modal -->
    <div v-if="pinModal" class="modal-mask" @click.self="pinModal = null">
      <div class="modal-card">
        <h3>输入隐私锁 PIN 码</h3>
        <input
          v-model="pinModal.draft"
          class="modal-input"
          type="password"
          autofocus
          placeholder="请输入 PIN 码"
          @keydown.enter="confirmPinUnlock"
        />
        <p v-if="pinModal.error" class="modal-hint" style="color: var(--sw-danger)">
          {{ pinModal.error }}
        </p>
        <div class="modal-actions">
          <button class="pill-btn" type="button" @click="pinModal = null">取消</button>
          <button class="pill-btn primary" type="button" @click="confirmPinUnlock">解锁</button>
        </div>
      </div>
    </div>

    <!-- Confirm Delete Workspace -->
    <div v-if="deleteWorkspaceModal" class="modal-mask" @click.self="deleteWorkspaceModal = null">
      <div class="modal-card">
        <h3>删除星域「{{ deleteWorkspaceModal.name }}」</h3>
        <p class="modal-hint">
          删除星域不会删除任何桌面原文件；该星域内的所有图标将自动安全回流至「星尘收件箱」。
        </p>
        <div class="modal-actions">
          <button class="pill-btn" type="button" @click="deleteWorkspaceModal = null">取消</button>
          <button class="pill-btn danger-btn" type="button" @click="confirmDeleteWorkspace">
            确认删除
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.workbench-shell {
  position: relative;
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.workspace-bg-layer {
  position: fixed;
  inset: 0;
  z-index: -1;
  pointer-events: none;
  transition: background 240ms ease;
}

.top-dock-area {
  position: relative;
  z-index: 40;
  min-height: 14px;
}

.top-handle-pill {
  position: absolute;
  top: 6px;
  left: 50%;
  transform: translateX(-50%);
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 3px 14px;
  border-radius: 999px;
  font-size: 11px;
  color: var(--sw-text-muted);
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  box-shadow: var(--sw-specular);
  cursor: pointer;
}

.elevation-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 7px 14px;
  margin: 0 18px 6px;
  border-radius: 10px;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  font-size: 12px;
}

.elevation-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.about-diag-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.about-diag-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.uninstall-confirm-btn {
  background: rgba(220, 38, 38, 0.22);
  color: rgba(255, 255, 255, 0.42);
  border: 1px solid rgba(239, 68, 68, 0.28);
  opacity: 0.65;
  cursor: not-allowed;
  transition: background-color 220ms ease, color 220ms ease, border-color 220ms ease, opacity 220ms ease, box-shadow 220ms ease;
}

.uninstall-confirm-btn.is-ready {
  background: #dc2626;
  color: #ffffff;
  border-color: #ef4444;
  opacity: 1;
  cursor: pointer;
  box-shadow: 0 4px 14px rgba(220, 38, 38, 0.36);
}

.uninstall-confirm-btn.is-ready:hover {
  background: #b91c1c;
}

.batch-action-bar {
  position: fixed;
  bottom: 26px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 900;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-radius: 999px;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.42);
}

.batch-count {
  font-size: 12px;
  font-weight: 600;
  color: var(--sw-accent);
  padding-right: 4px;
}

.batch-select {
  padding: 4px 8px;
  border-radius: 8px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  font-size: 12px;
  outline: none;
}

.canvas-ctx-menu {
  position: fixed;
  z-index: 9400;
  width: 224px;
  padding: 6px;
  border-radius: 12px;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  box-shadow: 0 14px 36px rgba(0, 0, 0, 0.42);
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.canvas-ctx-menu button {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
  padding: 7px 10px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--sw-menu-text);
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
}

.canvas-ctx-menu button:hover {
  background: var(--sw-surface-hover);
}

.ctx-divider {
  height: 1px;
  margin: 4px 6px;
  background: var(--sw-hairline);
}

.ctx-kbd {
  font-size: 10.5px;
  opacity: 0.65;
  font-family: inherit;
}

.topbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 22px 2px;
  opacity: 0;
  max-height: 0;
  overflow: hidden;
  pointer-events: none;
  transform: translateY(-8px);
  transition: opacity 150ms ease, transform 150ms ease, max-height 150ms ease;
}

.topbar.is-visible {
  opacity: 1;
  max-height: 64px;
  overflow: visible;
  pointer-events: auto;
  transform: translateY(0);
}

.brand-star {
  color: var(--sw-accent);
}

.workspace-tabs {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border-radius: 12px;
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  box-shadow: var(--sw-shadow), var(--sw-specular);
}

.tab-btn {
  padding: 5px 12px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-text-muted);
  font-size: 12px;
  font-weight: 500;
  letter-spacing: -0.01em;
  cursor: pointer;
  transition: border-color 140ms ease, background-color 140ms ease, color 140ms ease;
}

.tab-btn:hover {
  color: var(--sw-starlight);
  background: rgba(255, 255, 255, 0.05);
}

.tab-btn.active {
  color: var(--sw-starlight);
  font-weight: 600;
  border-color: var(--sw-border-strong);
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.13), rgba(255, 255, 255, 0.05));
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 0 12px rgba(138, 180, 255, 0.24), inset 0 -1.5px 0 var(--sw-accent);
}

.tab-btn.is-drop-target {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
}

.tab-btn.add-tab {
  padding: 5px 10px;
}

.tab-rename-input {
  width: 110px;
  padding: 4px 10px;
  font-size: 12px;
  border-radius: 999px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-surface-elevated);
  outline: none;
}

.search-wrap {
  flex: 1;
  max-width: 440px;
  margin: 0 auto;
}

.unified-search-btn {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 10px 6px 13px;
  border-radius: 12px;
  border: 1px solid var(--sw-border);
  background: var(--sw-card-sheen), var(--sw-surface);
  box-shadow: var(--sw-shadow), var(--sw-specular);
  cursor: pointer;
  transition: border-color 160ms ease, background-color 160ms ease, box-shadow 160ms ease;
}

.unified-search-btn:hover {
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-elevated);
  box-shadow: var(--sw-shadow), var(--sw-specular), 0 0 0 1px rgba(138, 180, 255, 0.14);
}

.search-placeholder {
  flex: 1;
  text-align: left;
  font-size: 12px;
  color: var(--sw-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.search-kbd {
  padding: 2px 7px;
  font-size: 10.5px;
  font-weight: 500;
  font-family: inherit;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.06);
  box-shadow: inset 0 -1.5px 0 rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.1);
  color: var(--sw-text-muted);
}

.top-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border-radius: 12px;
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  box-shadow: var(--sw-shadow), var(--sw-specular);
}

.add-menu-wrap {
  position: relative;
}

.icon-pill-btn {
  width: 28px;
  height: 28px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
  transition: background 140ms ease, color 140ms ease, transform 120ms ease, box-shadow 140ms ease;
}

.icon-pill-btn:hover,
.icon-pill-btn.active {
  background: rgba(255, 255, 255, 0.08);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.1);
  color: var(--sw-starlight);
}

.icon-pill-btn:active {
  transform: scale(0.94);
}

.add-popover,
.ws-context-menu {
  position: fixed;
  z-index: 95;
  min-width: 136px;
  padding: 4px;
  display: flex;
  flex-direction: column;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius-sm);
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
}

.add-popover {
  position: absolute;
  top: 36px;
  right: 0;
}

.add-popover button,
.ws-context-menu button {
  padding: 6px 10px;
  border: none;
  border-radius: 6px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.add-popover button:hover,
.ws-context-menu button:hover {
  background: var(--sw-accent-soft);
}

.ws-context-menu button.danger-item {
  color: var(--sw-danger);
}

.ws-color-row {
  display: flex;
  align-items: center;
  gap: 5px;
  padding: 6px 8px 4px;
}

.ws-color-dot {
  width: 12px !important;
  height: 12px !important;
  padding: 0 !important;
  border-radius: 50% !important;
}

.ws-color-reset {
  width: auto !important;
  padding: 1px 5px !important;
  font-size: 11px;
}

.pointer-drag-ghost {
  position: fixed;
  z-index: 200;
  pointer-events: none;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border-radius: 14px;
  background: rgba(20, 30, 62, 0.88);
  border: 1px solid var(--sw-accent);
  box-shadow: 0 10px 28px rgba(0, 0, 0, 0.5);
  backdrop-filter: blur(10px);
}

.ghost-icon {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.ghost-fallback {
  font-size: 16px;
}

.ghost-name {
  max-width: 160px;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.ghost-count {
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 700;
  background: var(--sw-accent);
  color: #0b1020;
}

.zen-hint {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  padding: 5px 14px;
  border-radius: 999px;
  font-size: 11px;
  color: var(--sw-text-muted);
  background: var(--sw-surface);
  border: 1px solid var(--sw-border);
  backdrop-filter: blur(10px);
  cursor: pointer;
}

.pill-btn {
  padding: 6px 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  cursor: pointer;
}

.pill-btn:hover {
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-elevated);
}

.pill-btn.primary {
  background: var(--sw-accent-soft);
  border-color: var(--sw-accent);
}

.pill-btn.danger-btn {
  background: rgba(255, 133, 148, 0.18);
  border-color: var(--sw-danger);
  color: var(--sw-danger);
}

.toast-banner {
  position: fixed;
  bottom: 18px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 95;
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 7px 16px;
  border-radius: 999px;
  background: var(--sw-modal-bg);
  color: var(--sw-modal-text);
  border: 1px solid var(--sw-modal-border);
  box-shadow: var(--sw-shadow);
  font-size: 12px;
}

.undo-btn {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  cursor: pointer;
}

.settings-backdrop {
  position: fixed;
  inset: 0;
  z-index: 70;
  display: grid;
  place-items: center;
  background: rgba(4, 8, 18, 0.36);
  backdrop-filter: blur(4px);
  transition: opacity 160ms ease, background 160ms ease;
}

.settings-backdrop.is-peeking {
  opacity: 0.12;
  background: transparent;
  backdrop-filter: none;
}

.settings-modal {
  width: min(900px, 92vw);
  height: min(660px, 86vh);
  display: grid;
  grid-template-columns: 224px 1fr;
  background: var(--sw-modal-bg);
  border: 1px solid var(--sw-modal-border);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated);
  color: var(--sw-modal-text);
  overflow: hidden;
}

.settings-sidebar {
  display: flex;
  flex-direction: column;
  padding: 20px 14px 14px;
  background: var(--sw-modal-sidebar);
  border-right: 1px solid var(--sw-modal-border);
}

.settings-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 10px 16px;
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: 0.01em;
  color: var(--sw-starlight);
}

.settings-brand :deep(.minimal-icon) {
  color: var(--sw-accent);
}

.settings-search-wrap {
  position: relative;
  margin-bottom: 10px;
}

.settings-search-input {
  width: 100%;
  padding: 6px 10px;
  border-radius: 8px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-input-bg);
  color: var(--sw-text);
  font-size: 12px;
  outline: none;
  box-sizing: border-box;
}

.settings-search-input:focus {
  border-color: var(--sw-accent);
}

.settings-search-hits {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  right: 0;
  z-index: 30;
  padding: 4px;
  border-radius: 9px;
  background: var(--sw-menu-bg);
  border: 1px solid var(--sw-border-strong);
  box-shadow: var(--sw-shadow-elevated);
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.settings-search-hit {
  padding: 6px 8px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--sw-menu-text);
  font-size: 11.5px;
  text-align: left;
  cursor: pointer;
}

.settings-search-hit:hover {
  background: var(--sw-accent-soft);
}

.expander-head {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 2px 0;
  border: none;
  background: transparent;
  color: var(--sw-starlight);
  text-align: left;
  cursor: pointer;
}

.expander-title-wrap {
  display: flex;
  align-items: center;
  gap: 10px;
}

.expander-title {
  font-size: 13px;
  font-weight: 600;
}

.expander-sub {
  font-size: 11px;
  color: var(--sw-text-muted);
  margin-top: 2px;
}

.settings-nav {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.settings-nav-btn {
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: var(--sw-modal-sub);
  font-size: 13px;
  font-weight: 500;
  text-align: left;
  cursor: pointer;
  transition: background 140ms ease, color 140ms ease;
}

.settings-nav-btn:hover {
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
}

.settings-nav-btn.active {
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  font-weight: 600;
}

.settings-nav-btn.active::before {
  content: '';
  position: absolute;
  left: 3px;
  top: 50%;
  transform: translateY(-50%);
  width: 3px;
  height: 16px;
  border-radius: 999px;
  background: var(--sw-accent);
}

.settings-nav-btn.active :deep(.minimal-icon) {
  color: var(--sw-accent);
}

.settings-sidebar-footer {
  margin-top: auto;
  padding: 12px 10px 2px;
  border-top: 1px solid var(--sw-hairline);
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 11px;
  color: var(--sw-text-muted);
}

.sidebar-app-ver {
  padding: 1px 6px;
  border-radius: 999px;
  background: var(--sw-surface);
  border: 1px solid var(--sw-hairline);
  font-variant-numeric: tabular-nums;
}

.settings-main {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}

.settings-main-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 20px 28px 14px;
  border-bottom: 1px solid var(--sw-modal-border);
}

.settings-main-header h2 {
  margin: 0;
  font-size: 19px;
  font-weight: 600;
  color: var(--sw-modal-text);
}

.settings-header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.settings-main-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 18px 28px 28px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.settings-group {
  padding: 16px 18px;
  border-radius: 12px;
  background: var(--sw-modal-card);
  border: 1px solid var(--sw-modal-border);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.settings-group > .setting-row + .setting-row {
  padding-top: 10px;
  border-top: 1px solid var(--sw-hairline);
}

.group-sub {
  font-size: 11px;
  font-weight: 400;
  color: var(--sw-text-muted);
}

.theme-preview-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 10px;
}

.theme-preview-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 6px;
  border-radius: 10px;
  border: 1.5px solid var(--sw-hairline);
  background: var(--sw-surface);
  cursor: pointer;
  transition: border-color 140ms ease, transform 120ms ease, box-shadow 140ms ease;
}

.theme-preview-card:hover {
  border-color: var(--sw-border-strong);
  transform: translateY(-1px);
}

.theme-preview-card.active {
  border-color: var(--sw-accent);
  box-shadow: 0 0 0 2px var(--sw-accent-soft);
}

.theme-mini-win {
  position: relative;
  width: 100%;
  height: 54px;
  border-radius: 6px;
  border: 1px solid;
  display: grid;
  grid-template-columns: 32% 1fr;
  overflow: hidden;
}

.mini-win-side {
  padding: 6px 5px;
  border-right: 1px solid;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.mini-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
}

.mini-line {
  height: 3px;
  width: 100%;
  border-radius: 2px;
  opacity: 0.45;
}

.mini-line.short {
  width: 68%;
}

.mini-win-body {
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.mini-card {
  flex: 1;
  border-radius: 3px;
  border: 1px solid;
}

.theme-check-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  width: 15px;
  height: 15px;
  border-radius: 50%;
  font-size: 9px;
  font-weight: 700;
  display: grid;
  place-items: center;
}

.theme-preview-name {
  font-size: 11.5px;
  font-weight: 500;
  color: var(--sw-text);
}

.sw-range {
  -webkit-appearance: none;
  appearance: none;
  width: 100%;
  height: 4px;
  border-radius: 999px;
  background: rgba(180, 206, 255, 0.18);
  outline: none;
}

.sw-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--sw-accent);
  border: 2px solid #fff;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.45), 0 0 0 2px var(--sw-accent-soft);
  cursor: pointer;
}

.seg-btn {
  flex: 1;
  padding: 5px 8px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  font-size: 12px;
  cursor: pointer;
  transition: background 140ms ease, color 140ms ease, box-shadow 140ms ease;
}

.seg-btn.active {
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  font-weight: 600;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14), 0 1px 4px rgba(0, 0, 0, 0.2);
}

.drawer-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 16px;
  border-bottom: 1px solid var(--sw-border);
}

.drawer-header h2 {
  margin: 0;
  font-size: 15px;
}

.drawer-tabs {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 5px;
  padding: 10px 14px 6px;
  border-bottom: 1px solid var(--sw-border);
}

.theme-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.theme-chip {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 10px;
  border-radius: 10px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  cursor: pointer;
  font-size: 12px;
}

.theme-chip.active {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.theme-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
}

.slider-row {
  display: grid;
  grid-template-columns: 116px 1fr 52px;
  align-items: center;
  gap: 12px;
  font-size: 12px;
  padding: 2px 0;
}

.slider-row + .slider-row {
  padding-top: 10px;
  border-top: 1px solid var(--sw-hairline);
}

.slider-label {
  color: var(--sw-text);
  white-space: nowrap;
}

.slider-val {
  text-align: right;
  font-variant-numeric: tabular-nums;
  color: var(--sw-text-muted);
  font-size: 11.5px;
}

.density-row {
  display: flex;
  gap: 4px;
  padding: 3px;
  border-radius: 10px;
  background: var(--sw-input-bg);
  border: 1px solid var(--sw-hairline);
}

.browse-row {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.drawer-tab {
  padding: 6px 8px;
  font-size: 12px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.drawer-tab.active {
  color: var(--sw-starlight);
  background: var(--sw-accent-soft);
  border-color: var(--sw-border-strong);
}

.close-btn {
  border: none;
  background: transparent;
  cursor: pointer;
}

.drawer-body {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  overflow-y: auto;
}

.quick-tools-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  padding-bottom: 10px;
  border-bottom: 1px solid var(--sw-border);
}

.quick-tools-grid .pill-btn {
  font-size: 12px;
  text-align: center;
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  cursor: pointer;
}

.rules-section {
  padding-top: 10px;
  border-top: 1px solid var(--sw-border);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.rules-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-weight: 600;
}

.mini-pill {
  padding: 3px 9px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-accent-soft);
  cursor: pointer;
}

.rule-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 8px;
  border-radius: var(--sw-radius-sm);
  background: var(--sw-panel-inset);
}

.dir-text {
  flex: 1;
  min-width: 0;
  font-size: 11px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rule-check {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  cursor: pointer;
}

.rule-del {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.rule-del:hover {
  color: var(--sw-danger);
}

.rule-creator {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px;
  border-radius: var(--sw-radius-sm);
  border: 1px dashed var(--sw-border);
}

.rule-creator input,
.rule-creator select,
.hotkey-row input {
  padding: 5px 8px;
  font-size: 12px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: var(--sw-input-bg);
  color: var(--sw-text);
}

.hotkey-row {
  display: flex;
  gap: 6px;
}

.hotkey-row input {
  flex: 1;
}

.backup-section {
  padding-top: 10px;
  border-top: 1px solid var(--sw-border);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.backup-actions {
  display: flex;
  gap: 8px;
}

.import-label {
  display: inline-flex;
  align-items: center;
}

.data-path-box {
  margin-top: 4px;
  padding: 10px;
  border-radius: var(--sw-radius-sm);
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-border);
  font-size: 11px;
  word-break: break-all;
}

.path-label {
  color: var(--sw-text-muted);
  margin-bottom: 4px;
}

.modal-mask {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: grid;
  place-items: center;
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(6px);
}

.modal-card {
  width: 380px;
  max-width: 92vw;
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  background: var(--sw-modal-bg);
  color: var(--sw-modal-text);
  border: 1px solid var(--sw-modal-border);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow);
}

.modal-card h3 {
  margin: 0;
  font-size: 15px;
}

.modal-hint {
  margin: 0;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.modal-input,
.modal-card input[type='text'] {
  width: 100%;
  padding: 8px 11px;
  border-radius: var(--sw-radius-sm);
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  caret-color: var(--sw-accent);
  font-size: 13px;
  outline: none;
}

.modal-input:focus,
.modal-card input[type='text']:focus {
  border-color: var(--sw-accent);
  box-shadow: 0 0 0 2px var(--sw-accent-soft);
}

.modal-input::placeholder,
.modal-card input[type='text']::placeholder {
  color: var(--sw-modal-sub);
  opacity: 0.78;
}

.modal-input:focus {
  border-color: var(--sw-accent);
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 4px;
}
.about-hero-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.about-app-name {
  font-size: 16px;
  font-weight: 700;
  color: var(--sw-starlight);
}

.about-app-meta {
  font-size: 12px;
  color: var(--sw-muted);
  margin-top: 3px;
}

.about-section-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--sw-starlight);
  margin-bottom: 6px;
}

.about-text {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.65;
  color: var(--sw-muted);
}

.about-disclaimer-list {
  margin: 0;
  padding-left: 18px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
  line-height: 1.6;
  color: var(--sw-muted);
}

.update-status-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.update-header-row {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.update-version-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--sw-starlight);
}

.update-version-sub {
  font-size: 12px;
  color: var(--sw-muted);
  margin-top: 4px;
}

.update-badge {
  padding: 3px 10px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  background: var(--sw-surface);
  color: var(--sw-muted);
  border: 1px solid var(--sw-border);
  white-space: nowrap;
}

.update-badge.up-to-date {
  background: rgba(34, 197, 94, 0.14);
  color: #4ade80;
  border-color: rgba(34, 197, 94, 0.35);
}

.update-badge.update-available {
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
  border-color: var(--sw-accent);
}

.update-badge.error {
  background: rgba(239, 68, 68, 0.14);
  color: #f87171;
  border-color: rgba(239, 68, 68, 0.35);
}

.update-actions-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.update-progress-box {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--sw-surface);
  border: 1px solid var(--sw-hairline);
}

.update-progress-head,
.update-progress-meta {
  display: flex;
  justify-content: space-between;
  font-size: 11.5px;
  color: var(--sw-text-muted);
  font-variant-numeric: tabular-nums;
}

.update-progress-track {
  height: 6px;
  border-radius: 999px;
  background: var(--sw-input-bg);
  overflow: hidden;
}

.update-progress-fill {
  height: 100%;
  border-radius: 999px;
  background: var(--sw-accent);
  transition: width 160ms ease;
}

.update-notes-pre {
  margin: 8px 0 0;
  padding: 10px 12px;
  max-height: 200px;
  overflow-y: auto;
  border-radius: 10px;
  background: var(--sw-surface);
  border: 1px solid var(--sw-border);
  font-family: inherit;
  font-size: 12px;
  line-height: 1.6;
  color: var(--sw-muted);
  white-space: pre-wrap;
  word-break: break-word;
}

.mode-switch-pill {
  font-size: 12px;
  font-weight: 600;
  padding: 0 10px;
  letter-spacing: 0.02em;
}

.mode-selector-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.mode-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: 12px;
  border: 1px solid var(--sw-modal-border);
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  text-align: left;
  cursor: pointer;
  transition: border-color 160ms ease, box-shadow 160ms ease, transform 160ms ease;
}

.mode-card:hover {
  transform: translateY(-1px);
  border-color: var(--sw-accent);
}

.mode-card.active {
  border-color: var(--sw-accent);
  box-shadow: 0 0 0 1px var(--sw-accent), 0 6px 18px rgba(138, 180, 255, 0.18);
}

.mode-card-preview {
  width: 44px;
  height: 36px;
  border-radius: 8px;
  flex-shrink: 0;
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  overflow: hidden;
}

.glass-preview {
  background: linear-gradient(135deg, rgba(148, 163, 184, 0.25), rgba(100, 116, 139, 0.18));
  border: 1px solid rgba(255, 255, 255, 0.22);
}

.glass-preview .mp-box {
  width: 14px;
  height: 18px;
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.28);
}

.stellar-preview {
  background: radial-gradient(circle at 50% 50%, rgba(138, 180, 255, 0.24), rgba(12, 18, 36, 0.92));
  border: 1px solid rgba(138, 180, 255, 0.45);
}

.stellar-preview .mp-orbit {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 1px dashed rgba(138, 180, 255, 0.6);
}

.stellar-preview .mp-star {
  position: absolute;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #e8c98a;
  box-shadow: 0 0 8px #e8c98a;
}

.mode-card-info {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.mode-card-info strong {
  font-size: 13px;
}

.mode-card-info span {
  font-size: 11px;
  color: var(--sw-modal-muted);
}

.stellar-wallpaper-layer {
  position: fixed;
  inset: 0;
  z-index: 0;
  background-size: cover;
  background-position: center;
  pointer-events: none;
}

.stellar-wp-picker {
  margin-top: 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.stellar-wp-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--sw-modal-muted);
}

.stellar-wp-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
}

.stellar-wp-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 6px;
  border-radius: 10px;
  border: 1px solid var(--sw-modal-border);
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  font-size: 11px;
  cursor: pointer;
}

.stellar-wp-btn.active {
  border-color: var(--sw-accent);
  box-shadow: 0 0 0 1px var(--sw-accent);
}

.stellar-wp-thumb {
  width: 100%;
  height: 36px;
  border-radius: 6px;
  background-size: cover;
  background-position: center;
  background-color: rgba(138, 180, 255, 0.1);
}
</style>
