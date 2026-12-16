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
let timer: ReturnType<typeof setInterval> | null = null;

const isPlaying = computed(() => session.value?.status === 'Playing');

async function pollMedia(): Promise<void> {
  session.value = await tauriBridge.getMediaSession();
}

async function sendCmd(action: 'play_pause' | 'next' | 'prev'): Promise<void> {
  await tauriBridge.sendMediaCommand(action);
  setTimeout(() => {
    void pollMedia();
  }, 260);
}

function startPolling(): void {
  if (timer) return;
  void pollMedia();
  timer = setInterval(() => {
    void pollMedia();
  }, 4000);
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
    :badge="isPlaying ? '播放中' : session ? '已暂停' : '空闲'"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div class="media-body">
      <div class="vinyl-disc" :class="{ spinning: isPlaying }">
        <div class="vinyl-grooves" />
        <div class="vinyl-label">
          <span class="vinyl-hole" />
        </div>
      </div>

      <div class="media-info">
        <div class="track-title">{{ session?.title || '当前无媒体播放' }}</div>
        <div class="track-artist">
          {{ session?.artist || '打开 QQ音乐 / 网易云 / 浏览器即可同步' }}
        </div>
        <div class="track-bar">
          <div class="track-bar-fill" :class="{ active: isPlaying }" />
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
.media-body {
  height: 100%;
  display: flex;
  align-items: center;
  gap: 14px;
}

.vinyl-disc {
  position: relative;
  width: 68px;
  height: 68px;
  border-radius: 50%;
  flex-shrink: 0;
  background: radial-gradient(circle at center, #222633 0%, #0b0d14 70%, #1c202c 100%);
  border: 2px solid var(--sw-border);
  box-shadow: 0 6px 16px rgba(0, 0, 0, 0.42);
  display: grid;
  place-items: center;
  animation: vinyl-spin 6s linear infinite;
  animation-play-state: paused;
}

.vinyl-disc.spinning {
  animation-play-state: running;
}

@keyframes vinyl-spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

.vinyl-grooves {
  position: absolute;
  inset: 7px;
  border-radius: 50%;
  border: 1px dashed rgba(255, 255, 255, 0.12);
}

.vinyl-label {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: var(--sw-accent);
  display: grid;
  place-items: center;
}

.vinyl-hole {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #0b0d14;
}

.media-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.track-title {
  font-size: 13px;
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

.track-bar {
  height: 3px;
  border-radius: 999px;
  background: var(--sw-panel-inset);
  overflow: hidden;
  margin: 2px 0;
}

.track-bar-fill {
  width: 35%;
  height: 100%;
  border-radius: 999px;
  background: var(--sw-text-muted);
  opacity: 0.45;
}

.track-bar-fill.active {
  width: 68%;
  background: var(--sw-accent);
  opacity: 1;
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
