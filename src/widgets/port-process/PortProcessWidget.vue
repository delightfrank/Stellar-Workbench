<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { ComPortEntry, GridWidgetPlacement, PortEntry } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const tab = ref<'tcp' | 'com'>('tcp');
const filter = ref('');
const tcpPorts = ref<PortEntry[]>([]);
const comPorts = ref<ComPortEntry[]>([]);

const filteredTcp = computed(() => {
  const q = filter.value.trim().toLowerCase();
  const list = q
    ? tcpPorts.value.filter(
        (p) => String(p.port).includes(q) || p.processName.toLowerCase().includes(q),
      )
    : tcpPorts.value;
  return list.slice(0, 40);
});

async function refresh(): Promise<void> {
  const [tcp, com] = await Promise.all([
    tauriBridge.listTcpPorts(),
    tauriBridge.listComPorts(),
  ]);
  tcpPorts.value = tcp;
  comPorts.value = com;
}

async function killPid(pid: number): Promise<void> {
  await tauriBridge.killProcessByPid(pid);
  await refresh();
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
      <button class="mini-btn" type="button" @click.stop="refresh">↻</button>
    </template>

    <div class="port-head">
      <button type="button" class="tab-pill" :class="{ active: tab === 'tcp' }" @click="tab = 'tcp'">
        TCP 端口 ({{ tcpPorts.length }})
      </button>
      <button type="button" class="tab-pill" :class="{ active: tab === 'com' }" @click="tab = 'com'">
        COM 串口 ({{ comPorts.length }})
      </button>
    </div>

    <template v-if="tab === 'tcp'">
      <input v-model="filter" class="port-search" type="text" placeholder="过滤端口号或进程名 (如 8080 / node)…" />
      <div class="list-box">
        <div v-for="p in filteredTcp" :key="`${p.port}-${p.pid}-${p.state}`" class="row-item">
          <span class="port-num">:{{ p.port }}</span>
          <span class="proc-name" :title="`${p.processName} (PID ${p.pid})`">{{ p.processName }}</span>
          <span class="state-tag">{{ p.state }}</span>
          <button type="button" class="kill-btn" title="结束进程释放端口" @click="killPid(p.pid)">✕</button>
        </div>
      </div>
    </template>

    <template v-else>
      <div v-if="comPorts.length === 0" class="empty-tip">当前未检测到在线 COM 串口设备</div>
      <div v-else class="list-box">
        <div v-for="c in comPorts" :key="c.portName" class="row-item">
          <span class="port-num">{{ c.portName }}</span>
          <span class="proc-name">{{ c.deviceName }}</span>
        </div>
      </div>
    </template>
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

.port-head {
  display: flex;
  gap: 6px;
  margin-bottom: 6px;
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

.port-search {
  width: 100%;
  padding: 4px 8px;
  margin-bottom: 6px;
  font-size: 11.5px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.35);
  outline: none;
}

.list-box {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.row-item {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 6px;
  border-radius: 6px;
  background: rgba(8, 12, 24, 0.24);
  font-size: 11.5px;
}

.port-num {
  font-weight: 600;
  color: var(--sw-accent);
  min-width: 48px;
}

.proc-name {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.state-tag {
  font-size: 10px;
  color: var(--sw-text-muted);
}

.kill-btn {
  border: none;
  background: transparent;
  color: var(--sw-danger);
  cursor: pointer;
}

.empty-tip {
  padding: 18px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}
</style>
