<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import {
  beginItemPointerDrag,
  pointerDragState,
  wasRecentlyDragged,
} from '@/core/canvas/usePointerItemDrag';
import { BOX_ACCENT_COLORS } from '@/core/theme/themes';
import MinimalIcon, { type MinimalIconName } from '@/core/ui/MinimalIcon.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';

export interface BoxTargetOption {
  id: string;
  label: string;
}

const props = defineProps<{
  widget: GridWidgetPlacement;
  items: DesktopItem[];
  newPaths?: Set<string>;
  selectedPaths?: Set<string>;
  pinnedPaths?: string[];
  allBoxes?: BoxTargetOption[];
  sameWorkspaceBoxes?: BoxTargetOption[];
  otherWorkspaces?: Array<{ id: string; name: string }>;
  externalHoverBoxId?: string | null;
  isStellarMode?: boolean;
  topFrequentPaths?: Set<string>;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  selectItem: [path: string | null, multi: boolean];
  toggleCollapse: [widgetId: string];
  toggleAutoRollup: [widgetId: string];
  toggleViewMode: [widgetId: string];
  toggleLock: [widgetId: string];
  sortBox: [widgetId: string, mode: 'name' | 'freq' | 'recent'];
  moveItems: [itemPaths: string[], targetWidgetId: string];
  reorderItem: [widgetId: string, draggedPath: string, targetPath: string];
  pinDock: [itemPaths: string[]];
  switchWorkspace: [workspaceId: string];
  renameBox: [widgetId: string, title: string];
  deleteBox: [widgetId: string];
  moveBoxToWorkspace: [widgetId: string, targetWorkspaceId: string];
  moveBoxToNewWorkspace: [widgetId: string];
  mergeIntoBox: [widgetId: string, targetWidgetId: string];
  ungroupBox: [widgetId: string];
  smartOrganize: [];
  aiCategorizeInbox: [];
  setBoxColor: [widgetId: string, color: string];
  setBoxAppearance: [
    widgetId: string,
    patch: { accentColor?: string; boxIcon?: string; customOpacity?: number | null },
  ];
  editAlias: [item: DesktopItem];
  changeIcon: [path: string];
  resetIcon: [path: string];
  editExternal: [item: DesktopItem];
  togglePin: [path: string];
  returnToInbox: [itemPath: string];
  hideItem: [itemPath: string];
  requestRecycle: [item: DesktopItem];
  removeExternal: [itemPath: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const BOX_ICON_OPTIONS: Array<{ id: string; label: string; icon?: MinimalIconName }> = [
  { id: 'dot', label: '默认圆点' },
  { id: 'box', label: '收纳盒', icon: 'box' },
  { id: 'sparkle', label: '星芒', icon: 'sparkle' },
  { id: 'globe', label: '网络', icon: 'globe' },
  { id: 'layout', label: '矩阵', icon: 'layout' },
  { id: 'sliders', label: '工具', icon: 'sliders' },
  { id: 'folder-search', label: '目录', icon: 'folder-search' },
  { id: 'workflow', label: '闪电', icon: 'workflow' },
  { id: 'zen', label: '月牙', icon: 'zen' },
];

const OPACITY_PRESETS: Array<{ label: string; value: number | null }> = [
  { label: '通透 30%', value: 30 },
  { label: '标准 55%', value: 55 },
  { label: '压暗 75%', value: 75 },
  { label: '深暗 90%', value: 90 },
  { label: '跟随全局', value: null },
];

const draftOpacity = ref<number | null>(null);
const effectiveOpacity = computed(() => draftOpacity.value ?? props.widget.customOpacity ?? null);

const boxCustomStyle = computed(() => {
  const op = effectiveOpacity.value;
  if (op == null) return undefined;
  const clamped = Math.max(25, Math.min(95, op)) / 100;
  return {
    '--sw-surface': `rgba(var(--sw-surface-rgb), ${clamped.toFixed(2)})`,
  };
});

function onBoxOpacityInput(e: Event): void {
  const val = Number((e.target as HTMLInputElement).value);
  if (!Number.isFinite(val)) return;
  draftOpacity.value = val;
}

function onBoxOpacityCommit(e: Event): void {
  const val = Number((e.target as HTMLInputElement).value);
  draftOpacity.value = null;
  if (!Number.isFinite(val)) return;
  emit('setBoxAppearance', props.widget.id, { customOpacity: val });
}

function selectOpacityPreset(val: number | null): void {
  draftOpacity.value = null;
  emit('setBoxAppearance', props.widget.id, { customOpacity: val });
}

const isHovered = ref(false);
const editingTitle = ref(false);
const titleDraft = ref('');
const colorPickerOpen = ref(false);
const appearancePos = ref({ x: 16, y: 80 });

function toggleAppearancePopover(e: MouseEvent): void {
  if (colorPickerOpen.value) {
    colorPickerOpen.value = false;
    return;
  }
  const rect = (e.currentTarget as HTMLElement | null)?.getBoundingClientRect();
  const popW = 232;
  const popH = 220;
  const rawX = rect ? rect.left : e.clientX;
  const rawY = rect ? rect.bottom + 6 : e.clientY + 8;
  appearancePos.value = {
    x: Math.max(12, Math.min(rawX, window.innerWidth - popW - 12)),
    y: Math.max(12, Math.min(rawY, window.innerHeight - popH - 12)),
  };
  colorPickerOpen.value = true;
}
const sortMenuOpen = ref(false);
const wsMoveMenuOpen = ref(false);
const moveSubmenuOpen = ref(false);
const moveSubmenuPinned = ref(false);
let submenuCloseTimer: ReturnType<typeof setTimeout> | null = null;

// Real-folder mapped box state (strictly read-only)
const mappedItems = ref<DesktopItem[]>([]);
const mappedIcons = ref<Record<string, string>>({});
const loadingMapped = ref(false);

async function refreshMappedFolder(): Promise<void> {
  const dir = props.widget.mappedFolderPath;
  if (!dir) return;
  loadingMapped.value = true;
  try {
    const entries = await tauriBridge.listDirectoryEntries(dir);
    mappedItems.value = entries;
    const iconReq = entries.slice(0, 36).map((e) => ({ path: e.path, modifiedMs: e.modifiedMs }));
    if (iconReq.length > 0) {
      const icons = await tauriBridge.getItemIcons(iconReq);
      mappedIcons.value = { ...mappedIcons.value, ...icons };
    }
  } catch {
    mappedItems.value = [];
  } finally {
    loadingMapped.value = false;
  }
}

const displayItems = computed<DesktopItem[]>(() => {
  if (props.widget.mappedFolderPath) {
    return mappedItems.value.map((i) => ({
      ...i,
      iconDataUrl: mappedIcons.value[i.path] || i.iconDataUrl,
    }));
  }
  return props.items;
});

watch(
  () => props.widget.mappedFolderPath,
  (dir) => {
    if (dir) void refreshMappedFolder();
  },
  { immediate: true },
);

let unlistenFolderChanged: (() => void) | null = null;

onMounted(async () => {
  if (props.widget.mappedFolderPath) {
    void refreshMappedFolder();
  }
  unlistenFolderChanged = await tauriBridge.onFolderChanged((changedDir) => {
    const mine = props.widget.mappedFolderPath;
    if (!mine) return;
    if (changedDir.replace(/\//g, '\\').toLowerCase() === mine.replace(/\//g, '\\').toLowerCase()) {
      void refreshMappedFolder();
    }
  });
});

onUnmounted(() => {
  if (unlistenFolderChanged) unlistenFolderChanged();
  window.removeEventListener('mousedown', onWindowMouseDown);
});

// Folder Stack Popover state (strictly read-only preview)
const stackPopover = ref<{
  path: string;
  name: string;
  history: Array<{ path: string; name: string }>;
  entries: DesktopItem[];
  icons: Record<string, string>;
  x: number;
  y: number;
  loading: boolean;
  error?: string;
  filter: string;
} | null>(null);

const filteredStackEntries = computed(() => {
  if (!stackPopover.value) return [];
  const q = stackPopover.value.filter.trim().toLowerCase();
  if (!q) return stackPopover.value.entries;
  return stackPopover.value.entries.filter((e) => e.name.toLowerCase().includes(q));
});

async function openFolderStack(
  e: MouseEvent,
  folderPath: string,
  folderName: string,
  pushHistory = false,
  overrideHistory?: Array<{ path: string; name: string }>,
): Promise<void> {
  e.stopPropagation();
  const prevHistory = overrideHistory
    ? overrideHistory
    : pushHistory && stackPopover.value
      ? [...stackPopover.value.history, { path: stackPopover.value.path, name: stackPopover.value.name }]
      : [];
  const x = stackPopover.value ? stackPopover.value.x : Math.max(12, Math.min(e.clientX, window.innerWidth - 416));
  const y = stackPopover.value ? stackPopover.value.y : Math.max(12, Math.min(e.clientY + 8, window.innerHeight - 376));
  stackPopover.value = {
    path: folderPath,
    name: folderName,
    history: prevHistory,
    entries: [],
    icons: {},
    x,
    y,
    loading: true,
    error: undefined,
    filter: '',
  };
  try {
    const entries = await tauriBridge.listDirectoryEntries(folderPath);
    if (!stackPopover.value || stackPopover.value.path !== folderPath) return;
    stackPopover.value.entries = entries;
    stackPopover.value.loading = false;
    const iconReq = entries.slice(0, 60).map((it) => ({ path: it.path, modifiedMs: it.modifiedMs }));
    if (iconReq.length > 0) {
      const icons = await tauriBridge.getItemIcons(iconReq);
      if (stackPopover.value && stackPopover.value.path === folderPath) {
        stackPopover.value.icons = icons;
      }
    }
  } catch (err) {
    if (stackPopover.value && stackPopover.value.path === folderPath) {
      stackPopover.value.loading = false;
      stackPopover.value.error = err instanceof Error ? err.message : String(err);
    }
  }
}

async function navigateStackBack(): Promise<void> {
  if (!stackPopover.value || stackPopover.value.history.length === 0) return;
  const hist = [...stackPopover.value.history];
  const prev = hist.pop()!;
  const fakeEvent = { stopPropagation: () => {}, clientX: stackPopover.value.x, clientY: stackPopover.value.y } as MouseEvent;
  await openFolderStack(fakeEvent, prev.path, prev.name, false, hist);
}

function openMoveSubmenu(): void {
  if (submenuCloseTimer) {
    clearTimeout(submenuCloseTimer);
    submenuCloseTimer = null;
  }
  moveSubmenuOpen.value = true;
}

function scheduleCloseMoveSubmenu(): void {
  if (moveSubmenuPinned.value) return;
  if (submenuCloseTimer) clearTimeout(submenuCloseTimer);
  submenuCloseTimer = setTimeout(() => {
    moveSubmenuOpen.value = false;
    submenuCloseTimer = null;
  }, 240);
}

function togglePinMoveSubmenu(): void {
  if (submenuCloseTimer) {
    clearTimeout(submenuCloseTimer);
    submenuCloseTimer = null;
  }
  moveSubmenuPinned.value = !moveSubmenuPinned.value;
  moveSubmenuOpen.value = moveSubmenuPinned.value;
}
const contextItem = ref<{
  item: DesktopItem;
  x: number;
  y: number;
  flipLeft: boolean;
  flipUp: boolean;
} | null>(null);

const viewMode = computed(() => props.widget.viewMode ?? 'grid');
const orbitHoveredName = ref<string>('');

const orbitNodes = computed(() => {
  const list = displayItems.value.slice(0, 12);
  const innerCount = Math.min(6, list.length);
  const outerCount = Math.max(0, list.length - 6);
  return list.map((item, idx) => {
    const isOuter = idx >= 6;
    const ringIdx = isOuter ? idx - 6 : idx;
    const ringTotal = isOuter ? outerCount : innerCount;
    const radius = isOuter ? 42 : 28;
    const angle = (ringIdx / Math.max(1, ringTotal)) * Math.PI * 2 - Math.PI / 2;
    const x = 50 + Math.cos(angle) * radius;
    const y = 50 + Math.sin(angle) * radius;
    return { item, x, y };
  });
});

const folderOrbitNodes = computed(() => {
  const entries = filteredStackEntries.value.slice(0, 8);
  const total = entries.length;
  return entries.map((sub, idx) => {
    const angle = (idx / Math.max(1, total)) * Math.PI * 2 - Math.PI / 2;
    const x = 50 + Math.cos(angle) * 35;
    const y = 50 + Math.sin(angle) * 35;
    return { sub, x, y };
  });
});
const isDragOver = computed(
  () =>
    (pointerDragState.active && pointerDragState.hoveredBoxId === props.widget.id) ||
    props.externalHoverBoxId === props.widget.id,
);
const isRolledUp = computed(
  () => Boolean(props.widget.autoRollup) && !isHovered.value && !contextItem.value && !isDragOver.value && !stackPopover.value,
);
const bodyVisible = computed(() => !props.widget.collapsed && !isRolledUp.value);

function glyphFor(item: DesktopItem): string {
  if (item.isDir) return '📁';
  const ext = item.extension.toLowerCase();
  if (ext === 'lnk' || ext === 'exe') return '✦';
  if (ext === 'url' || isHttpUrl(item.path)) return '🌐';
  if (['md', 'txt', 'pdf', 'docx'].includes(ext)) return '📄';
  return '◆';
}

function isHttpUrl(path: string): boolean {
  return path.startsWith('http://') || path.startsWith('https://');
}

function canRunAsAdmin(item: DesktopItem): boolean {
  if (item.isDir || isHttpUrl(item.path)) return false;
  const ext = (item.extension || '').toLowerCase();
  return ['exe', 'lnk', 'bat', 'cmd', 'ps1', 'msi', 'msc'].includes(ext);
}

function isNewItem(path: string): boolean {
  return Boolean(props.newPaths?.has(path));
}

function isSelected(path: string): boolean {
  return Boolean(props.selectedPaths?.has(path));
}

function isPinned(path: string): boolean {
  return Boolean(props.pinnedPaths?.includes(path));
}

function onHeaderMouseDown(e: MouseEvent): void {
  if (e.button !== 0 || editingTitle.value) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest('.box-actions') || target?.closest('input')) return;
  emit('startMove', props.widget.id, e);
}

function startRename(): void {
  if (props.widget.isInbox) return;
  titleDraft.value = props.widget.title;
  editingTitle.value = true;
}

function commitRename(): void {
  if (!editingTitle.value) return;
  editingTitle.value = false;
  const trimmed = titleDraft.value.trim();
  if (trimmed && trimmed !== props.widget.title) {
    emit('renameBox', props.widget.id, trimmed);
  }
}

function onItemMouseDown(e: MouseEvent, item: DesktopItem): void {
  if (e.button !== 0) return;
  const selected = props.selectedPaths;
  const batch =
    selected && selected.has(item.path) && selected.size > 1
      ? Array.from(selected)
      : [item.path];

  beginItemPointerDrag(e, batch, item, props.widget.id, {
    onMoveItems: (paths, targetBoxId) => emit('moveItems', paths, targetBoxId),
    onReorderItem: (wId, dragged, target) => emit('reorderItem', wId, dragged, target),
    onPinDock: (paths) => emit('pinDock', paths),
    onSwitchWorkspace: (wsId) => emit('switchWorkspace', wsId),
  });
}

function onWindowMouseDown(e: MouseEvent): void {
  const target = e.target as HTMLElement | null;
  if (!target?.closest('.stellar-context-menu')) {
    closeContextMenu();
  }
}

function openContextMenu(e: MouseEvent, item: DesktopItem): void {
  e.preventDefault();
  e.stopPropagation();
  emit('selectItem', item.path, false);
  moveSubmenuOpen.value = false;
  const menuW = 204;
  const menuH = 296;
  const maxX = Math.max(8, window.innerWidth - menuW - 8);
  const maxY = Math.max(8, window.innerHeight - menuH - 8);
  const x = Math.min(e.clientX, maxX);
  const y = Math.min(e.clientY, maxY);
  contextItem.value = {
    item,
    x,
    y,
    flipLeft: x + menuW + 196 > window.innerWidth,
    flipUp: y + 240 > window.innerHeight,
  };
  window.addEventListener('mousedown', onWindowMouseDown);
}

function closeContextMenu(): void {
  if (submenuCloseTimer) {
    clearTimeout(submenuCloseTimer);
    submenuCloseTimer = null;
  }
  contextItem.value = null;
  moveSubmenuOpen.value = false;
  moveSubmenuPinned.value = false;
  window.removeEventListener('mousedown', onWindowMouseDown);
}

onUnmounted(() => {
  window.removeEventListener('mousedown', onWindowMouseDown);
});

function onBoxClick(): void {
  closeContextMenu();
  emit('selectItem', null, false);
}

function onItemClick(e: MouseEvent, item: DesktopItem): void {
  if (wasRecentlyDragged()) return;
  closeContextMenu();
  emit('selectItem', item.path, e.ctrlKey || e.metaKey);
}

const launchingPath = ref<string | null>(null);
function triggerItemLaunch(path: string, asAdmin: boolean): void {
  launchingPath.value = path;
  setTimeout(() => {
    if (launchingPath.value === path) launchingPath.value = null;
  }, 340);
  emit('launch', path, asAdmin);
}

function onBoxMouseMove(e: MouseEvent): void {
  const el = e.currentTarget as HTMLElement | null;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  el.style.setProperty('--star-mx', `${e.clientX - rect.left}px`);
  el.style.setProperty('--star-my', `${e.clientY - rect.top}px`);
}
</script>

<template>
  <section
    class="icon-box"
    :class="{
      'is-drag-over': isDragOver,
      'is-collapsed': widget.collapsed || isRolledUp,
      'is-curtain-hovered': widget.autoRollup && isHovered,
    }"
    :data-drop-box="widget.id"
    :style="boxCustomStyle"
    @mouseenter="isHovered = true"
    @mouseleave="isHovered = false"
    @mousemove="onBoxMouseMove"
    @click="onBoxClick"
  >
    <header
      class="box-header"
      :title="widget.isInbox ? '按住标题栏可拖动位置' : '按住标题栏可拖动 · 右键可整盒迁移'"
      @mousedown="onHeaderMouseDown"
      @contextmenu.prevent.stop="!widget.isInbox && (wsMoveMenuOpen = !wsMoveMenuOpen)"
    >
      <div class="box-title-group">
        <button
          type="button"
          class="box-badge-trigger"
          :title="'点击自定义星标色、盒图标与独立不透明度'"
          @click.stop="toggleAppearancePopover($event)"
        >
          <MinimalIcon
            v-if="widget.boxIcon && widget.boxIcon !== 'dot'"
            :name="(widget.boxIcon as MinimalIconName)"
            :size="14"
            :style="{ color: widget.accentColor || 'var(--sw-accent)' }"
          />
          <span
            v-else
            class="box-dot"
            :class="{ inbox: widget.isInbox }"
            :style="widget.accentColor ? { background: widget.accentColor } : undefined"
          />
        </button>
        <Teleport to="body">
          <div
            v-if="colorPickerOpen"
            class="appearance-popover"
            :style="{ left: `${appearancePos.x}px`, top: `${appearancePos.y}px` }"
            @click.stop
            @mousedown.stop
          >
            <div class="ap-title-row">
              <span class="ap-title">分类盒外观</span>
              <button type="button" class="ap-close-btn" title="关闭" @click="colorPickerOpen = false">×</button>
            </div>
            <div class="ap-section">
              <span class="ap-label">星标色</span>
              <div class="ap-row">
                <button
                  v-for="c in BOX_ACCENT_COLORS"
                  :key="c.id"
                  type="button"
                  class="color-swatch"
                  :class="{ active: widget.accentColor === c.color }"
                  :style="{ background: c.color }"
                  :title="c.label"
                  @click="emit('setBoxColor', widget.id, c.color); emit('setBoxAppearance', widget.id, { accentColor: c.color })"
                />
              </div>
            </div>
            <div class="ap-section">
              <span class="ap-label">盒图标</span>
              <div class="ap-row">
                <button
                  v-for="opt in BOX_ICON_OPTIONS"
                  :key="opt.id"
                  type="button"
                  class="ap-icon-btn"
                  :class="{ active: (widget.boxIcon || 'dot') === opt.id }"
                  :title="opt.label"
                  @click="emit('setBoxAppearance', widget.id, { boxIcon: opt.id })"
                >
                  <MinimalIcon v-if="opt.icon" :name="opt.icon" :size="13" />
                  <span v-else class="ap-dot-mini" />
                </button>
              </div>
            </div>
            <div class="ap-section">
              <div class="ap-head">
                <span class="ap-label">独立压暗 / 不透明度</span>
                <span class="ap-val">{{ effectiveOpacity != null ? `${effectiveOpacity}%` : '跟随全局' }}</span>
              </div>
              <div class="ap-presets">
                <button
                  v-for="preset in OPACITY_PRESETS"
                  :key="preset.label"
                  type="button"
                  class="ap-preset-pill"
                  :class="{ active: (effectiveOpacity ?? null) === preset.value }"
                  @click="selectOpacityPreset(preset.value)"
                >
                  {{ preset.label }}
                </button>
              </div>
              <div class="ap-slider-row">
                <input
                  type="range"
                  min="25"
                  max="95"
                  step="5"
                  :value="effectiveOpacity ?? 55"
                  @input="onBoxOpacityInput"
                  @change="onBoxOpacityCommit"
                />
              </div>
            </div>
          </div>
        </Teleport>
        <input
          v-if="editingTitle"
          v-model="titleDraft"
          class="title-input"
          type="text"
          autofocus
          @blur="commitRename"
          @keydown.enter="commitRename"
          @keydown.esc="editingTitle = false"
        />
        <h3
          v-else
          class="box-title"
          :title="widget.isInbox ? widget.title : '按住拖动 · 双击重命名'"
          @dblclick.stop="startRename"
        >
          {{ widget.title }}
        </h3>
        <span class="box-count">{{ displayItems.length }}</span>
        <span
          v-if="widget.mappedFolderPath"
          class="mapped-badge"
          :title="`${widget.mappedFolderPath}（仅支持从外部资源管理器拖入文件，不支持拖入工作台内图标）`"
        >
          映射
        </span>
      </div>
      <div class="box-actions">
        <button
          v-if="widget.mappedFolderPath"
          class="icon-btn"
          type="button"
          title="刷新映射目录"
          @click.stop="refreshMappedFolder"
        >
          ↻
        </button>
        <button
          v-if="widget.isInbox && items.length > 0"
          class="mini-action-btn"
          type="button"
          title="用 AI 智能分析收件箱项目并生成归类建议"
          @click.stop="emit('aiCategorizeInbox')"
        >
          AI 归类
        </button>
        <button
          v-if="widget.isInbox && items.length > 0"
          class="mini-action-btn"
          type="button"
          title="按自动分流规则整理收件箱"
          @click.stop="emit('smartOrganize')"
        >
          一键整理
        </button>
        <button
          v-if="!widget.isInbox"
          class="icon-btn"
          type="button"
          title="整盒迁移到其他星域"
          @click.stop="wsMoveMenuOpen = !wsMoveMenuOpen; sortMenuOpen = false"
        >
          ↗
        </button>
        <div v-if="wsMoveMenuOpen && !widget.isInbox" class="sort-popover" @click.stop>
          <button
            v-for="ws in otherWorkspaces ?? []"
            :key="ws.id"
            type="button"
            @click="emit('moveBoxToWorkspace', widget.id, ws.id); wsMoveMenuOpen = false"
          >
            移至「{{ ws.name }}」
          </button>
          <button
            type="button"
            @click="emit('moveBoxToNewWorkspace', widget.id); wsMoveMenuOpen = false"
          >
            ＋ 新建星域并移入
          </button>
          <template v-if="(sameWorkspaceBoxes ?? []).filter((b) => b.id !== widget.id).length > 0">
            <div class="menu-divider" />
            <button
              v-for="b in (sameWorkspaceBoxes ?? []).filter((x) => x.id !== widget.id)"
              :key="`merge-${b.id}`"
              type="button"
              @click="emit('mergeIntoBox', widget.id, b.id); wsMoveMenuOpen = false"
            >
              合并进「{{ b.label }}」标签组
            </button>
          </template>
          <button
            v-if="widget.tabGroupId"
            type="button"
            @click="emit('ungroupBox', widget.id); wsMoveMenuOpen = false"
          >
            从标签组拆分出来
          </button>
        </div>
        <button
          class="icon-btn"
          type="button"
          title="盒外观：星标色、专属图标与独立压暗"
          @click.stop="toggleAppearancePopover($event); sortMenuOpen = false; wsMoveMenuOpen = false"
        >
          <MinimalIcon name="palette" :size="13" />
        </button>
        <button
          v-if="!widget.isInbox"
          class="icon-btn"
          type="button"
          title="盒内排序"
          @click.stop="sortMenuOpen = !sortMenuOpen; wsMoveMenuOpen = false"
        >
          ⇅
        </button>
        <div v-if="sortMenuOpen" class="sort-popover" @click.stop>
          <button type="button" @click="emit('sortBox', widget.id, 'name'); sortMenuOpen = false">按名称</button>
          <button type="button" @click="emit('sortBox', widget.id, 'freq'); sortMenuOpen = false">按频率</button>
          <button type="button" @click="emit('sortBox', widget.id, 'recent'); sortMenuOpen = false">按最近</button>
        </div>
        <button
          v-if="!widget.isInbox"
          class="icon-btn"
          :class="{ active: widget.locked }"
          type="button"
          :title="widget.locked ? '解锁分类盒' : '开启隐私遮罩锁'"
          @click.stop="emit('toggleLock', widget.id)"
        >
          <MinimalIcon :name="widget.locked ? 'lock' : 'unlock'" :size="13" />
        </button>
        <button
          class="icon-btn"
          :class="{ active: widget.autoRollup }"
          type="button"
          :title="widget.autoRollup ? '关闭自动卷帘' : '开启自动卷帘（移开自动收起，悬停展开）'"
          @click.stop="emit('toggleAutoRollup', widget.id)"
        >
          ⇕
        </button>
        <button
          class="icon-btn"
          type="button"
          :title="viewMode === 'grid' ? '切换列表视图' : viewMode === 'list' ? (isStellarMode ? '切换星轨环绕视图' : '切换网格视图') : '切换网格视图'"
          @click.stop="emit('toggleViewMode', widget.id)"
        >
          {{ viewMode === 'grid' ? '☰' : viewMode === 'list' ? (isStellarMode ? '✦' : '⊞') : '⊞' }}
        </button>
        <button
          class="icon-btn"
          type="button"
          :title="widget.collapsed ? '展开' : '折叠'"
          @click.stop="emit('toggleCollapse', widget.id)"
        >
          {{ widget.collapsed ? '▾' : '▴' }}
        </button>
        <button
          v-if="!widget.isInbox"
          class="icon-btn danger"
          type="button"
          title="删除分类盒（图标自动回流收件箱，不删原文件）"
          @click.stop="emit('deleteBox', widget.id)"
        >
          ✕
        </button>
      </div>
    </header>

    <div v-if="bodyVisible && widget.locked" class="privacy-mask" @click.stop="emit('toggleLock', widget.id)">
      <span class="privacy-icon">🔒</span>
      <span class="privacy-text">已开启隐私保护 · 点击解锁 ({{ displayItems.length }} 项)</span>
    </div>

    <div v-else-if="bodyVisible" class="box-body" :class="viewMode">
      <div v-if="viewMode === 'orbit'" class="orbit-stage">
        <svg class="orbit-svg" viewBox="0 0 100 100" preserveAspectRatio="none">
          <circle cx="50" cy="50" r="28" fill="none" stroke="rgba(138, 180, 255, 0.24)" stroke-width="0.45" stroke-dasharray="1.8 2" />
          <circle v-if="displayItems.length > 6" cx="50" cy="50" r="42" fill="none" stroke="rgba(232, 201, 138, 0.2)" stroke-width="0.4" stroke-dasharray="1.5 2.4" />
        </svg>
        <div class="orbit-core">
          <span class="orbit-core-title">{{ orbitHoveredName || widget.title }}</span>
        </div>
        <button
          v-for="node in orbitNodes"
          :key="node.item.path"
          type="button"
          class="orbit-sat"
          :class="{ 'is-launching': launchingPath === node.item.path }"
          :style="{ left: `${node.x}%`, top: `${node.y}%` }"
          :title="`${node.item.alias || node.item.name}\n${node.item.path}`"
          @mouseenter="orbitHoveredName = node.item.alias || node.item.name"
          @mouseleave="orbitHoveredName = ''"
          @click.stop="onItemClick($event, node.item)"
          @dblclick.stop="triggerItemLaunch(node.item.path, false)"
          @contextmenu.prevent.stop="openContextMenu($event, node.item)"
        >
          <img v-if="node.item.iconDataUrl" class="orbit-sat-img" :src="node.item.iconDataUrl" :alt="node.item.name" />
          <span v-else class="orbit-sat-glyph">{{ glyphFor(node.item) }}</span>
        </button>
        <button
          v-if="displayItems.length > 12"
          type="button"
          class="orbit-more-pill"
          @click.stop="emit('toggleViewMode', widget.id)"
        >
          +{{ displayItems.length - 12 }} 星团
        </button>
      </div>
      <template v-else>
      <div v-if="displayItems.length === 0" class="empty-hint">
        {{ widget.mappedFolderPath ? (loadingMapped ? '正在读取目录…' : '该文件夹为空') : widget.isInbox ? '拖入此处移回星尘收件箱' : '拖拽图标到此处进行收纳' }}
      </div>
      <button
        v-for="item in displayItems"
        :key="item.path"
        class="desktop-item"
        :class="{
          'is-selected': isSelected(item.path),
          'is-reorder-target':
            pointerDragState.active &&
            pointerDragState.sourceWidgetId === widget.id &&
            pointerDragState.hoveredItemPath === item.path &&
            !widget.isInbox,
          'is-launching': launchingPath === item.path,
        }"
        :data-drop-item="item.path"
        type="button"
        :title="`${item.alias || item.name}\n${item.path}`"
        @mousedown="onItemMouseDown($event, item)"
        @click.stop="onItemClick($event, item)"
        @dblclick.stop="triggerItemLaunch(item.path, false)"
        @keydown.enter.prevent="triggerItemLaunch(item.path, false)"
        @contextmenu="openContextMenu($event, item)"
      >
        <span v-if="isNewItem(item.path)" class="new-badge" title="新发现图标">NEW</span>
        <span
          v-if="item.isDir"
          class="stack-peek-btn"
          title="气泡预览文件夹内容"
          @mousedown.stop.prevent
          @click.stop="openFolderStack($event, item.targetPath || item.path, item.alias || item.name)"
        >
          ▾
        </span>
        <img
          v-if="item.iconDataUrl"
          class="native-icon"
          :src="item.iconDataUrl"
          :alt="item.alias || item.name"
          loading="lazy"
          draggable="false"
        />
        <span v-else class="fallback-glyph">{{ glyphFor(item) }}</span>
        <span class="item-name">{{ item.alias || item.name }}</span>
        <span
          v-if="isStellarMode && topFrequentPaths?.has(item.path)"
          class="top-star-dot"
          title="高频一等星"
        />
      </button>
      </template>
    </div>

    <Teleport to="body">
      <div
        v-if="contextItem"
        class="stellar-context-menu"
        :style="{ left: `${contextItem.x}px`, top: `${contextItem.y}px` }"
        @mousedown.stop
        @click.stop
      >
        <button type="button" @click="emit('launch', contextItem.item.path, false); closeContextMenu()">
          打开
        </button>
        <button
          v-if="canRunAsAdmin(contextItem.item)"
          type="button"
          @click="emit('launch', contextItem.item.path, true); closeContextMenu()"
        >
          以管理员身份运行
        </button>
        <button
          v-if="contextItem.item.isDir"
          type="button"
          @click="openFolderStack($event, contextItem.item.targetPath || contextItem.item.path, contextItem.item.alias || contextItem.item.name); closeContextMenu()"
        >
          气泡预览文件夹
        </button>
        <button
          v-if="!isHttpUrl(contextItem.item.path)"
          type="button"
          @click="tauriBridge.copyFilesToClipboard([contextItem.item.path]); closeContextMenu()"
        >
          复制文件
        </button>
        <button
          v-if="!isHttpUrl(contextItem.item.path)"
          type="button"
          @click="emit('reveal', contextItem.item.path); closeContextMenu()"
        >
          打开文件所在位置
        </button>
        <button type="button" @click="emit('togglePin', contextItem.item.path); closeContextMenu()">
          {{ isPinned(contextItem.item.path) ? '取消星轨固定' : '固定到高频星轨' }}
        </button>
        <div
          class="submenu-wrap"
          @mouseenter="openMoveSubmenu"
          @mouseleave="scheduleCloseMoveSubmenu"
        >
          <button type="button" @click.stop="togglePinMoveSubmenu">
            移动到分类盒 ▸
          </button>
          <div
            v-if="moveSubmenuOpen && allBoxes"
            class="submenu-list"
            :class="{ 'flip-left': contextItem.flipLeft, 'flip-up': contextItem.flipUp }"
            @mouseenter="openMoveSubmenu"
            @mouseleave="scheduleCloseMoveSubmenu"
          >
            <button
              v-for="b in allBoxes.filter((x) => x.id !== widget.id)"
              :key="b.id"
              type="button"
              @click="emit('moveItems', [contextItem.item.path], b.id); closeContextMenu()"
            >
              {{ b.label }}
            </button>
          </div>
        </div>
        <button
          v-if="contextItem.item.path === 'shell:RecycleBinFolder'"
          class="danger-item"
          type="button"
          @click="tauriBridge.emptyRecycleBin(); closeContextMenu()"
        >
          清空回收站…
        </button>
        <button
          v-if="contextItem.item.source === 'external_ref'"
          type="button"
          @click="emit('editExternal', contextItem.item); closeContextMenu()"
        >
          编辑入口…
        </button>
        <button type="button" @click="emit('changeIcon', contextItem.item.path); closeContextMenu()">
          更换图标…
        </button>
        <button
          v-if="contextItem.item.iconDataUrl"
          type="button"
          @click="emit('resetIcon', contextItem.item.path); closeContextMenu()"
        >
          恢复默认图标
        </button>
        <button type="button" @click="emit('editAlias', contextItem.item); closeContextMenu()">
          设置显示别名
        </button>
        <button
          v-if="!widget.isInbox"
          type="button"
          @click="emit('returnToInbox', contextItem.item.path); closeContextMenu()"
        >
          移回星尘收件箱
        </button>

        <div class="menu-divider" />

        <button
          v-if="contextItem.item.path === 'shell:RecycleBinFolder'"
          class="danger-item"
          type="button"
          @click="tauriBridge.emptyRecycleBin(); closeContextMenu()"
        >
          清空回收站…
        </button>
        <button
          v-if="contextItem.item.source === 'external_ref'"
          class="danger-item"
          type="button"
          @click="emit('removeExternal', contextItem.item.path); closeContextMenu()"
        >
          移除外部快捷入口
        </button>
        <template v-else>
          <button
            type="button"
            @click="emit('hideItem', contextItem.item.path); closeContextMenu()"
          >
            从工作台隐藏（不动原文件）
          </button>
          <button
            class="danger-item"
            type="button"
            @click="emit('requestRecycle', contextItem.item); closeContextMenu()"
          >
            移入 Windows 回收站…
          </button>
        </template>
      </div>
    </Teleport>

    <Teleport to="body">
      <div
        v-if="stackPopover"
        class="folder-stack-mask"
        @mousedown.self="stackPopover = null"
        @click.self="stackPopover = null"
        @keydown.esc="stackPopover = null"
      >
        <div
          class="folder-stack-popover"
          :style="{ left: `${stackPopover.x}px`, top: `${stackPopover.y}px` }"
          @click.stop
        >
          <header class="stack-pop-head">
            <div class="stack-pop-title">
              <button
                v-if="stackPopover.history.length > 0"
                type="button"
                class="stack-back-btn"
                @click="navigateStackBack"
              >
                ←
              </button>
              <span>📁 {{ stackPopover.name }}</span>
              <span v-if="!stackPopover.loading" class="stack-count">{{ stackPopover.entries.length }}</span>
            </div>
            <div class="stack-pop-actions">
              <button
                type="button"
                class="stack-open-btn"
                @click="emit('launch', stackPopover.path, false); stackPopover = null"
              >
                打开目录
              </button>
              <button type="button" class="stack-close-btn" @click="stackPopover = null">✕</button>
            </div>
          </header>
          <div v-if="stackPopover.entries.length > 12" class="stack-filter-row">
            <input
              v-model="stackPopover.filter"
              type="text"
              class="stack-filter-input"
              placeholder="筛选文件夹内项目…"
            />
          </div>
          <div v-if="stackPopover.loading" class="stack-pop-empty">正在读取…</div>
          <div v-else-if="stackPopover.error" class="stack-pop-empty">{{ stackPopover.error }}</div>
          <div v-else-if="filteredStackEntries.length === 0" class="stack-pop-empty">
            {{ stackPopover.entries.length === 0 ? '空文件夹' : '无匹配项目' }}
          </div>
          <div v-else-if="isStellarMode && stackPopover.entries.length <= 8 && !stackPopover.filter.trim()" class="folder-orbit-stage">
            <svg class="orbit-svg" viewBox="0 0 100 100" preserveAspectRatio="none">
              <circle cx="50" cy="50" r="35" fill="none" stroke="rgba(138, 180, 255, 0.28)" stroke-width="0.5" stroke-dasharray="1.8 2" />
              <line
                v-for="n in folderOrbitNodes"
                :key="n.sub.path"
                x1="50"
                y1="50"
                :x2="n.x"
                :y2="n.y"
                stroke="rgba(138, 180, 255, 0.18)"
                stroke-width="0.4"
              />
            </svg>
            <div class="orbit-core folder-core">
              <span>{{ stackPopover.name }}</span>
            </div>
            <button
              v-for="n in folderOrbitNodes"
              :key="n.sub.path"
              type="button"
              class="orbit-sat folder-sat"
              :style="{ left: `${n.x}%`, top: `${n.y}%` }"
              :title="n.sub.name"
              @click="n.sub.isDir ? openFolderStack($event, n.sub.targetPath || n.sub.path, n.sub.name, true) : (emit('launch', n.sub.path, false), stackPopover = null)"
            >
              <img v-if="n.sub.iconDataUrl" class="orbit-sat-img" :src="n.sub.iconDataUrl" :alt="n.sub.name" />
              <span v-else class="orbit-sat-glyph">{{ n.sub.isDir ? '📁' : '📄' }}</span>
              <span class="folder-sat-label">{{ n.sub.name }}</span>
            </button>
          </div>
          <div v-else class="stack-pop-scroll">
            <div class="stack-pop-grid">
              <button
                v-for="sub in filteredStackEntries"
                :key="sub.path"
                type="button"
                class="stack-pop-item"
                :title="sub.name"
                @click="sub.isDir ? openFolderStack($event, sub.targetPath || sub.path, sub.name, true) : (emit('launch', sub.path, false), (stackPopover = null))"
              >
                <img
                  v-if="stackPopover.icons[sub.path]"
                  class="stack-pop-icon"
                  :src="stackPopover.icons[sub.path]"
                  :alt="sub.name"
                />
                <span v-else class="stack-pop-glyph">{{ sub.isDir ? '📁' : '📄' }}</span>
                <span class="stack-pop-name">{{ sub.name }}</span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </Teleport>

    <div
      v-if="bodyVisible"
      class="resize-handle"
      title="拖拽调整分类盒大小"
      @mousedown.stop.prevent="emit('startResize', widget.id, $event)"
    />
  </section>
</template>

<style scoped>
.icon-box {
  position: relative;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow), var(--sw-specular);
  overflow: hidden;
  transition: border-color 140ms ease, background-color 140ms ease;
}

.icon-box::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  padding: 1px;
  pointer-events: none;
  opacity: 0;
  background: radial-gradient(
    220px circle at var(--star-mx, 50%) var(--star-my, 50%),
    rgba(168, 212, 255, 0.72),
    transparent 60%
  );
  -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
  -webkit-mask-composite: xor;
  mask-composite: exclude;
  transition: opacity 200ms ease;
  z-index: 2;
}

.icon-box::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  pointer-events: none;
  opacity: 0;
  background: radial-gradient(
    260px circle at var(--star-mx, 50%) var(--star-my, 50%),
    rgba(138, 180, 255, 0.08),
    transparent 65%
  );
  transition: opacity 220ms ease;
  z-index: 0;
}

.icon-box:hover::before,
.icon-box:hover::after {
  opacity: 1;
}

.icon-tile.is-launching {
  position: relative;
}

.icon-tile.is-launching::after {
  content: '';
  position: absolute;
  inset: 4px;
  border-radius: 12px;
  border: 1.5px solid var(--sw-accent);
  pointer-events: none;
  animation: starlight-ripple 340ms ease-out forwards;
}

@keyframes starlight-ripple {
  0% {
    opacity: 0.9;
    transform: scale(0.86);
  }
  100% {
    opacity: 0;
    transform: scale(1.22);
  }
}

.icon-box.is-collapsed {
  height: 44px;
}

.icon-box.is-curtain-hovered {
  z-index: 45;
  background: var(--sw-surface-elevated);
  border-color: var(--sw-border-strong);
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
}

.icon-box.is-drag-over {
  border-color: var(--sw-accent);
  background: var(--sw-surface-elevated);
  box-shadow: 0 0 0 2px rgba(138, 180, 255, 0.25), var(--sw-shadow);
}

.box-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 42px;
  padding: 9px 14px;
  cursor: grab;
}

.box-header:active {
  cursor: grabbing;
}

.box-title-group {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  flex: 1;
}

.box-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--sw-accent);
  box-shadow: 0 0 8px var(--sw-accent);
  flex-shrink: 0;
  cursor: pointer;
}

.box-badge-trigger {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  padding: 0;
  border: none;
  border-radius: 6px;
  background: transparent;
  cursor: pointer;
  flex-shrink: 0;
}

.box-badge-trigger:hover {
  background: var(--sw-surface-hover);
}

.appearance-popover {
  position: fixed;
  z-index: 9500;
  width: 232px;
  padding: 10px 12px;
  border-radius: 12px;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  box-shadow: 0 12px 28px rgba(0, 0, 0, 0.38);
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.ap-section {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.ap-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.ap-label {
  font-size: 11px;
  color: var(--sw-text-muted);
}

.ap-val {
  font-size: 11px;
  color: var(--sw-accent);
  font-weight: 600;
}

.ap-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
}

.ap-icon-btn {
  width: 24px;
  height: 24px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  color: var(--sw-menu-text);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  padding: 0;
}

.ap-icon-btn.active {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
}

.ap-dot-mini {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--sw-accent);
}

.ap-slider-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ap-slider-row input[type='range'] {
  flex: 1;
  accent-color: var(--sw-accent);
}

.ap-reset-btn {
  font-size: 11px;
  padding: 2px 7px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  color: var(--sw-menu-text);
  cursor: pointer;
}

.ap-title-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--sw-hairline);
}

.ap-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--sw-menu-text);
}

.ap-close-btn {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  font-size: 15px;
  line-height: 1;
  cursor: pointer;
  padding: 0 3px;
}

.ap-presets {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.ap-preset-pill {
  font-size: 10.5px;
  padding: 2px 7px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  color: var(--sw-menu-text);
  cursor: pointer;
}

.ap-preset-pill.active {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
  font-weight: 600;
}

.color-swatch {
  width: 13px;
  height: 13px;
  border-radius: 50%;
  border: 2px solid transparent;
  padding: 0;
  cursor: pointer;
}

.color-swatch.active {
  border-color: var(--sw-menu-text);
  box-shadow: 0 0 0 1px var(--sw-accent);
}

.box-dot.inbox {
  background: #ffd479;
}

.box-title {
  margin: 0;
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: -0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.title-input {
  width: 140px;
  padding: 2px 6px;
  font-size: 12px;
  border-radius: 6px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-input-bg);
  outline: none;
}

.box-count {
  padding: 1px 7px;
  font-size: 11px;
  border-radius: 999px;
  background: rgba(180, 206, 255, 0.12);
  color: var(--sw-text-muted);
}

.mapped-badge {
  padding: 1px 6px;
  font-size: 10px;
  border-radius: 999px;
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
  border: 1px solid var(--sw-border);
}

.stack-peek-btn {
  position: absolute;
  top: 3px;
  right: 3px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: var(--sw-surface-elevated);
  border: 1px solid var(--sw-border);
  color: var(--sw-text);
  font-size: 10px;
  display: grid;
  place-items: center;
  opacity: 0;
  transition: opacity 120ms ease;
}

.desktop-item:hover .stack-peek-btn {
  opacity: 1;
}

.folder-stack-mask {
  position: fixed;
  inset: 0;
  z-index: 210;
  background: rgba(3, 5, 14, 0.25);
}

.folder-stack-popover {
  position: fixed;
  width: min(400px, 90vw);
  max-height: 360px;
  display: flex;
  flex-direction: column;
  background: var(--sw-menu-bg);
  border: 1px solid var(--sw-border-strong);
  border-radius: 14px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  overflow: hidden;
  color: var(--sw-menu-text);
}

.stack-pop-head {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 12px;
  border-bottom: 1px solid var(--sw-hairline);
  font-size: 12px;
  font-weight: 600;
}

.stack-filter-row {
  flex-shrink: 0;
  padding: 6px 10px;
  border-bottom: 1px solid var(--sw-hairline);
}

.stack-filter-input {
  width: 100%;
  padding: 4px 8px;
  border-radius: 7px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-input-bg);
  color: var(--sw-text);
  font-size: 11.5px;
  outline: none;
  box-sizing: border-box;
}

.stack-filter-input:focus {
  border-color: var(--sw-accent);
}

.stack-pop-title {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex: 1;
}

.stack-pop-title > span:first-of-type {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.stack-count {
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 10px;
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
  flex-shrink: 0;
}

.stack-pop-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.stack-back-btn,
.stack-open-btn,
.stack-close-btn {
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-menu-text);
  border-radius: 6px;
  font-size: 11px;
  padding: 2px 7px;
  cursor: pointer;
}

.stack-pop-empty {
  padding: 24px 12px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.stack-pop-scroll {
  flex: 1;
  min-height: 0;
  max-height: 296px;
  overflow-y: auto;
  padding: 10px;
}

.stack-pop-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  grid-auto-rows: max-content;
  gap: 10px 6px;
}

.stack-pop-item {
  min-width: 0;
  min-height: 76px;
  height: auto;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-start;
  gap: 5px;
  padding: 7px 4px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-menu-text);
  cursor: pointer;
}

.stack-pop-item:hover {
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
}

.stack-pop-icon {
  width: 30px;
  height: 30px;
  object-fit: contain;
  flex-shrink: 0;
}

.stack-pop-glyph {
  font-size: 22px;
  line-height: 30px;
  flex-shrink: 0;
}

.stack-pop-name {
  width: 100%;
  min-height: 28px;
  font-size: 10.5px;
  line-height: 1.3;
  color: var(--sw-menu-text);
  text-align: center;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  word-break: break-all;
}

.box-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  cursor: default;
  opacity: 0;
  transition: opacity 160ms ease;
}

.icon-box:hover .box-actions,
.box-actions:focus-within {
  opacity: 1;
}

.mini-action-btn {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  cursor: pointer;
}

.mini-action-btn:hover {
  border-color: var(--sw-accent);
}

.icon-btn {
  width: 24px;
  height: 24px;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
  font-size: 13px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.icon-btn:hover,
.icon-btn.active {
  background: var(--sw-surface-hover);
  color: var(--sw-starlight);
}

.icon-btn.danger:hover {
  color: var(--sw-danger);
}

.sort-popover {
  position: absolute;
  top: 38px;
  right: 48px;
  z-index: 65;
  display: flex;
  flex-direction: column;
  padding: 4px;
  border-radius: 10px;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
}

.sort-popover button {
  padding: 5px 10px;
  font-size: 11.5px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--sw-menu-text);
  text-align: left;
  cursor: pointer;
}

.sort-popover button:hover {
  background: var(--sw-accent-soft);
}

.privacy-mask {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 18px;
  cursor: pointer;
  color: var(--sw-text-muted);
  background: var(--sw-panel-inset);
}

.privacy-icon {
  font-size: 24px;
}

.privacy-text {
  font-size: 12px;
}

.box-body {
  flex: 1;
  padding: 12px 14px;
  overflow-y: auto;
}

.box-body.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(var(--sw-cell-min, 88px), 1fr));
  grid-auto-rows: max-content;
  gap: 10px 8px;
}

.box-body.list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.empty-hint {
  grid-column: 1 / -1;
  padding: 24px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.desktop-item {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 8px 6px;
  border: 1px solid transparent;
  border-radius: var(--sw-radius-sm);
  background: transparent;
  cursor: pointer;
  text-align: center;
  outline: none;
  transition: transform 160ms var(--sw-ease), background-color 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
}

.desktop-item:active {
  transform: scale(0.97);
}

.box-body.list .desktop-item {
  flex-direction: row;
  justify-content: flex-start;
  padding: 6px 8px;
  gap: 10px;
  text-align: left;
}

.desktop-item:hover {
  transform: translateY(-2px);
  background: rgba(180, 206, 255, 0.14);
  border-color: rgba(180, 206, 255, 0.28);
}

.desktop-item.is-selected {
  background: rgba(138, 180, 255, 0.24);
  border-color: rgba(180, 206, 255, 0.65);
}

.desktop-item.is-reorder-target {
  border-left: 3px solid var(--sw-accent);
}

.new-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  padding: 0 4px;
  font-size: 9px;
  font-weight: 700;
  border-radius: 999px;
  background: rgba(255, 212, 121, 0.92);
  color: #101628;
}

.native-icon {
  width: var(--sw-icon-px, 48px);
  height: var(--sw-icon-px, 48px);
  object-fit: contain;
  pointer-events: none;
  filter: drop-shadow(0 2px 6px rgba(0, 0, 0, 0.45));
}

.box-body.list .native-icon {
  width: 24px;
  height: 24px;
  flex-shrink: 0;
}

.fallback-glyph {
  width: var(--sw-icon-px, 48px);
  height: var(--sw-icon-px, 48px);
  display: grid;
  place-items: center;
  font-size: 26px;
  color: var(--sw-starlight);
  pointer-events: none;
  filter: drop-shadow(0 2px 5px rgba(0, 0, 0, 0.4));
}

.box-body.list .fallback-glyph {
  width: 24px;
  height: 24px;
  font-size: 15px;
  flex-shrink: 0;
}

.item-name {
  width: 100%;
  font-size: 12px;
  line-height: 1.3;
  color: var(--sw-text);
  text-shadow: var(--sw-label-shadow);
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  word-break: break-word;
}

.box-body.list .item-name {
  -webkit-line-clamp: 1;
}

.stellar-context-menu {
  position: fixed;
  z-index: 220;
  min-width: 196px;
  padding: 5px;
  display: flex;
  flex-direction: column;
  background: var(--sw-menu-bg);
  border: 1px solid var(--sw-border-strong);
  border-radius: 12px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  color: var(--sw-menu-text);
  font-size: 12.5px;
}

.stellar-context-menu button {
  width: 100%;
  padding: 7px 10px;
  border: none;
  border-radius: 7px;
  background: transparent;
  color: var(--sw-menu-text);
  font-weight: 500;
  text-align: left;
  cursor: pointer;
}

.stellar-context-menu button:hover {
  background: var(--sw-accent-soft);
}

.stellar-context-menu button.danger-item {
  color: var(--sw-danger);
}

.menu-divider {
  height: 1px;
  margin: 4px 6px;
  background: var(--sw-hairline);
}

.submenu-wrap {
  position: relative;
}

.submenu-list {
  position: absolute;
  left: 100%;
  top: -4px;
  min-width: 176px;
  max-height: 220px;
  overflow-y: auto;
  padding: 5px;
  display: flex;
  flex-direction: column;
  background: var(--sw-menu-bg);
  color: var(--sw-menu-text);
  border: 1px solid var(--sw-border-strong);
  border-radius: 12px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
}

.submenu-list::before {
  content: '';
  position: absolute;
  top: 0;
  bottom: 0;
  left: -10px;
  width: 10px;
}

.submenu-list.flip-left {
  left: auto;
  right: 100%;
}

.submenu-list.flip-left::before {
  left: auto;
  right: -10px;
}

.submenu-list.flip-up {
  top: auto;
  bottom: -4px;
}

.resize-handle {
  position: absolute;
  right: 0;
  bottom: 0;
  width: 22px;
  height: 22px;
  cursor: nwse-resize;
  display: flex;
  align-items: flex-end;
  justify-content: flex-end;
  padding: 6px;
}

.resize-handle::after {
  content: '';
  width: 8px;
  height: 8px;
  border-right: 2px solid rgba(180, 206, 255, 0.4);
  border-bottom: 2px solid rgba(180, 206, 255, 0.4);
  border-bottom-right-radius: 3px;
  opacity: 0;
  transition: opacity 160ms ease, border-color 120ms ease;
}

.icon-box:hover .resize-handle::after {
  opacity: 0.65;
}

.icon-tile:active {
  transform: scale(0.96);
}

.resize-handle:hover::after {
  border-color: var(--sw-accent);
}

.top-star-dot {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: #e8c98a;
  box-shadow: 0 0 6px rgba(232, 201, 138, 0.9);
  margin-top: 2px;
  flex-shrink: 0;
}

.orbit-stage,
.folder-orbit-stage {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 210px;
}

.folder-orbit-stage {
  min-height: 250px;
}

.orbit-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.orbit-core {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  max-width: 96px;
  padding: 6px 10px;
  border-radius: 999px;
  background: radial-gradient(circle, rgba(138, 180, 255, 0.22), rgba(14, 22, 42, 0.72));
  border: 1px solid rgba(232, 201, 138, 0.45);
  box-shadow: 0 0 16px rgba(138, 180, 255, 0.25);
  text-align: center;
  pointer-events: none;
}

.orbit-core-title,
.folder-core span {
  display: block;
  font-size: 11px;
  font-weight: 600;
  color: var(--sw-text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.orbit-sat {
  position: absolute;
  transform: translate(-50%, -50%);
  width: 34px;
  height: 34px;
  border-radius: 10px;
  border: 1px solid rgba(138, 180, 255, 0.28);
  background: var(--sw-surface-elevated);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: transform 150ms ease, border-color 150ms ease, box-shadow 150ms ease;
}

.orbit-sat:hover {
  transform: translate(-50%, -50%) scale(1.16);
  border-color: #e8c98a;
  box-shadow: 0 0 12px rgba(138, 180, 255, 0.35);
  z-index: 4;
}

.orbit-sat-img {
  width: 22px;
  height: 22px;
  object-fit: contain;
}

.orbit-sat-glyph {
  font-size: 16px;
}

.orbit-more-pill {
  position: absolute;
  right: 8px;
  bottom: 8px;
  padding: 2px 8px;
  border-radius: 999px;
  font-size: 11px;
  border: 1px solid rgba(232, 201, 138, 0.45);
  background: var(--sw-surface-elevated);
  color: #e8c98a;
  cursor: pointer;
}

.folder-sat-label {
  position: absolute;
  top: 36px;
  left: 50%;
  transform: translateX(-50%);
  max-width: 72px;
  font-size: 10px;
  color: var(--sw-text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  pointer-events: none;
}
</style>
