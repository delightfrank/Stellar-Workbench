<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { pluginActionBus } from '@/core/plugin-host/actionBus';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface CalendarEvent {
  id: string;
  date: string;
  title: string;
}

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const todayStr = new Date().toISOString().slice(0, 10);
const viewYear = ref(new Date().getFullYear());
const viewMonth = ref(new Date().getMonth());
const selectedDate = ref(todayStr);
const events = ref<CalendarEvent[]>([]);
const draftTitle = ref('');

const monthLabel = computed(() => `${viewYear.value} 年 ${viewMonth.value + 1} 月`);

const calendarDays = computed(() => {
  const firstDay = new Date(viewYear.value, viewMonth.value, 1);
  const startWeekday = firstDay.getDay();
  const daysInMonth = new Date(viewYear.value, viewMonth.value + 1, 0).getDate();
  const cells: Array<{ day: number | null; dateStr: string }> = [];

  for (let i = 0; i < startWeekday; i += 1) {
    cells.push({ day: null, dateStr: '' });
  }
  for (let d = 1; d <= daysInMonth; d += 1) {
    const m = String(viewMonth.value + 1).padStart(2, '0');
    const dayPad = String(d).padStart(2, '0');
    cells.push({ day: d, dateStr: `${viewYear.value}-${m}-${dayPad}` });
  }
  return cells;
});

const selectedEvents = computed(() =>
  events.value.filter((e) => e.date === selectedDate.value),
);

function hasEvent(dateStr: string): boolean {
  return Boolean(dateStr) && events.value.some((e) => e.date === dateStr);
}

function shiftMonth(delta: number): void {
  const d = new Date(viewYear.value, viewMonth.value + delta, 1);
  viewYear.value = d.getFullYear();
  viewMonth.value = d.getMonth();
}

async function saveEvents(): Promise<void> {
  await tauriBridge.pluginStorageSet('com.stellar.calendar', 'events', events.value);
}

function addEvent(): void {
  const t = draftTitle.value.trim();
  if (!t) return;
  events.value.push({ id: String(Date.now()), date: selectedDate.value, title: t });
  draftTitle.value = '';
  void saveEvents();
}

function removeEvent(id: string): void {
  events.value = events.value.filter((e) => e.id !== id);
  void saveEvents();
}

function countdownLabel(dateStr: string): string {
  const diff = Math.ceil((new Date(dateStr).setHours(0, 0, 0, 0) - new Date().setHours(0, 0, 0, 0)) / 86400000);
  if (diff === 0) return '今天';
  return diff > 0 ? `${diff}天后` : `${Math.abs(diff)}天前`;
}

let unsubBus: (() => void) | null = null;

async function loadEvents(): Promise<void> {
  const saved = await tauriBridge.pluginStorageGet<CalendarEvent[]>('com.stellar.calendar', 'events');
  if (saved) events.value = saved;
}

onMounted(async () => {
  await loadEvents();
  unsubBus = pluginActionBus.onPluginDataChanged((pluginId) => {
    if (pluginId === 'com.stellar.calendar') {
      void loadEvents();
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
    <div class="cal-head">
      <button type="button" class="nav-btn" @click="shiftMonth(-1)">‹</button>
      <span class="month-title">{{ monthLabel }}</span>
      <button type="button" class="nav-btn" @click="shiftMonth(1)">›</button>
    </div>

    <div class="week-row">
      <span v-for="w in ['日', '一', '二', '三', '四', '五', '六']" :key="w">{{ w }}</span>
    </div>

    <div class="days-grid">
      <button
        v-for="(c, idx) in calendarDays"
        :key="idx"
        type="button"
        class="day-cell"
        :disabled="!c.day"
        :class="{
          'is-today': c.dateStr === todayStr,
          'is-selected': c.dateStr === selectedDate,
          'has-dot': hasEvent(c.dateStr),
        }"
        @click="c.dateStr && (selectedDate = c.dateStr)"
      >
        {{ c.day ?? '' }}
      </button>
    </div>

    <div class="event-box">
      <div class="event-input-row">
        <input
          v-model="draftTitle"
          type="text"
          :placeholder="`${selectedDate.slice(5)} 日程/倒数日…`"
          @keydown.enter="addEvent"
        />
      </div>
      <div v-for="ev in selectedEvents" :key="ev.id" class="event-item">
        <span>✦ {{ ev.title }}</span>
        <span class="ev-cd">{{ countdownLabel(ev.date) }}</span>
        <button type="button" class="ev-del" @click="removeEvent(ev.id)">✕</button>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.cal-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 6px;
}

.month-title {
  font-size: 12.5px;
  font-weight: 600;
}

.nav-btn {
  border: 1px solid var(--sw-border);
  border-radius: 6px;
  background: transparent;
  width: 22px;
  height: 22px;
  cursor: pointer;
}

.week-row,
.days-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  text-align: center;
  gap: 2px;
}

.week-row {
  font-size: 10.5px;
  color: var(--sw-text-muted);
  margin-bottom: 4px;
}

.day-cell {
  position: relative;
  height: 24px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  font-size: 11.5px;
  cursor: pointer;
}

.day-cell:disabled {
  cursor: default;
}

.day-cell.is-today {
  border-color: var(--sw-accent);
  color: var(--sw-accent);
  font-weight: 700;
}

.day-cell.is-selected {
  background: var(--sw-accent-soft);
}

.day-cell.has-dot::after {
  content: '';
  position: absolute;
  bottom: 2px;
  left: 50%;
  transform: translateX(-50%);
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--sw-accent);
}

.event-box {
  margin-top: 8px;
  padding-top: 6px;
  border-top: 1px solid var(--sw-border);
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.event-input-row input {
  width: 100%;
  padding: 4px 8px;
  font-size: 11.5px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.32);
  outline: none;
}

.event-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  padding: 2px 4px;
}

.event-item span:first-child {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ev-cd {
  font-size: 10.5px;
  color: var(--sw-accent);
}

.ev-del {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}
</style>
