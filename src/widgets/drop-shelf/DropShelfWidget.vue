<script setup lang="ts">
import { onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface ShelfItem {
  path: string;
  name: string;
}

const props = defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
  reveal: [path: string];
}>();

const items = ref<ShelfItem[]>([]);
const copiedTip = ref(false);

async function save(): Promise<void> {
  await tauriBridge.pluginStorageSet(`shelf_${props.widget.id}`, 'items', items.value);
}

async function addFromDialog(): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(false);
  if (!picked) return;
  if (!items.value.some((i) => i.path === picked)) {
    items.value.push({
      path: picked,
      name: picked.split(/[\\/]/).pop() || picked,
    });
    await save();
  }
}

async function copyAllFiles(): Promise<void> {
  if (items.value.length === 0) return;
  await tauriBridge.copyFilesToClipboard(items.value.map((i) => i.path));
  copiedTip.value = true;
  setTimeout(() => {
    copiedTip.value = false;
  }, 1800);
}

async function removeAt(path: string): Promise<void> {
  items.value = items.value.filter((i) => i.path !== path);
  await save();
}

async function clearAll(): Promise<void> {
  items.value = [];
  await save();
}

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<ShelfItem[]>(`shelf_${props.widget.id}`, 'items');
  if (saved) items.value = saved;
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    :badge="`${items.length}`"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <template #header-extra>
      <button class="mini-btn" type="button" @click.stop="addFromDialog">+ 暂存</button>
      <button v-if="items.length > 0" class="mini-btn" type="button" @click.stop="clearAll">清空</button>
    </template>

    <div class="shelf-body">
      <div v-if="items.length === 0" class="empty-tip">
        点「+ 暂存」加入跨目录文件，一键复制实体文件到剪贴板后可直接 Ctrl+V 粘贴到微信/邮件/文件夹
      </div>
      <div v-else class="shelf-list">
        <div v-for="it in items" :key="it.path" class="shelf-row">
          <span class="shelf-name" :title="it.path" @click="emit('reveal', it.path)">{{ it.name }}</span>
          <button type="button" class="del-btn" @click="removeAt(it.path)">✕</button>
        </div>
      </div>

      <button
        v-if="items.length > 0"
        type="button"
        class="copy-all-btn"
        @click="copyAllFiles"
      >
        {{ copiedTip ? '✓ 已复制真实文件，可直接 Ctrl+V 粘贴' : '📋 一键复制全部实体文件 (CF_HDROP)' }}
      </button>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.mini-btn {
  padding: 2px 7px;
  font-size: 10.5px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-accent-soft);
  cursor: pointer;
}

.shelf-body {
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.shelf-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.shelf-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  border-radius: 7px;
  background: rgba(8, 12, 24, 0.25);
}

.shelf-name {
  flex: 1;
  min-width: 0;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}

.del-btn {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.copy-all-btn {
  padding: 6px 10px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  font-size: 11.5px;
  cursor: pointer;
}

.empty-tip {
  flex: 1;
  display: grid;
  place-items: center;
  text-align: center;
  font-size: 11.5px;
  color: var(--sw-text-muted);
  line-height: 1.5;
}
</style>
