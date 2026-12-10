<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement, IndexedFile } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
}>();

const files = ref<IndexedFile[]>([]);
const filter = ref<'all' | 'today' | 'doc' | 'archive'>('all');

const filteredFiles = computed(() => {
  const startOfDay = new Date().setHours(0, 0, 0, 0);
  return files.value.filter((f) => {
    if (filter.value === 'today') return f.modifiedMs >= startOfDay;
    if (filter.value === 'doc') return f.category === 'doc';
    if (filter.value === 'archive') {
      return ['zip', 'rar', '7z', 'tar', 'gz'].includes(f.extension.toLowerCase());
    }
    return true;
  });
});

async function refresh(): Promise<void> {
  files.value = await tauriBridge.getRecentFiles(25);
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
      <button class="mini-btn" type="button" title="刷新" @click.stop="refresh">↻</button>
    </template>

    <div class="radar-tabs">
      <button
        v-for="t in ([
          ['all', '全部'],
          ['today', '今日'],
          ['doc', '文档'],
          ['archive', '压缩包'],
        ] as const)"
        :key="t[0]"
        type="button"
        class="tab-pill"
        :class="{ active: filter === t[0] }"
        @click="filter = t[0]"
      >
        {{ t[1] }}
      </button>
    </div>

    <div v-if="filteredFiles.length === 0" class="empty-tip">暂无匹配的最近文件</div>
    <div v-else class="file-list">
      <div v-for="f in filteredFiles" :key="f.path" class="file-row">
        <button
          class="file-main"
          type="button"
          :title="f.path"
          @click="emit('launch', f.path, false)"
        >
          <span class="file-name">{{ f.name }}</span>
          <span class="file-dir">{{ f.parentDir.split(/[\\/]/).pop() }}</span>
        </button>
        <button
          class="reveal-btn"
          type="button"
          title="在文件夹中定位"
          @click="emit('reveal', f.path)"
        >
          📂
        </button>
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

.radar-tabs {
  display: flex;
  gap: 5px;
  margin-bottom: 8px;
}

.tab-pill {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.tab-pill.active {
  color: var(--sw-starlight);
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
}

.file-list {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.file-row {
  display: flex;
  align-items: center;
  gap: 4px;
}

.file-main {
  flex: 1;
  min-width: 0;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  padding: 5px 8px;
  border-radius: 7px;
  border: 1px solid transparent;
  background: rgba(8, 12, 24, 0.24);
  cursor: pointer;
  text-align: left;
}

.file-main:hover {
  border-color: var(--sw-border);
  background: var(--sw-surface-hover);
}

.file-name {
  flex: 1;
  min-width: 0;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.file-dir {
  font-size: 10.5px;
  color: var(--sw-text-muted);
  flex-shrink: 0;
}

.reveal-btn {
  border: none;
  background: transparent;
  cursor: pointer;
  opacity: 0.6;
}

.reveal-btn:hover {
  opacity: 1;
}

.empty-tip {
  padding: 18px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}
</style>
