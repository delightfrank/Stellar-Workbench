<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { pluginActionBus } from '@/core/plugin-host/actionBus';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const presetMinutes = ref(25);
const remainingSec = ref(25 * 60);
const running = ref(false);
const todayCount = ref(0);

let timer: ReturnType<typeof setInterval> | null = null;

const timeStr = computed(() => {
  const m = String(Math.floor(remainingSec.value / 60)).padStart(2, '0');
  const s = String(remainingSec.value % 60).padStart(2, '0');
  return `${m}:${s}`;
});

const progressDash = computed(() => {
  const total = presetMinutes.value * 60;
  const ratio = total > 0 ? remainingSec.value / total : 0;
  const circumference = 2 * Math.PI * 36;
  return `${(circumference * ratio).toFixed(1)} ${circumference.toFixed(1)}`;
});

function stopTimer(): void {
  running.value = false;
  if (timer) {
    clearInterval(timer);
    timer = null;
  }
}

function selectPreset(mins: number): void {
  stopTimer();
  presetMinutes.value = mins;
  remainingSec.value = mins * 60;
}

function toggleRun(): void {
  if (running.value) {
    stopTimer();
    return;
  }
  running.value = true;
  timer = setInterval(() => {
    if (remainingSec.value > 0) {
      remainingSec.value -= 1;
    } else {
      stopTimer();
      todayCount.value += 1;
      remainingSec.value = presetMinutes.value * 60;
      void tauriBridge.pluginStorageSet('com.stellar.pomodoro', 'today', {
        date: new Date().toISOString().slice(0, 10),
        count: todayCount.value,
      });
    }
  }, 1000);
}

let unsubBus: (() => void) | null = null;

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<{ date: string; count: number }>(
    'com.stellar.pomodoro',
    'today',
  );
  const today = new Date().toISOString().slice(0, 10);
  if (saved && saved.date === today) {
    todayCount.value = saved.count;
  }
  unsubBus = pluginActionBus.onPluginDataChanged((pluginId, payload) => {
    if (pluginId !== 'com.stellar.pomodoro' || !payload || typeof payload !== 'object') return;
    const cmd = payload as { action?: string; minutes?: number };
    if (cmd.action === 'start') {
      selectPreset(cmd.minutes ?? 25);
      toggleRun();
    } else if (cmd.action === 'pause') {
      stopTimer();
    } else if (cmd.action === 'reset') {
      selectPreset(presetMinutes.value);
    }
  });
});

onUnmounted(() => {
  stopTimer();
  if (unsubBus) unsubBus();
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    :badge="`今日 ${todayCount}`"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div class="pomo-stage">
      <div class="ring-wrap">
        <svg viewBox="0 0 84 84" class="ring-svg">
          <circle cx="42" cy="42" r="36" class="ring-bg" />
          <circle
            cx="42"
            cy="42"
            r="36"
            class="ring-fg"
            :stroke-dasharray="progressDash"
          />
        </svg>
        <div class="ring-time">{{ timeStr }}</div>
      </div>

      <div class="pomo-presets">
        <button
          v-for="m in [25, 5, 45]"
          :key="m"
          type="button"
          class="preset-pill"
          :class="{ active: presetMinutes === m }"
          @click="selectPreset(m)"
        >
          {{ m }}m
        </button>
      </div>

      <div class="pomo-controls">
        <button type="button" class="ctrl-btn primary" @click="toggleRun">
          {{ running ? '暂停' : '开始专注' }}
        </button>
        <button type="button" class="ctrl-btn" @click="selectPreset(presetMinutes)">重置</button>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.pomo-stage {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.ring-wrap {
  position: relative;
  width: 84px;
  height: 84px;
  display: grid;
  place-items: center;
}

.ring-svg {
  width: 84px;
  height: 84px;
  transform: rotate(-90deg);
}

.ring-bg {
  fill: none;
  stroke: rgba(180, 206, 255, 0.14);
  stroke-width: 5;
}

.ring-fg {
  fill: none;
  stroke: var(--sw-accent);
  stroke-width: 5;
  stroke-linecap: round;
  transition: stroke-dasharray 300ms linear;
}

.ring-time {
  position: absolute;
  font-size: 16px;
  font-weight: 600;
  letter-spacing: 0.5px;
}

.pomo-presets,
.pomo-controls {
  display: flex;
  gap: 6px;
}

.preset-pill,
.ctrl-btn {
  padding: 3px 9px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  cursor: pointer;
}

.preset-pill.active,
.ctrl-btn.primary {
  background: var(--sw-accent-soft);
  border-color: var(--sw-accent);
}
</style>
