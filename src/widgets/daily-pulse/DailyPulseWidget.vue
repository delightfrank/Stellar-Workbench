<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

interface HourlySlot {
  time: string;
  temp: string;
  kind: 'sun' | 'partly' | 'cloud' | 'rain';
}

const OFFLINE_QUOTES = [
  '凡是过往，皆为序章；凡是未来，皆有可期。',
  '把复杂留给系统，把简单与优雅留给每一次点击。',
  '保持热爱，奔赴下一场山海与星辰。',
  '工欲善其事，必先利其器。',
  '每一次整理，都是为了更专注地创造。',
];

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const city = ref('Beijing');
const editingCity = ref(false);
const tempC = ref('22');
const feelsLikeC = ref('21');
const conditionDesc = ref('晴朗');
const humidity = ref('45%');
const windKmph = ref('12 km/h');
const uvIndex = ref('4');
const weatherKind = ref<'sun' | 'partly' | 'cloud' | 'rain'>('sun');
const hourly = ref<HourlySlot[]>([
  { time: '12:00', temp: '23°', kind: 'sun' },
  { time: '15:00', temp: '24°', kind: 'partly' },
  { time: '18:00', temp: '20°', kind: 'partly' },
  { time: '21:00', temp: '17°', kind: 'cloud' },
  { time: '00:00', temp: '15°', kind: 'cloud' },
]);
const quoteIndex = ref(new Date().getDate() % OFFLINE_QUOTES.length);
const isOnline = ref(false);

const quoteText = computed(() => OFFLINE_QUOTES[quoteIndex.value % OFFLINE_QUOTES.length]);

function classifyKind(desc: string): 'sun' | 'partly' | 'cloud' | 'rain' {
  const d = desc.toLowerCase();
  if (d.includes('rain') || d.includes('drizzle') || d.includes('shower') || d.includes('雨')) return 'rain';
  if (d.includes('partly') || d.includes('多云')) return 'partly';
  if (d.includes('cloud') || d.includes('overcast') || d.includes('阴')) return 'cloud';
  return 'sun';
}

async function refreshOnline(): Promise<void> {
  editingCity.value = false;
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 4500);
  try {
    const resp = await fetch(`https://wttr.in/${encodeURIComponent(city.value)}?format=j1`, {
      signal: controller.signal,
    });
    if (!resp.ok) throw new Error('Network error');
    const json = (await resp.json()) as {
      current_condition?: Array<{
        temp_C?: string;
        FeelsLikeC?: string;
        humidity?: string;
        windspeedKmph?: string;
        uvIndex?: string;
        weatherDesc?: Array<{ value?: string }>;
      }>;
      weather?: Array<{
        hourly?: Array<{
          time?: string;
          tempC?: string;
          weatherDesc?: Array<{ value?: string }>;
        }>;
      }>;
    };
    const cur = json.current_condition?.[0];
    if (cur?.temp_C) {
      const desc = cur.weatherDesc?.[0]?.value ?? '晴';
      tempC.value = cur.temp_C;
      feelsLikeC.value = cur.FeelsLikeC ?? cur.temp_C;
      conditionDesc.value = desc;
      humidity.value = `${cur.humidity ?? '45'}%`;
      windKmph.value = `${cur.windspeedKmph ?? '10'} km/h`;
      uvIndex.value = cur.uvIndex ?? '3';
      weatherKind.value = classifyKind(desc);

      const rawHourly = json.weather?.[0]?.hourly ?? [];
      if (rawHourly.length > 0) {
        hourly.value = rawHourly.slice(0, 5).map((h) => {
          const tRaw = (h.time ?? '0').padStart(4, '0');
          return {
            time: `${tRaw.slice(0, 2)}:00`,
            temp: `${h.tempC ?? tempC.value}°`,
            kind: classifyKind(h.weatherDesc?.[0]?.value ?? desc),
          };
        });
      }
      isOnline.value = true;
      await tauriBridge.pluginStorageSet('com.stellar.daily-pulse', 'cache_v2', {
        city: city.value,
        tempC: tempC.value,
        feelsLikeC: feelsLikeC.value,
        conditionDesc: conditionDesc.value,
        humidity: humidity.value,
        windKmph: windKmph.value,
        uvIndex: uvIndex.value,
        weatherKind: weatherKind.value,
        hourly: hourly.value,
      });
    }
  } catch {
    isOnline.value = false;
  } finally {
    clearTimeout(timer);
  }
}

onMounted(async () => {
  const cached = await tauriBridge.pluginStorageGet<{
    city?: string;
    tempC?: string;
    feelsLikeC?: string;
    conditionDesc?: string;
    humidity?: string;
    windKmph?: string;
    uvIndex?: string;
    weatherKind?: 'sun' | 'partly' | 'cloud' | 'rain';
    hourly?: HourlySlot[];
  }>('com.stellar.daily-pulse', 'cache_v2');
  if (cached) {
    if (cached.city) city.value = cached.city;
    if (cached.tempC) tempC.value = cached.tempC;
    if (cached.feelsLikeC) feelsLikeC.value = cached.feelsLikeC;
    if (cached.conditionDesc) conditionDesc.value = cached.conditionDesc;
    if (cached.humidity) humidity.value = cached.humidity;
    if (cached.windKmph) windKmph.value = cached.windKmph;
    if (cached.uvIndex) uvIndex.value = cached.uvIndex;
    if (cached.weatherKind) weatherKind.value = cached.weatherKind;
    if (cached.hourly?.length) hourly.value = cached.hourly;
  }
  if (navigator.onLine) {
    void refreshOnline();
  }
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    :badge="isOnline ? '实时' : '离线'"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <template #header-extra>
      <input
        v-if="editingCity"
        v-model="city"
        class="city-input"
        type="text"
        autofocus
        @keydown.enter="refreshOnline"
        @blur="editingCity = false"
      />
      <button v-else class="city-pill" type="button" title="点击修改城市" @click.stop="editingCity = true">
        {{ city }}
      </button>
      <button class="refresh-btn" type="button" title="刷新天气" @click.stop="refreshOnline">↻</button>
    </template>

    <div class="weather-body">
      <div class="hero-row">
        <svg class="weather-svg" width="46" height="46" viewBox="0 0 48 48" fill="none">
          <defs>
            <linearGradient id="sw-sun" x1="10" y1="10" x2="34" y2="34" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stop-color="#fde047" />
              <stop offset="100%" stop-color="#f97316" />
            </linearGradient>
            <linearGradient id="sw-cloud" x1="12" y1="20" x2="40" y2="38" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stop-color="#f8fafc" />
              <stop offset="100%" stop-color="#cbd5e1" />
            </linearGradient>
          </defs>
          <circle v-if="weatherKind === 'sun' || weatherKind === 'partly'" cx="20" cy="20" r="10" fill="url(#sw-sun)" />
          <path
            v-if="weatherKind !== 'sun'"
            d="M16 36h19a7 7 0 0 0 .8-13.95A9 9 0 0 0 18.4 19.6 6.5 6.5 0 0 0 16 36Z"
            fill="url(#sw-cloud)"
          />
          <g v-if="weatherKind === 'rain'" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round">
            <line x1="19" y1="39" x2="17" y2="44" />
            <line x1="26" y1="39" x2="24" y2="44" />
            <line x1="33" y1="39" x2="31" y2="44" />
          </g>
        </svg>
        <div class="hero-meta">
          <div class="temp-num">{{ tempC }}°</div>
          <div class="cond-sub">{{ conditionDesc }} · 体感 {{ feelsLikeC }}°</div>
        </div>
      </div>

      <div class="metrics-strip">
        <div class="metric-cell">
          <span class="m-label">湿度</span>
          <span class="m-val">{{ humidity }}</span>
        </div>
        <div class="metric-cell">
          <span class="m-label">风速</span>
          <span class="m-val">{{ windKmph }}</span>
        </div>
        <div class="metric-cell">
          <span class="m-label">紫外线</span>
          <span class="m-val">UV {{ uvIndex }}</span>
        </div>
      </div>

      <div class="hourly-strip">
        <div v-for="slot in hourly" :key="slot.time" class="hourly-cell">
          <span class="h-time">{{ slot.time }}</span>
          <span class="h-icon">{{ slot.kind === 'sun' ? '☀️' : slot.kind === 'rain' ? '🌧️' : slot.kind === 'partly' ? '⛅' : '☁️' }}</span>
          <span class="h-temp">{{ slot.temp }}</span>
        </div>
      </div>

      <p class="quote-box" title="点击切换下一句" @click="quoteIndex += 1">
        “{{ quoteText }}”
      </p>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.city-pill {
  padding: 2px 8px;
  font-size: 10.5px;
  border-radius: 999px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text);
  cursor: pointer;
}

.city-input {
  width: 74px;
  padding: 2px 6px;
  font-size: 10.5px;
  border-radius: 6px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-input-bg);
  color: var(--sw-text);
  outline: none;
}

.refresh-btn {
  border: 1px solid var(--sw-hairline);
  border-radius: 999px;
  background: transparent;
  color: var(--sw-text-muted);
  padding: 1px 7px;
  font-size: 11px;
  cursor: pointer;
}

.weather-body {
  height: 100%;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 8px;
}

.hero-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.weather-svg {
  flex-shrink: 0;
  filter: drop-shadow(0 4px 10px rgba(0, 0, 0, 0.28));
}

.temp-num {
  font-size: 30px;
  font-weight: 300;
  line-height: 1;
  font-variant-numeric: tabular-nums;
  color: var(--sw-starlight);
}

.cond-sub {
  margin-top: 4px;
  font-size: 11.5px;
  color: var(--sw-text-muted);
}

.metrics-strip {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 6px;
  padding: 6px 8px;
  border-radius: 9px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-hairline);
}

.metric-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1px;
}

.m-label {
  font-size: 10px;
  color: var(--sw-text-muted);
}

.m-val {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--sw-text);
}

.hourly-strip {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 4px;
}

.hourly-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 4px 2px;
  border-radius: 7px;
  background: var(--sw-panel-inset);
}

.h-time {
  font-size: 10px;
  color: var(--sw-text-muted);
}

.h-icon {
  font-size: 12px;
}

.h-temp {
  font-size: 11px;
  font-weight: 600;
  color: var(--sw-text);
}

.quote-box {
  margin: 0;
  font-size: 11px;
  color: var(--sw-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}
</style>
