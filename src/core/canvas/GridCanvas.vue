<script setup lang="ts">
import { computed, onUnmounted, ref } from 'vue';
import { pointerDragState } from '@/core/canvas/usePointerItemDrag';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';
import WidgetErrorBoundary from '@/core/plugin-host/WidgetErrorBoundary.vue';
import IconBoxWidget, { type BoxTargetOption } from '@/widgets/icon-box/IconBoxWidget.vue';
import StickyNotesWidget from '@/widgets/sticky-notes/StickyNotesWidget.vue';
import PomodoroWidget from '@/widgets/pomodoro/PomodoroWidget.vue';
import SysMonitorWidget from '@/widgets/sys-monitor/SysMonitorWidget.vue';
import ClipboardWidget from '@/widgets/clipboard/ClipboardWidget.vue';
import DailyPulseWidget from '@/widgets/daily-pulse/DailyPulseWidget.vue';
import RecentRadarWidget from '@/widgets/recent-radar/RecentRadarWidget.vue';
import CalendarWidget from '@/widgets/calendar/CalendarWidget.vue';
import WindowManagerWidget from '@/widgets/window-ctrl/WindowManagerWidget.vue';
import DropShelfWidget from '@/widgets/drop-shelf/DropShelfWidget.vue';
import ScriptDeckWidget from '@/widgets/script-deck/ScriptDeckWidget.vue';
import PortProcessWidget from '@/widgets/port-process/PortProcessWidget.vue';
import MediaControlWidget from '@/widgets/media-control/MediaControlWidget.vue';
import ExternalPluginWidget from '@/widgets/external-plugin/ExternalPluginWidget.vue';
import { clampWidgetBounds } from './layoutMath';

const props = defineProps<{
  widgets: GridWidgetPlacement[];
  itemsByWidget: Record<string, DesktopItem[]>;
  newPaths?: Set<string>;
  selectedPaths?: Set<string>;
  pinnedPaths?: string[];
  allBoxes?: BoxTargetOption[];
  otherWorkspaces?: Array<{ id: string; name: string }>;
  searchActive?: boolean;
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
  setBoxColor: [widgetId: string, color: string];
  setBoxAppearance: [
    widgetId: string,
    patch: { accentColor?: string; boxIcon?: string; customOpacity?: number | null },
  ];
  editAlias: [item: DesktopItem];
  togglePin: [path: string];
  returnToInbox: [itemPath: string];
  changeIcon: [path: string];
  resetIcon: [path: string];
  editExternal: [item: DesktopItem];
  aiCategorizeInbox: [];
  hideItem: [itemPath: string];
  requestRecycle: [item: DesktopItem];
  removeExternal: [itemPath: string];
  moveWidget: [widgetId: string, col: number, row: number];
  resizeWidget: [widgetId: string, w: number, h: number];
  dblclickEmpty: [];
}>();

const canvasRef = ref<HTMLElement | null>(null);
const dragState = ref<{
  active: boolean;
  mode: 'move' | 'resize';
  widgetId: string;
  startX: number;
  startY: number;
  origCol: number;
  origRow: number;
  origW: number;
  origH: number;
  previewCol: number;
  previewRow: number;
  previewW: number;
  previewH: number;
} | null>(null);

const sameWorkspaceBoxes = computed<BoxTargetOption[]>(() =>
  props.widgets
    .filter((w) => w.pluginId === 'com.stellar.icon-box' && !w.isInbox)
    .map((w) => ({ id: w.id, label: w.title })),
);

const activeTabByGroup = ref<Record<string, string>>({});

function isGroupHiddenMember(widget: GridWidgetPlacement): boolean {
  if (!widget.tabGroupId) return false;
  const members = visibleWidgets.value.filter((w) => w.tabGroupId === widget.tabGroupId);
  if (members.length <= 1) return false;
  const activeId = activeTabByGroup.value[widget.tabGroupId] ?? members[0].id;
  return widget.id !== activeId;
}

function getGroupMembers(widget: GridWidgetPlacement): GridWidgetPlacement[] {
  if (!widget.tabGroupId) return [];
  return visibleWidgets.value.filter((w) => w.tabGroupId === widget.tabGroupId);
}

function switchGroupTab(groupId: string, widgetId: string): void {
  activeTabByGroup.value = { ...activeTabByGroup.value, [groupId]: widgetId };
}

const visibleWidgets = computed(() =>
  props.widgets.filter((w) => {
    if (!w.isInbox) return true;
    const count = props.itemsByWidget[w.id]?.length ?? 0;
    return count > 0 || Boolean(props.searchActive) || pointerDragState.active;
  }),
);

const ghostStyle = computed(() => {
  if (!dragState.value || !dragState.value.active) return null;
  const d = dragState.value;
  return {
    gridColumn: `${d.previewCol} / span ${d.previewW}`,
    gridRow: `${d.previewRow} / span ${d.previewH}`,
  };
});

function cellStyle(widget: GridWidgetPlacement): Record<string, string> {
  const rowSpan = widget.collapsed ? 1 : widget.h;
  return {
    gridColumn: `${widget.col} / span ${widget.w}`,
    gridRow: `${widget.row} / span ${rowSpan}`,
  };
}

function stepSizes(): { colStep: number; rowStep: number } {
  const width = canvasRef.value?.clientWidth ?? 1140;
  const innerWidth = Math.max(240, width - 36);
  return {
    colStep: innerWidth / 12,
    rowStep: 72,
  };
}

function beginDrag(mode: 'move' | 'resize', widgetId: string, event: MouseEvent): void {
  const widget = props.widgets.find((w) => w.id === widgetId);
  if (!widget) return;

  dragState.value = {
    active: false,
    mode,
    widgetId,
    startX: event.clientX,
    startY: event.clientY,
    origCol: widget.col,
    origRow: widget.row,
    origW: widget.w,
    origH: widget.h,
    previewCol: widget.col,
    previewRow: widget.row,
    previewW: widget.w,
    previewH: widget.h,
  };

  window.addEventListener('mousemove', onMouseMove);
  window.addEventListener('mouseup', onMouseUp);
}

function onMouseMove(e: MouseEvent): void {
  if (!dragState.value) return;
  const d = dragState.value;
  if (!d.active) {
    if (Math.hypot(e.clientX - d.startX, e.clientY - d.startY) <= 6) {
      return;
    }
    d.active = true;
  }
  const { colStep, rowStep } = stepSizes();
  const deltaCols = Math.round((e.clientX - d.startX) / colStep);
  const deltaRows = Math.round((e.clientY - d.startY) / rowStep);

  if (d.mode === 'move') {
    const clamped = clampWidgetBounds({
      id: d.widgetId,
      pluginId: 'com.stellar.icon-box',
      title: '',
      col: d.origCol + deltaCols,
      row: d.origRow + deltaRows,
      w: d.origW,
      h: d.origH,
      itemPaths: [],
    });
    d.previewCol = clamped.col;
    d.previewRow = clamped.row;
  } else {
    const clamped = clampWidgetBounds({
      id: d.widgetId,
      pluginId: 'com.stellar.icon-box',
      title: '',
      col: d.origCol,
      row: d.origRow,
      w: d.origW + deltaCols,
      h: d.origH + deltaRows,
      itemPaths: [],
    });
    d.previewW = clamped.w;
    d.previewH = clamped.h;
  }
}

function onMouseUp(): void {
  window.removeEventListener('mousemove', onMouseMove);
  window.removeEventListener('mouseup', onMouseUp);

  if (!dragState.value) return;
  const d = dragState.value;
  dragState.value = null;

  if (!d.active) return;
  if (d.mode === 'move' && (d.previewCol !== d.origCol || d.previewRow !== d.origRow)) {
    emit('moveWidget', d.widgetId, d.previewCol, d.previewRow);
  } else if (d.mode === 'resize' && (d.previewW !== d.origW || d.previewH !== d.origH)) {
    emit('resizeWidget', d.widgetId, d.previewW, d.previewH);
  }
}

onUnmounted(() => {
  window.removeEventListener('mousemove', onMouseMove);
  window.removeEventListener('mouseup', onMouseUp);
});
</script>

<template>
  <div ref="canvasRef" class="grid-canvas" @dblclick.self="emit('dblclickEmpty')">
    <div v-if="ghostStyle" class="grid-ghost" :style="ghostStyle" />
    <template
      v-for="widget in visibleWidgets"
      :key="widget.id"
    >
      <div
        v-if="!isGroupHiddenMember(widget)"
        class="grid-cell"
        :style="cellStyle(widget)"
      >
        <div v-if="widget.tabGroupId && getGroupMembers(widget).length > 1" class="tab-group-bar">
          <button
            v-for="member in getGroupMembers(widget)"
            :key="member.id"
            type="button"
            class="tab-group-pill"
            :class="{ active: member.id === widget.id }"
            @click.stop="switchGroupTab(widget.tabGroupId!, member.id)"
          >
            {{ member.title }}
          </button>
        </div>
      <WidgetErrorBoundary :widget-title="widget.title">
        <IconBoxWidget
          v-if="widget.pluginId === 'com.stellar.icon-box'"
          :widget="widget"
          :items="itemsByWidget[widget.id] ?? []"
          :new-paths="newPaths"
          :selected-paths="selectedPaths"
          :pinned-paths="pinnedPaths"
          :all-boxes="allBoxes"
          :same-workspace-boxes="sameWorkspaceBoxes"
          :other-workspaces="otherWorkspaces"
          :external-hover-box-id="externalHoverBoxId"
          :is-stellar-mode="isStellarMode"
          :top-frequent-paths="topFrequentPaths"
          @launch="(p: string, admin: boolean) => emit('launch', p, admin)"
          @reveal="(p: string) => emit('reveal', p)"
          @select-item="(p, multi) => emit('selectItem', p, multi)"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @toggle-auto-rollup="(id) => emit('toggleAutoRollup', id)"
          @toggle-view-mode="(id) => emit('toggleViewMode', id)"
          @toggle-lock="(id) => emit('toggleLock', id)"
          @sort-box="(id, mode) => emit('sortBox', id, mode)"
          @move-items="(paths, targetId) => emit('moveItems', paths, targetId)"
          @reorder-item="(wId, dragged, target) => emit('reorderItem', wId, dragged, target)"
          @pin-dock="(paths) => emit('pinDock', paths)"
          @switch-workspace="(wsId) => emit('switchWorkspace', wsId)"
          @rename-box="(id, title) => emit('renameBox', id, title)"
          @delete-box="(id) => emit('deleteBox', id)"
          @move-box-to-workspace="(id, wsId) => emit('moveBoxToWorkspace', id, wsId)"
          @move-box-to-new-workspace="(id) => emit('moveBoxToNewWorkspace', id)"
          @merge-into-box="(id, targetId) => emit('mergeIntoBox', id, targetId)"
          @ungroup-box="(id) => emit('ungroupBox', id)"
          @smart-organize="emit('smartOrganize')"
          @set-box-color="(id, color) => emit('setBoxColor', id, color)"
          @set-box-appearance="(id, patch) => emit('setBoxAppearance', id, patch)"
          @edit-alias="(item) => emit('editAlias', item)"
          @toggle-pin="(p) => emit('togglePin', p)"
          @return-to-inbox="(p) => emit('returnToInbox', p)"
          @change-icon="(p) => emit('changeIcon', p)"
          @reset-icon="(p) => emit('resetIcon', p)"
          @edit-external="(item) => emit('editExternal', item)"
          @ai-categorize-inbox="emit('aiCategorizeInbox')"
          @hide-item="(p) => emit('hideItem', p)"
          @request-recycle="(item) => emit('requestRecycle', item)"
          @remove-external="(p) => emit('removeExternal', p)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <StickyNotesWidget
          v-else-if="widget.pluginId === 'com.stellar.sticky-notes'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <PomodoroWidget
          v-else-if="widget.pluginId === 'com.stellar.pomodoro'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <SysMonitorWidget
          v-else-if="widget.pluginId === 'com.stellar.sys-monitor'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <ClipboardWidget
          v-else-if="widget.pluginId === 'com.stellar.clipboard'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <DailyPulseWidget
          v-else-if="widget.pluginId === 'com.stellar.daily-pulse'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <RecentRadarWidget
          v-else-if="widget.pluginId === 'com.stellar.recent-radar'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
          @launch="(p: string, admin: boolean) => emit('launch', p, admin)"
          @reveal="(p: string) => emit('reveal', p)"
        />
        <CalendarWidget
          v-else-if="widget.pluginId === 'com.stellar.calendar'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <WindowManagerWidget
          v-else-if="widget.pluginId === 'com.stellar.window-ctrl'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <DropShelfWidget
          v-else-if="widget.pluginId === 'com.stellar.drop-shelf'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
          @launch="(p: string, admin: boolean) => emit('launch', p, admin)"
          @reveal="(p: string) => emit('reveal', p)"
        />
        <ScriptDeckWidget
          v-else-if="widget.pluginId === 'com.stellar.script-deck'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <PortProcessWidget
          v-else-if="widget.pluginId === 'com.stellar.port-process'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <MediaControlWidget
          v-else-if="widget.pluginId === 'com.stellar.media-control'"
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
        <ExternalPluginWidget
          v-else
          :widget="widget"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @delete-widget="(id) => emit('deleteBox', id)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
      </WidgetErrorBoundary>
      </div>
    </template>
  </div>
</template>

<style scoped>
.grid-canvas {
  position: relative;
  flex: 1;
  min-height: 0;
  padding: 12px 24px 20px;
  display: grid;
  grid-template-columns: repeat(12, minmax(0, 1fr));
  grid-auto-rows: 58px;
  gap: 14px;
  overflow-y: auto;
}

.grid-ghost {
  z-index: 20;
  border-radius: var(--sw-radius);
  border: 2px dashed var(--sw-accent);
  background: rgba(138, 180, 255, 0.14);
  pointer-events: none;
}

.grid-cell {
  min-width: 0;
  min-height: 0;
}

@media (max-width: 960px) {
  .grid-canvas {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  .grid-cell {
    grid-column: span 4 !important;
  }
}
</style>
