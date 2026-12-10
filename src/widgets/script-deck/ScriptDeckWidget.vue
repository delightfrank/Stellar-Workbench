<script setup lang="ts">
import { onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface ScriptItem {
  id: string;
  name: string;
  command: string;
  cwd: string;
  detach: boolean;
}

const DEFAULT_SCRIPTS: ScriptItem[] = [
  { id: 's1', name: '刷新 DNS', command: 'ipconfig /flushdns', cwd: '', detach: false },
  { id: 's2', name: '本机局域网 IP', command: 'ipconfig | findstr IPv4', cwd: '', detach: false },
  { id: 's3', name: '在线串口设备', command: 'Get-CimInstance Win32_SerialPort | Select DeviceID,Description', cwd: '', detach: false },
];

const props = defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const scripts = ref<ScriptItem[]>([...DEFAULT_SCRIPTS]);
const adding = ref(false);
const draft = ref({ name: '', command: '', cwd: '', detach: false });
const outputText = ref('');
const runningId = ref<string | null>(null);

async function saveScripts(): Promise<void> {
  await tauriBridge.pluginStorageSet(`scripts_${props.widget.id}`, 'list', scripts.value);
}

async function runItem(item: ScriptItem): Promise<void> {
  runningId.value = item.id;
  try {
    const res = await tauriBridge.runCustomScript(item.command, item.cwd || null, item.detach);
    outputText.value = `[${item.name}] exit=${res.exitCode} (${res.durationMs}ms)\n${res.stdout || res.stderr}`.trim();
  } catch (err) {
    outputText.value = `执行失败：${err instanceof Error ? err.message : String(err)}`;
  } finally {
    runningId.value = null;
  }
}

async function addScript(): Promise<void> {
  if (!draft.value.name.trim() || !draft.value.command.trim()) return;
  scripts.value.push({
    id: `s-${Date.now()}`,
    name: draft.value.name.trim(),
    command: draft.value.command.trim(),
    cwd: draft.value.cwd.trim(),
    detach: draft.value.detach,
  });
  draft.value = { name: '', command: '', cwd: '', detach: false };
  adding.value = false;
  await saveScripts();
}

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<ScriptItem[]>(`scripts_${props.widget.id}`, 'list');
  if (saved && saved.length > 0) scripts.value = saved;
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
      <button class="mini-btn" type="button" @click.stop="adding = !adding">
        {{ adding ? '返回' : '+ 脚本' }}
      </button>
    </template>

    <div v-if="adding" class="script-form">
      <input v-model="draft.name" type="text" placeholder="按钮名称 (如: Git 状态)" />
      <input v-model="draft.command" type="text" placeholder="PowerShell 命令 (如: git status)" />
      <input v-model="draft.cwd" type="text" placeholder="工作目录 (可选)" />
      <label class="chk">
        <input v-model="draft.detach" type="checkbox" />
        <span>在独立终端窗口运行</span>
      </label>
      <button type="button" class="save-btn" @click="addScript">保存指令</button>
    </div>

    <div v-else class="deck-wrap">
      <div class="btn-grid">
        <button
          v-for="s in scripts"
          :key="s.id"
          type="button"
          class="cmd-btn"
          :disabled="runningId === s.id"
          :title="s.command"
          @click="runItem(s)"
        >
          {{ runningId === s.id ? '运行中…' : `⚡ ${s.name}` }}
        </button>
      </div>
      <pre v-if="outputText" class="cmd-output">{{ outputText }}</pre>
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

.deck-wrap {
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.btn-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.cmd-btn {
  padding: 5px 10px;
  border-radius: 8px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.28);
  font-size: 12px;
  cursor: pointer;
}

.cmd-btn:hover {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.cmd-output {
  margin: 0;
  flex: 1;
  padding: 8px;
  border-radius: 8px;
  background: rgba(6, 9, 18, 0.72);
  font-family: Consolas, monospace;
  font-size: 11px;
  overflow: auto;
  white-space: pre-wrap;
}

.script-form {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.script-form input[type='text'] {
  padding: 5px 8px;
  font-size: 12px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.45);
}

.chk {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
}

.save-btn {
  padding: 5px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  cursor: pointer;
}
</style>
