<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import GridCanvas from '@/core/canvas/GridCanvas.vue';
import { filterDesktopItems } from '@/core/search/fuzzySearch';
import { tauriBridge } from '@/core/tauri-bridge';
import type {
  DataPathsInfo,
  DesktopItem,
  WorkbenchConfig,
  WorkbenchMode,
  WorkspacesData,
} from '@/core/plugin-host/types';

const searchQuery = ref('');
const searchInputRef = ref<HTMLInputElement | null>(null);
const settingsOpen = ref(false);
const isElevated = ref(false);

const items = ref<DesktopItem[]>([]);
const config = ref<WorkbenchConfig | null>(null);
const workspacesData = ref<WorkspacesData | null>(null);
const dataPaths = ref<DataPathsInfo | null>(null);

const activeWorkspace = computed(() => {
  if (!workspacesData.value) return null;
  return (
    workspacesData.value.workspaces.find(
      (w) => w.id === workspacesData.value?.activeWorkspaceId,
    ) ?? workspacesData.value.workspaces[0] ?? null
  );
});

const itemsByWidget = computed<Record<string, DesktopItem[]>>(() => {
  const map: Record<string, DesktopItem[]> = {};
  if (!activeWorkspace.value) return map;

  const itemLookup = new Map(items.value.map((i) => [i.path, i]));
  const assignedPaths = new Set<string>();
  for (const ws of workspacesData.value?.workspaces ?? []) {
    for (const w of ws.widgets) {
      if (!w.isInbox) {
        w.itemPaths.forEach((p) => assignedPaths.add(p));
      }
    }
  }

  const query = searchQuery.value.trim();
  for (const widget of activeWorkspace.value.widgets) {
    const rawList = widget.isInbox
      ? items.value.filter((item) => !assignedPaths.has(item.path))
      : widget.itemPaths
          .map((p) => itemLookup.get(p))
          .filter((v): v is DesktopItem => Boolean(v));

    map[widget.id] = query ? filterDesktopItems(rawList, query) : rawList;
  }
  return map;
});

async function refreshDesktopItems(): Promise<void> {
  items.value = await tauriBridge.scanDesktopItems();
}

async function handleLaunch(path: string, asAdmin: boolean): Promise<void> {
  await tauriBridge.launchItem(path, asAdmin);
}

async function handleReveal(path: string): Promise<void> {
  await tauriBridge.revealInExplorer(path);
}

async function persistWorkspaces(): Promise<void> {
  if (workspacesData.value) {
    await tauriBridge.saveWorkspaces(workspacesData.value);
  }
}

async function handleMoveItem(itemPath: string, targetWidgetId: string): Promise<void> {
  if (!workspacesData.value) return;
  for (const ws of workspacesData.value.workspaces) {
    for (const widget of ws.widgets) {
      widget.itemPaths = widget.itemPaths.filter((p) => p !== itemPath);
      if (widget.id === targetWidgetId && !widget.isInbox) {
        widget.itemPaths.push(itemPath);
      }
    }
  }
  await persistWorkspaces();
}

async function handleToggleCollapse(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.collapsed = !widget.collapsed;
  await persistWorkspaces();
}

async function handleToggleViewMode(widgetId: string): Promise<void> {
  const widget = activeWorkspace.value?.widgets.find((w) => w.id === widgetId);
  if (!widget) return;
  widget.viewMode = widget.viewMode === 'list' ? 'grid' : 'list';
  await persistWorkspaces();
}

async function switchWorkspace(id: string): Promise<void> {
  if (!workspacesData.value) return;
  workspacesData.value.activeWorkspaceId = id;
  await persistWorkspaces();
}

async function toggleMode(): Promise<void> {
  if (!config.value) return;
  const next: WorkbenchMode =
    config.value.mode === 'desktop-pinned' ? 'background-hidden' : 'desktop-pinned';
  config.value.mode = next;
  await tauriBridge.setWorkbenchMode(next);
  await tauriBridge.saveConfig(config.value);
}

async function updateConfig(): Promise<void> {
  if (config.value) {
    await tauriBridge.saveConfig(config.value);
  }
}

function onGlobalKeydown(e: KeyboardEvent): void {
  if ((e.ctrlKey && e.key.toLowerCase() === 'k') || (e.key === '/' && document.activeElement !== searchInputRef.value)) {
    e.preventDefault();
    searchInputRef.value?.focus();
  } else if (e.key === 'Escape') {
    if (searchQuery.value) {
      searchQuery.value = '';
    } else if (settingsOpen.value) {
      settingsOpen.value = false;
    } else {
      isElevated.value = false;
    }
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onGlobalKeydown);
  const [loadedConfig, loadedWs, paths] = await Promise.all([
    tauriBridge.loadConfig(),
    tauriBridge.loadWorkspaces(),
    tauriBridge.getDataPaths(),
  ]);
  config.value = loadedConfig;
  workspacesData.value = loadedWs;
  dataPaths.value = paths;
  await refreshDesktopItems();
});

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
});
</script>

<template>
  <div class="workbench-shell" :class="{ 'is-elevated': isElevated }">
    <header class="topbar">
      <div class="brand">
        <span class="brand-star">✦</span>
        <span class="brand-name">星空工作台</span>
      </div>

      <nav v-if="workspacesData" class="workspace-tabs">
        <button
          v-for="ws in workspacesData.workspaces"
          :key="ws.id"
          type="button"
          class="tab-btn"
          :class="{ active: ws.id === activeWorkspace?.id }"
          @click="switchWorkspace(ws.id)"
        >
          {{ ws.name }}
        </button>
      </nav>

      <div class="search-wrap">
        <input
          ref="searchInputRef"
          v-model="searchQuery"
          class="search-input"
          type="text"
          placeholder="搜索桌面图标、别名或首字母 (Ctrl+K)"
        />
      </div>

      <div class="top-actions">
        <button class="pill-btn" type="button" @click="refreshDesktopItems">刷新桌面</button>
        <button class="pill-btn" type="button" @click="tauriBridge.toggleNativeDesktopIcons()">
          原生图标开关
        </button>
        <button v-if="config" class="pill-btn" type="button" @click="toggleMode">
          {{ config.mode === 'desktop-pinned' ? '贴桌面底' : '后台隐藏' }}
        </button>
        <button class="pill-btn" type="button" @click="settingsOpen = !settingsOpen">设置</button>
      </div>
    </header>

    <GridCanvas
      v-if="activeWorkspace"
      :widgets="activeWorkspace.widgets"
      :items-by-widget="itemsByWidget"
      @launch="handleLaunch"
      @reveal="handleReveal"
      @toggle-collapse="handleToggleCollapse"
      @toggle-view-mode="handleToggleViewMode"
      @move-item="handleMoveItem"
    />

    <aside v-if="settingsOpen && config" class="settings-drawer">
      <div class="drawer-header">
        <h2>工作台设置</h2>
        <button class="close-btn" type="button" @click="settingsOpen = false">✕</button>
      </div>
      <div class="drawer-body">
        <label class="setting-row">
          <span>开机静默自启</span>
          <input v-model="config.autoStart" type="checkbox" @change="updateConfig" />
        </label>
        <label class="setting-row">
          <span>全局快捷键唤出 ({{ config.hotkey }})</span>
          <input v-model="config.hotkeyEnabled" type="checkbox" @change="updateConfig" />
        </label>
        <label class="setting-row">
          <span>启用悬浮球唤出</span>
          <input v-model="config.floatingBallEnabled" type="checkbox" @change="updateConfig" />
        </label>
        <label class="setting-row">
          <span>退出工作台时自动恢复原生桌面图标</span>
          <input v-model="config.restoreNativeIconsOnExit" type="checkbox" @change="updateConfig" />
        </label>
        <label class="setting-row">
          <span>新桌面图标自动规则分流</span>
          <input v-model="config.autoRouteEnabled" type="checkbox" @change="updateConfig" />
        </label>
        <div v-if="dataPaths" class="data-path-box">
          <div class="path-label">
            数据目录 ({{ dataPaths.isPortable ? '便携模式' : '标准模式' }})
          </div>
          <code>{{ dataPaths.dataDir }}</code>
        </div>
      </div>
    </aside>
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

.topbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 18px 4px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px;
  border-radius: 999px;
  background: var(--sw-surface);
  border: 1px solid var(--sw-border);
  backdrop-filter: blur(var(--sw-blur));
  font-weight: 600;
}

.brand-star {
  color: var(--sw-accent);
}

.workspace-tabs {
  display: flex;
  gap: 6px;
}

.tab-btn {
  padding: 6px 12px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  color: var(--sw-text-muted);
  cursor: pointer;
}

.tab-btn.active {
  color: var(--sw-text);
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-elevated);
}

.search-wrap {
  flex: 1;
  max-width: 420px;
}

.search-input {
  width: 100%;
  padding: 7px 14px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  backdrop-filter: blur(var(--sw-blur));
  outline: none;
}

.search-input:focus {
  border-color: var(--sw-accent);
}

.top-actions {
  margin-left: auto;
  display: flex;
  gap: 8px;
}

.pill-btn {
  padding: 6px 12px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  backdrop-filter: blur(var(--sw-blur));
  cursor: pointer;
}

.pill-btn:hover {
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-elevated);
}

.settings-drawer {
  position: fixed;
  top: 16px;
  right: 16px;
  bottom: 16px;
  width: 320px;
  z-index: 60;
  display: flex;
  flex-direction: column;
  background: var(--sw-surface-elevated);
  backdrop-filter: blur(20px);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow);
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

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  cursor: pointer;
}

.data-path-box {
  margin-top: 8px;
  padding: 10px;
  border-radius: var(--sw-radius-sm);
  background: rgba(8, 12, 24, 0.55);
  border: 1px solid var(--sw-border);
  font-size: 11px;
  word-break: break-all;
}

.path-label {
  color: var(--sw-text-muted);
  margin-bottom: 4px;
}
</style>
