<script setup lang="ts">
import { computed, onUnmounted, ref } from 'vue';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';
import WidgetErrorBoundary from '@/core/plugin-host/WidgetErrorBoundary.vue';
import IconBoxWidget from '@/widgets/icon-box/IconBoxWidget.vue';
import { clampWidgetBounds } from './layoutMath';

const props = defineProps<{
  widgets: GridWidgetPlacement[];
  itemsByWidget: Record<string, DesktopItem[]>;
  newPaths?: Set<string>;
  selectedPath?: string | null;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  selectItem: [path: string | null];
  toggleCollapse: [widgetId: string];
  toggleViewMode: [widgetId: string];
  moveItem: [itemPath: string, targetWidgetId: string];
  renameBox: [widgetId: string, title: string];
  deleteBox: [widgetId: string];
  smartOrganize: [];
  editAlias: [item: DesktopItem];
  returnToInbox: [itemPath: string];
  removeExternal: [itemPath: string];
  moveWidget: [widgetId: string, col: number, row: number];
  resizeWidget: [widgetId: string, w: number, h: number];
}>();

const canvasRef = ref<HTMLElement | null>(null);
const dragState = ref<{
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

const ghostStyle = computed(() => {
  if (!dragState.value) return null;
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
    rowStep: 72, // 58px row + 14px gap
  };
}

function beginDrag(mode: 'move' | 'resize', widgetId: string, event: MouseEvent): void {
  const widget = props.widgets.find((w) => w.id === widgetId);
  if (!widget) return;

  dragState.value = {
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
  <div ref="canvasRef" class="grid-canvas">
    <div v-if="ghostStyle" class="grid-ghost" :style="ghostStyle" />
    <div
      v-for="widget in widgets"
      :key="widget.id"
      class="grid-cell"
      :style="cellStyle(widget)"
    >
      <WidgetErrorBoundary :widget-title="widget.title">
        <IconBoxWidget
          v-if="widget.pluginId === 'com.stellar.icon-box'"
          :widget="widget"
          :items="itemsByWidget[widget.id] ?? []"
          :new-paths="newPaths"
          :selected-path="selectedPath"
          @launch="(p, admin) => emit('launch', p, admin)"
          @reveal="(p) => emit('reveal', p)"
          @select-item="(p) => emit('selectItem', p)"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @toggle-view-mode="(id) => emit('toggleViewMode', id)"
          @move-item="(itemPath, targetId) => emit('moveItem', itemPath, targetId)"
          @rename-box="(id, title) => emit('renameBox', id, title)"
          @delete-box="(id) => emit('deleteBox', id)"
          @smart-organize="emit('smartOrganize')"
          @edit-alias="(item) => emit('editAlias', item)"
          @return-to-inbox="(p) => emit('returnToInbox', p)"
          @remove-external="(p) => emit('removeExternal', p)"
          @start-move="(id, ev) => beginDrag('move', id, ev)"
          @start-resize="(id, ev) => beginDrag('resize', id, ev)"
        />
      </WidgetErrorBoundary>
    </div>
  </div>
</template>

<style scoped>
.grid-canvas {
  position: relative;
  flex: 1;
  min-height: 0;
  padding: 20px 18px 18px;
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
  background: rgba(122, 162, 255, 0.14);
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
