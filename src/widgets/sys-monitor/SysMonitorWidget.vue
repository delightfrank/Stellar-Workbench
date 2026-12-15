<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { useWorkbenchVisible } from '@/core/ui/useWindowVisibility';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement, SystemMetrics } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const metrics = ref<SystemMetrics>({
  cpuPercent: 0,
  memUsedGb: 0,
  memTotalGb: 0,
  memPercent: 0,
  disks: [],
});

const workbenchVisible = useWorkbenchVisible();
let timer: ReturnType<typeof setInterval> | null = null;

async function poll(): Promise<void> {
  metrics.value = await tauriBridge.getSystemMetrics();
}

function startPolling(): void {
  if (timer) return;
  void poll();
  timer = setInterval(() => {
    void poll();
  }, 3000);
}

function stopPolling(): void {
  if (timer) {
    clearInterval(timer);
    timer = null;
  }
}

watch(workbenchVisible, (visible) => {
  if (visible) startPolling();
  else stopPolling();
});

onMounted(() => {
  if (workbenchVisible.value) startPolling();
});

onUnmounted(() => {
  stopPolling();
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    badge="3s"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div class="sys-grid">
      <div class="metric-row">
        <div class="metric-label">
          <span>CPU</span>
          <span>{{ metrics.cpuPercent.toFixed(1) }}%</span>
        </div>
        <div class="bar-track">
          <div class="bar-fill" :style="{ width: `${Math.min(100, metrics.cpuPercent)}%` }" />
        </div>
      </div>

      <div class="metric-row">
        <div class="metric-label">
          <span>内存</span>
          <span>{{ metrics.memUsedGb.toFixed(1) }} / {{ metrics.memTotalGb.toFixed(1) }} GB ({{ metrics.memPercent }}%)</span>
        </div>
        <div class="bar-track">
          <div class="bar-fill" :style="{ width: `${metrics.memPercent}%` }" />
        </div>
      </div>

      <div v-for="d in metrics.disks" :key="d.drive" class="metric-row">
        <div class="metric-label">
          <span>磁盘 {{ d.drive }}</span>
          <span>可用 {{ d.freeGb.toFixed(0) }} GB / {{ d.totalGb.toFixed(0) }} GB</span>
        </div>
        <div class="bar-track">
          <div class="bar-fill" :style="{ width: `${d.usedPercent}%` }" />
        </div>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.sys-grid {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.metric-row {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.metric-label {
  display: flex;
  justify-content: space-between;
  font-size: 11.5px;
  color: var(--sw-text-muted);
}

.bar-track {
  height: 6px;
  border-radius: 999px;
  background: rgba(180, 206, 255, 0.14);
  overflow: hidden;
}

.bar-fill {
  height: 100%;
  border-radius: 999px;
  background: var(--sw-accent);
  transition: width 300ms ease;
}
</style>
