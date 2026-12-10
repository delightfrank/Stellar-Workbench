<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { pluginActionBus } from '@/core/plugin-host/actionBus';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface TodoItem {
  id: string;
  text: string;
  done: boolean;
}

const props = defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const mode = ref<'note' | 'todo'>('todo');
const noteText = ref('');
const todos = ref<TodoItem[]>([]);
const newTodo = ref('');

const storageId = () => `notes_${props.widget.id}`;

async function saveState(): Promise<void> {
  await tauriBridge.pluginStorageSet(storageId(), 'state', {
    mode: mode.value,
    noteText: noteText.value,
    todos: todos.value,
  });
}

function addTodo(): void {
  const t = newTodo.value.trim();
  if (!t) return;
  todos.value.unshift({ id: String(Date.now()), text: t, done: false });
  newTodo.value = '';
  void saveState();
}

function toggleTodo(id: string): void {
  const item = todos.value.find((t) => t.id === id);
  if (item) {
    item.done = !item.done;
    void saveState();
  }
}

function clearDone(): void {
  todos.value = todos.value.filter((t) => !t.done);
  void saveState();
}

let unsubBus: (() => void) | null = null;

async function loadState(): Promise<void> {
  const saved =
    (await tauriBridge.pluginStorageGet<{
      mode?: 'note' | 'todo';
      noteText?: string;
      todos?: TodoItem[];
    }>(storageId(), 'state')) ??
    (await tauriBridge.pluginStorageGet<{
      mode?: 'note' | 'todo';
      noteText?: string;
      todos?: TodoItem[];
    }>('notes_default', 'state'));
  if (saved) {
    mode.value = saved.mode ?? 'todo';
    noteText.value = saved.noteText ?? '';
    todos.value = saved.todos ?? [];
  }
}

onMounted(async () => {
  await loadState();
  unsubBus = pluginActionBus.onPluginDataChanged((pluginId) => {
    if (pluginId === 'com.stellar.sticky-notes') {
      void loadState();
    }
  });
});

onUnmounted(() => {
  if (unsubBus) unsubBus();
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
      <button
        class="mode-switch"
        type="button"
        @click.stop="mode = mode === 'todo' ? 'note' : 'todo'; void saveState()"
      >
        {{ mode === 'todo' ? '切至便签' : '切至待办' }}
      </button>
    </template>

    <div v-if="mode === 'note'" class="note-wrap">
      <textarea
        v-model="noteText"
        class="note-area"
        placeholder="随手记下灵感、临时备忘或命令行片段（自动本地保存）…"
        @input="saveState"
      />
    </div>

    <div v-else class="todo-wrap">
      <div class="todo-input-row">
        <input
          v-model="newTodo"
          type="text"
          placeholder="输入待办事项，按 Enter 添加…"
          @keydown.enter="addTodo"
        />
        <button v-if="todos.some((t) => t.done)" class="clear-btn" type="button" @click="clearDone">
          清已完成
        </button>
      </div>
      <div v-if="todos.length === 0" class="empty-tip">暂无待办，保持专注 ✦</div>
      <label
        v-for="item in todos"
        :key="item.id"
        class="todo-row"
        :class="{ 'is-done': item.done }"
      >
        <input type="checkbox" :checked="item.done" @change="toggleTodo(item.id)" />
        <span>{{ item.text }}</span>
      </label>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.mode-switch {
  padding: 2px 7px;
  font-size: 10px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  cursor: pointer;
}

.note-wrap,
.todo-wrap {
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.note-area {
  flex: 1;
  width: 100%;
  resize: none;
  border: none;
  outline: none;
  background: transparent;
  color: var(--sw-text);
  font-family: inherit;
  font-size: 12.5px;
  line-height: 1.55;
}

.todo-input-row {
  display: flex;
  gap: 6px;
}

.todo-input-row input {
  flex: 1;
  padding: 5px 8px;
  font-size: 12px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.35);
  outline: none;
}

.clear-btn {
  padding: 3px 8px;
  font-size: 11px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.todo-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border-radius: 7px;
  font-size: 12.5px;
  cursor: pointer;
}

.todo-row:hover {
  background: var(--sw-surface-hover);
}

.todo-row.is-done span {
  text-decoration: line-through;
  color: var(--sw-text-muted);
}

.empty-tip {
  padding: 18px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}
</style>
