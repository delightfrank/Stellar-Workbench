<script setup lang="ts">
import { onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { ExternalWindowInfo, GridWidgetPlacement } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const windows = ref<ExternalWindowInfo[]>([]);

async function refresh(): Promise<void> {
  windows.value = await tauriBridge.listExternalWindows();
}

async function act(hwnd: number, action: string): Promise<void> {
  await tauriBridge.controlExternalWindow(hwnd, action);
  setTimeout(() => {
    void refresh();
  }, 150);
}

onMounted(() => {
  void refresh();
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <template #header-extra>
      <button class="mini-btn" type="button" title="刷新窗口列表" @click.stop="refresh">↻</button>
    </template>

    <div v-if="windows.length === 0" class="empty-tip">暂无正在运行的外部软件窗口</div>
    <div v-else class="win-list">
      <div v-for="w in windows" :key="w.hwnd" class="win-row">
        <span class="win-title" :title="w.title">{{ w.title }}</span>
        <div class="win-btns">
          <button
            type="button"
            :class="{ active: w.isTopmost }"
            title="置顶 / 取消置顶"
            @click="act(w.hwnd, 'toggle_topmost')"
          >
            📌
          </button>
          <button type="button" title="左半屏分屏" @click="act(w.hwnd, 'snap_left')">◧</button>
          <button type="button" title="右半屏分屏" @click="act(w.hwnd, 'snap_right')">◨</button>
          <button type="button" title="专注模式（最小化其他窗口）" @click="act(w.hwnd, 'focus_only')">🎯</button>
        </div>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.mini-btn {
  padding: 2px 7px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  cursor: pointer;
}

.win-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.win-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  border-radius: 8px;
  background: rgba(8, 12, 24, 0.25);
}

.win-title {
  flex: 1;
  min-width: 0;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.win-btns {
  display: flex;
  gap: 3px;
}

.win-btns button {
  padding: 2px 5px;
  font-size: 11px;
  border-radius: 6px;
  border: 1px solid transparent;
  background: transparent;
  cursor: pointer;
}

.win-btns button:hover,
.win-btns button.active {
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
}

.empty-tip {
  padding: 18px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}
</style>
