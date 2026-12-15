<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { useWorkbenchVisible } from '@/core/ui/useWindowVisibility';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface ClipEntry {
  id: string;
  text: string;
  pinned: boolean;
}

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const workbenchVisible = useWorkbenchVisible();
const entries = ref<ClipEntry[]>([]);
let lastSeq = -1;
let timer: ReturnType<typeof setInterval> | null = null;

function restartClipboardPolling(intervalMs: number): void {
  if (timer) clearInterval(timer);
  timer = setInterval(() => {
    void pollClipboard();
  }, intervalMs);
}

watch(workbenchVisible, (visible) => {
  if (visible) {
    void pollClipboard();
    restartClipboardPolling(1500);
  } else {
    restartClipboardPolling(5000);
  }
});

async function pollClipboard(): Promise<void> {
  const res = await tauriBridge.readClipboardText();
  if (!res) return;
  const [seq, text] = res;
  if (seq === lastSeq) return;
  lastSeq = seq;

  const existingIdx = entries.value.findIndex((e) => e.text === text);
  if (existingIdx >= 0) {
    const [existing] = entries.value.splice(existingIdx, 1);
    entries.value.unshift(existing);
  } else {
    entries.value.unshift({ id: String(Date.now()), text, pinned: false });
  }
  if (entries.value.length > 20) {
    const pinned = entries.value.filter((e) => e.pinned);
    const unpinned = entries.value.filter((e) => !e.pinned).slice(0, Math.max(0, 20 - pinned.length));
    entries.value = [...pinned, ...unpinned];
  }
  void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
}

async function copyBack(text: string): Promise<void> {
  await tauriBridge.writeClipboardText(text);
}

function togglePin(id: string): void {
  const item = entries.value.find((e) => e.id === id);
  if (item) {
    item.pinned = !item.pinned;
    void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
  }
}

function clearUnpinned(): void {
  entries.value = entries.value.filter((e) => e.pinned);
  void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
}

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<ClipEntry[]>('com.stellar.clipboard', 'history');
  if (saved) entries.value = saved;
  void pollClipboard();
  restartClipboardPolling(workbenchVisible.value ? 1500 : 5000);
});

onUnmounted(() => {
  if (timer) clearInterval(timer);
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
      <button v-if="entries.some((e) => !e.pinned)" class="clear-btn" type="button" @click.stop="clearUnpinned">
        清空
      </button>
    </template>

    <div v-if="entries.length === 0" class="empty-tip">复制任意文本后将自动记录在此处</div>
    <div v-else class="clip-list">
      <div v-for="item in entries" :key="item.id" class="clip-row">
        <button class="clip-text" type="button" :title="item.text" @click="copyBack(item.text)">
          {{ item.text }}
        </button>
        <button
          class="pin-btn"
          :class="{ active: item.pinned }"
          type="button"
          title="固定 / 取消固定"
          @click="togglePin(item.id)"
        >
          ★
        </button>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.clear-btn {
  padding: 2px 7px;
  font-size: 10px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.clip-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.clip-row {
  display: flex;
  align-items: center;
  gap: 4px;
}

.clip-text {
  flex: 1;
  min-width: 0;
  padding: 5px 8px;
  border-radius: 7px;
  border: 1px solid transparent;
  background: var(--sw-panel-inset);
  text-align: left;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}

.clip-text:hover {
  border-color: var(--sw-border);
  background: var(--sw-surface-hover);
}

.pin-btn {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
  opacity: 0.45;
}

.pin-btn.active {
  color: var(--sw-accent);
  opacity: 1;
}

.empty-tip {
  padding: 20px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}
</style>
