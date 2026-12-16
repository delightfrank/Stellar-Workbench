<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { useWorkbenchVisible } from '@/core/ui/useWindowVisibility';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement, MediaSessionInfo } from '@/core/plugin-host/types';

defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const workbenchVisible = useWorkbenchVisible();
const session = ref<MediaSessionInfo | null>(null);
const livePos = ref(0);
let pollTimer: ReturnType<typeof setInterval> | null = null;
let tickTimer: ReturnType<typeof setInterval> | null = null;

const isPlaying = computed(() => session.value?.status === 'Playing');
const durationSec = computed(() => Math.max(0, session.value?.durationSec ?? 0));
const progressPct = computed(() => {
  if (durationSec.value <= 0) return isPlaying.value ? 35 : 0;
  return Math.min(100, Math.max(0, (livePos.value / durationSec.value) * 100));
});

const sourceLabel = computed(() => {
  const raw = (session.value?.sourceApp ?? '').toLowerCase();
  if (!raw) return '';
  if (raw.includes('qqmusic')) return 'QQ音乐';
  if (raw.includes('cloudmusic')) return '网易云';
  if (raw.includes('spotify')) return 'Spotify';
  if (raw.includes('msedge')) return 'Edge';
  if (raw.includes('chrome')) return 'Chrome';
  return raw.replace(/\.exe$/i, '');
});

function formatTime(sec: number): string {
  const s = Math.max(0, Math.floor(sec));
  const m = Math.floor(s / 60);
  const rem = s % 60;
  return `${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`;
}

async function pollMedia(): Promise<void> {
  const next = await tauriBridge.getMediaSession();
  session.value = next;
  if (next) {
    livePos.value = next.positionSec ?? 0;
  } else {
    livePos.value = 0;
  }
}

async function sendCmd(action: 'play_pause' | 'next' | 'prev'): Promise<void> {
  await tauriBridge.sendMediaCommand(action);
  setTimeout(() => {
    void pollMedia();
  }, 260);
}

function startPolling(): void {
  if (!pollTimer) {
    void pollMedia();
    pollTimer = setInterval(() => {
      void pollMedia();
    }, 4000);
  }
  if (!tickTimer) {
    tickTimer = setInterval(() => {
      if (isPlaying.value && durationSec.value > 0 && livePos.value < durationSec.value) {
        livePos.value = Math.min(durationSec.value, livePos.value + 1);
      }
    }, 1000);
  }
}

function stopPolling(): void {
  if (pollTimer) {
    clearInterval(pollTimer);
    pollTimer = null;
  }
  if (tickTimer) {
    clearInterval(tickTimer);
    tickTimer = null;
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
    :badge="isPlaying ? '播放中' : session ? '已暂停' : '空闲'"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <template #header-extra>
      <div v-if="sourceLabel" class="app-pill">
        <span v-if="isPlaying" class="eq-bars">
          <i /><i /><i />
        </span>
        <span>{{ sourceLabel }}</span>
      </div>
    </template>

    <div class="media-body">
      <div class="vinyl-disc" :class="{ spinning: isPlaying }">
        <div class="vinyl-grooves" />
        <div class="vinyl-center">
          <img
            v-if="session?.coverDataUrl"
            :src="session.coverDataUrl"
            alt="cover"
            class="vinyl-cover"
          />
          <div v-else class="vinyl-label-fallback" />
          <span class="vinyl-hole" />
        </div>
      </div>

      <div class="media-info">
        <div class="track-title">{{ session?.title || '当前无媒体播放' }}</div>
        <div class="track-artist">
          <template v-if="session">
            {{ session.artist || '未知歌手' }}
            <span v-if="session.album && session.album !== session.title"> · {{ session.album }}</span>
          </template>
          <template v-else>打开 QQ音乐 / 网易云 / 浏览器即可同步</template>
        </div>

        <div class="progress-wrap">
          <div class="track-bar">
            <div class="track-bar-fill" :style="{ width: `${progressPct}%` }" />
          </div>
          <div v-if="durationSec > 0" class="time-row">
            <span>{{ formatTime(livePos) }}</span>
            <span>{{ formatTime(durationSec) }}</span>
          </div>
        </div>

        <div class="transport-row">
          <button type="button" class="ctrl-btn" title="上一首" @click="sendCmd('prev')">⏮</button>
          <button type="button" class="ctrl-btn main" title="播放 / 暂停" @click="sendCmd('play_pause')">
            {{ isPlaying ? '⏸' : '▶' }}
          </button>
          <button type="button" class="ctrl-btn" title="下一首" @click="sendCmd('next')">⏭</button>
        </div>
      </div>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.app-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 7px;
  border-radius: 999px;
  font-size: 10px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-hairline);
  color: var(--sw-text-muted);
}

.eq-bars {
  display: inline-flex;
  align-items: flex-end;
  gap: 1.5px;
  height: 9px;
}

.eq-bars i {
  display: block;
  width: 2px;
  height: 4px;
  border-radius: 1px;
  background: var(--sw-accent);
  animation: eq-bounce 0.7s ease-in-out infinite alternate;
}

.eq-bars i:nth-child(2) {
  animation-delay: 0.2s;
}

.eq-bars i:nth-child(3) {
  animation-delay: 0.4s;
}

@keyframes eq-bounce {
  from { height: 3px; }
  to { height: 9px; }
}

.media-body {
  height: 100%;
  display: flex;
  align-items: center;
  gap: 14px;
}

.vinyl-disc {
  position: relative;
  width: 78px;
  height: 78px;
  border-radius: 50%;
  flex-shrink: 0;
  background: radial-gradient(circle at center, #262b38 0%, #0b0d14 68%, #1d2230 100%);
  border: 2px solid var(--sw-border-strong);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.45);
  display: grid;
  place-items: center;
  animation: vinyl-spin 8s linear infinite;
  animation-play-state: paused;
}

.vinyl-disc.spinning {
  animation-play-state: running;
}

@keyframes vinyl-spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

.vinyl-grooves {
  position: absolute;
  inset: 6px;
  border-radius: 50%;
  border: 1px dashed rgba(255, 255, 255, 0.14);
}

.vinyl-center {
  position: relative;
  width: 44px;
  height: 44px;
  border-radius: 50%;
  overflow: hidden;
  border: 1.5px solid rgba(255, 255, 255, 0.25);
  display: grid;
  place-items: center;
}

.vinyl-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.vinyl-label-fallback {
  width: 100%;
  height: 100%;
  background: var(--sw-accent);
}

.vinyl-hole {
  position: absolute;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: #0b0d14;
  border: 1.5px solid rgba(255, 255, 255, 0.5);
}

.media-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.track-title {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--sw-starlight);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.track-artist {
  font-size: 11px;
  color: var(--sw-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.progress-wrap {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin: 2px 0;
}

.track-bar {
  height: 4px;
  border-radius: 999px;
  background: var(--sw-panel-inset);
  overflow: hidden;
}

.track-bar-fill {
  height: 100%;
  border-radius: 999px;
  background: var(--sw-accent);
  transition: width 300ms linear;
}

.time-row {
  display: flex;
  justify-content: space-between;
  font-size: 10px;
  font-variant-numeric: tabular-nums;
  color: var(--sw-text-muted);
}

.transport-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ctrl-btn {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text);
  font-size: 11px;
  display: grid;
  place-items: center;
  cursor: pointer;
}

.ctrl-btn.main {
  width: 32px;
  height: 32px;
  background: var(--sw-accent);
  border-color: var(--sw-accent);
  color: var(--sw-accent-contrast);
}
</style>
