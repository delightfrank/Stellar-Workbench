<script setup lang="ts">
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';
import WidgetErrorBoundary from '@/core/plugin-host/WidgetErrorBoundary.vue';
import IconBoxWidget from '@/widgets/icon-box/IconBoxWidget.vue';

defineProps<{
  widgets: GridWidgetPlacement[];
  itemsByWidget: Record<string, DesktopItem[]>;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  toggleCollapse: [widgetId: string];
  toggleViewMode: [widgetId: string];
  moveItem: [itemPath: string, targetWidgetId: string];
}>();

function cellStyle(widget: GridWidgetPlacement): Record<string, string> {
  const rowSpan = widget.collapsed ? 1 : widget.h;
  return {
    gridColumn: `${widget.col} / span ${widget.w}`,
    gridRow: `${widget.row} / span ${rowSpan}`,
  };
}
</script>

<template>
  <div class="grid-canvas">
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
          @launch="(p, admin) => emit('launch', p, admin)"
          @reveal="(p) => emit('reveal', p)"
          @toggle-collapse="(id) => emit('toggleCollapse', id)"
          @toggle-view-mode="(id) => emit('toggleViewMode', id)"
          @move-item="(itemPath, targetId) => emit('moveItem', itemPath, targetId)"
        />
      </WidgetErrorBoundary>
    </div>
  </div>
</template>

<style scoped>
.grid-canvas {
  flex: 1;
  min-height: 0;
  padding: 12px 18px 18px;
  display: grid;
  grid-template-columns: repeat(12, minmax(0, 1fr));
  grid-auto-rows: 52px;
  gap: 14px;
  overflow-y: auto;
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
