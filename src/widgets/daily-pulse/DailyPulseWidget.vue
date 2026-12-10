<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

const OFFLINE_QUOTES = [
  '凡是过往，皆为序章；凡是未来，皆有可期。',
  '把复杂留给系统，把简单与优雅留给每一次点击。',
  '保持热爱，奔赴下一场山海与星辰。',
  '星光不问赶路人，时光不负有心人。',
  '工欲善其事，必先利其器。',
  '静水流深，沧笙踏歌；行稳致远，进而有为。',
  '每一次整理，都是为了更专注地创造。',
  '代码如诗，架构如星图，清晰即是力量。',
];

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const city = ref('Beijing');
const weatherText = ref('晴 · 22°C（离线默认）');
const quoteIndex = ref(new Date().getDate() % OFFLINE_QUOTES.length);
const isOnline = ref(false);

const quoteText = computed(() => OFFLINE_QUOTES[quoteIndex.value % OFFLINE_QUOTES.length]);

async function refreshOnline(): Promise<void> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 3500);
  try {
    const resp = await fetch(`https://wttr.in/${encodeURIComponent(city.value)}?format=j1`, {
      signal: controller.signal,
    });
    if (!resp.ok) throw new Error('Network error');
    const json = (await resp.json()) as {
      current_condition?: Array<{
        temp_C?: string;
        weatherDesc?: Array<{ value?: string }>;
      }>;
    };
    const cur = json.current_condition?.[0];
    if (cur?.temp_C) {
      const desc = cur.weatherDesc?.[0]?.value ?? '晴';
      weatherText.value = `${city.value} · ${desc} ${cur.temp_C}°C`;
      isOnline.value = true;
      await tauriBridge.pluginStorageSet('com.stellar.daily-pulse', 'cache', {
        city: city.value,
        weatherText: weatherText.value,
      });
    }
  } catch {
    isOnline.value = false;
  } finally {
    clearTimeout(timer);
  }
}

onMounted(async () => {
  const cached = await tauriBridge.pluginStorageGet<{ city?: string; weatherText?: string }>(
    'com.stellar.daily-pulse',
    'cache',
  );
  if (cached?.city) city.value = cached.city;
  if (cached?.weatherText) weatherText.value = cached.weatherText;
  if (navigator.onLine) {
    void refreshOnline();
  }
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    :badge="isOnline ? '在线' : '离线'"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div class="pulse-body">
      <div class="weather-row">
        <span class="weather-val">{{ weatherText }}</span>
        <button class="refresh-btn" type="button" title="刷新天气" @click="refreshOnline">↻</button>
      </div>
      <p class="quote-box" title="点击切换下一句" @click="quoteIndex += 1">
        “{{ quoteText }}”
      </p>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.pulse-body {
  height: 100%;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
}

.weather-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 13px;
  font-weight: 600;
  color: var(--sw-accent);
}

.refresh-btn {
  border: 1px solid var(--sw-border);
  border-radius: 999px;
  background: transparent;
  padding: 1px 7px;
  font-size: 11px;
  cursor: pointer;
}

.quote-box {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.55;
  color: var(--sw-text-muted);
  cursor: pointer;
}
</style>
