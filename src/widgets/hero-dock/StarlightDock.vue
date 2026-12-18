<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useWorkbenchVisible } from '@/core/ui/useWindowVisibility';
import { getMoonPhaseInfo } from '@/core/ui/moonPhase';
import { pointerDragState } from '@/core/canvas/usePointerItemDrag';
import { tauriBridge } from '@/core/tauri-bridge';
import type { DesktopItem } from '@/core/plugin-host/types';

const props = defineProps<{
  items: DesktopItem[];
  pinnedPaths: string[];
  showClock: boolean;
  showDock?: boolean;
  zenMode?: boolean;
  isStellarMode?: boolean;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  togglePin: [path: string];
  removeFromDock: [path: string];
  exitZen: [];
}>();

const now = ref(new Date());
const ctxItem = ref<{ item: DesktopItem; x: number; y: number } | null>(null);
const zenFocusText = ref('');
const zenFocusDone = ref(false);
const workbenchVisible = useWorkbenchVisible();
let timer: ReturnType<typeof setInterval> | null = null;

function startClock(): void {
  if (timer) return;
  now.value = new Date();
  timer = setInterval(() => {
    now.value = new Date();
  }, 15_000);
}

function stopClock(): void {
  if (timer) {
    clearInterval(timer);
    timer = null;
  }
}

watch(workbenchVisible, (visible) => {
  if (visible) startClock();
  else stopClock();
});

function saveZenFocus(): void {
  void tauriBridge.pluginStorageSet('com.stellar.zen', 'focus', {
    text: zenFocusText.value,
    done: zenFocusDone.value,
  });
}

const isDragOver = computed(() => pointerDragState.active && pointerDragState.hoveredDock);

const timeText = computed(() => {
  const h = String(now.value.getHours()).padStart(2, '0');
  const m = String(now.value.getMinutes()).padStart(2, '0');
  return `${h}:${m}`;
});

const dateText = computed(() => {
  const days = ['周日', '周一', '周二', '周三', '周四', '周五', '周六'];
  return `${now.value.getMonth() + 1}月${now.value.getDate()}日 · ${days[now.value.getDay()]}`;
});

const moonPhase = computed(() => getMoonPhaseInfo(now.value));

function stellarArcOffset(idx: number, total: number): number {
  if (!props.isStellarMode || total <= 1) return 0;
  const t = (idx / (total - 1)) * 2 - 1; // -1 .. +1
  return Math.round((t * t - 1) * 7); // gentle -7px arc in center
}

function isPinned(path: string): boolean {
  return props.pinnedPaths.includes(path);
}

function onWindowMouseDown(e: MouseEvent): void {
  const target = e.target as HTMLElement | null;
  if (!target?.closest('.stellar-dock-menu')) {
    closeCtx();
  }
}

function openCtx(e: MouseEvent, item: DesktopItem): void {
  e.preventDefault();
  e.stopPropagation();
  const maxX = Math.max(8, window.innerWidth - 170);
  const maxY = Math.max(8, window.innerHeight - 175);
  ctxItem.value = { item, x: Math.min(e.clientX, maxX), y: Math.min(e.clientY, maxY) };
  window.addEventListener('mousedown', onWindowMouseDown);
}

function closeCtx(): void {
  ctxItem.value = null;
  window.removeEventListener('mousedown', onWindowMouseDown);
}

onMounted(async () => {
  if (workbenchVisible.value) startClock();
  const savedZen = await tauriBridge.pluginStorageGet<{ text?: string; done?: boolean }>(
    'com.stellar.zen',
    'focus',
  );
  if (savedZen) {
    zenFocusText.value = savedZen.text ?? '';
    zenFocusDone.value = Boolean(savedZen.done);
  }
});

onUnmounted(() => {
  stopClock();
  window.removeEventListener('mousedown', onWindowMouseDown);
});
</script>

<template>
  <section class="hero-stage" :class="{ 'is-zen': zenMode }" @click="ctxItem = null">
    <div v-if="showClock || zenMode" class="clock-block">
      <div class="clock-time" :class="{ 'zen-time': zenMode }">{{ timeText }}</div>
      <div class="clock-date">
        <span>{{ dateText }}</span>
        <span
          class="moon-pill"
          :title="`当前月相：${moonPhase.name}（照明度 ${moonPhase.illumination}%）`"
        >
          {{ moonPhase.emoji }} {{ moonPhase.name }}
        </span>
      </div>
    </div>

    <div v-if="zenMode" class="zen-focus-card" @click.stop>
      <button
        type="button"
        class="zen-check"
        :class="{ done: zenFocusDone }"
        @click="zenFocusDone = !zenFocusDone; saveZenFocus()"
      >
        {{ zenFocusDone ? '✓' : '' }}
      </button>
      <input
        v-model="zenFocusText"
        type="text"
        class="zen-input"
        :class="{ done: zenFocusDone }"
        placeholder="写下今日最重要的一件事…"
        @input="saveZenFocus"
      />
      <button type="button" class="zen-exit-btn" @click="emit('exitZen')">
        退出禅模式 (Esc)
      </button>
    </div>

    <div
      v-if="!zenMode && showDock !== false && items.length > 0"
      class="dock-rail"
      :class="{ 'is-drag-over': isDragOver, 'is-stellar-dock': isStellarMode }"
      data-drop-dock="true"
    >
      <svg v-if="isStellarMode" class="stellar-dock-arc" viewBox="0 0 300 20" preserveAspectRatio="none">
        <defs>
          <linearGradient id="stellarDockArcGrad" x1="0%" y1="0%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="rgba(138, 180, 255, 0)" />
            <stop offset="25%" stop-color="rgba(138, 180, 255, 0.32)" />
            <stop offset="50%" stop-color="rgba(232, 201, 138, 0.62)" />
            <stop offset="75%" stop-color="rgba(138, 180, 255, 0.32)" />
            <stop offset="100%" stop-color="rgba(138, 180, 255, 0)" />
          </linearGradient>
        </defs>
        <path d="M 10 16 Q 150 2 290 16" fill="none" stroke="url(#stellarDockArcGrad)" stroke-width="1.2" />
      </svg>
      <button
        v-for="(item, idx) in items"
        :key="item.path"
        class="dock-item"
        type="button"
        :style="isStellarMode ? { transform: `translateY(${stellarArcOffset(idx, items.length)}px)` } : undefined"
        :title="`${item.alias || item.name}${idx < 9 ? ` (Alt+${idx + 1})` : ''}`"
        @click.stop="emit('launch', item.path, false)"
        @contextmenu.stop="openCtx($event, item)"
      >
        <img
          v-if="item.iconDataUrl"
          class="dock-icon"
          :src="item.iconDataUrl"
          :alt="item.alias || item.name"
          draggable="false"
        />
        <span v-else class="dock-fallback">{{ item.isDir ? '📁' : '✦' }}</span>
        <span class="dock-label">{{ item.alias || item.name }}</span>
        <span v-if="isPinned(item.path)" class="pin-dot" />
      </button>
    </div>

    <Teleport to="body">
      <div
        v-if="ctxItem"
        class="stellar-dock-menu"
        :style="{ left: `${ctxItem.x}px`, top: `${ctxItem.y}px` }"
        @mousedown.stop
        @click.stop
      >
        <button type="button" @click="emit('launch', ctxItem.item.path, false); closeCtx()">
          打开
        </button>
        <button type="button" @click="emit('togglePin', ctxItem.item.path); closeCtx()">
          {{ isPinned(ctxItem.item.path) ? '取消星轨固定' : '固定到高频星轨' }}
        </button>
        <button type="button" @click="emit('reveal', ctxItem.item.path); closeCtx()">
          打开文件所在位置
        </button>
        <div class="dock-menu-divider" />
        <button
          type="button"
          class="danger-item"
          @click="emit('removeFromDock', ctxItem.item.path); closeCtx()"
        >
          从高频星轨移除
        </button>
      </div>
    </Teleport>
  </section>
</template>

<style scoped>
.hero-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 6px 18px 2px;
  pointer-events: none;
}

.clock-block {
  text-align: center;
  text-shadow: 0 2px 14px rgba(0, 0, 0, 0.55);
}

.clock-time {
  font-size: 56px;
  font-weight: 200;
  letter-spacing: -0.04em;
  font-variant-numeric: tabular-nums;
  line-height: 1.02;
  background: linear-gradient(180deg, var(--sw-starlight) 20%, var(--sw-text-muted) 100%);
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
  filter: drop-shadow(0 6px 18px rgba(0, 0, 0, 0.32));
}

.clock-date {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  margin-top: 8px;
  padding: 3px 12px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 500;
  letter-spacing: 0.08em;
  color: var(--sw-text-muted);
  background: var(--sw-surface);
  border: 1px solid var(--sw-hairline);
  box-shadow: var(--sw-specular);
}

.hero-stage.is-zen {
  flex: 1;
  justify-content: center;
  gap: 18px;
}

.clock-time.zen-time {
  font-size: 82px;
}

.zen-focus-card {
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 14px;
  border-radius: 999px;
  background: var(--sw-surface);
  border: 1px solid var(--sw-border);
  box-shadow: var(--sw-shadow);
}

.zen-check {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  border: 1.5px solid var(--sw-accent);
  background: transparent;
  color: #fff;
  font-size: 11px;
  display: grid;
  place-items: center;
  cursor: pointer;
}

.zen-check.done {
  background: var(--sw-accent);
}

.zen-input {
  width: min(320px, 55vw);
  border: none;
  background: transparent;
  outline: none;
  font-size: 13px;
  color: var(--sw-starlight);
}

.zen-input.done {
  text-decoration: line-through;
  opacity: 0.6;
}

.zen-exit-btn {
  padding: 4px 10px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.06);
  color: var(--sw-text-muted);
  font-size: 11px;
  cursor: pointer;
}

.dock-rail {
  position: relative;
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  max-width: min(92vw, 960px);
  padding: 8px 14px;
  border-radius: 20px;
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  box-shadow: var(--sw-dock-shadow, var(--sw-shadow)), var(--sw-specular);
  overflow-x: auto;
}

.dock-rail.is-drag-over {
  border-color: var(--sw-accent);
  background: var(--sw-surface-elevated);
}

.dock-item {
  position: relative;
  width: 68px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 6px 4px;
  border: 1px solid transparent;
  border-radius: 12px;
  background: transparent;
  cursor: pointer;
  transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), background-color 160ms ease;
}

.dock-item:hover {
  transform: translateY(-4px) scale(1.08);
  background: var(--sw-surface-hover);
  border-color: var(--sw-border);
}

.dock-icon {
  width: 40px;
  height: 40px;
  object-fit: contain;
  filter: drop-shadow(0 2px 6px rgba(0, 0, 0, 0.45));
}

.dock-fallback {
  width: 40px;
  height: 40px;
  display: grid;
  place-items: center;
  font-size: 22px;
}

.dock-label {
  width: 100%;
  font-size: 11px;
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  color: var(--sw-text);
  text-shadow: var(--sw-label-shadow);
}

.pin-dot {
  position: absolute;
  bottom: 2px;
  left: 50%;
  transform: translateX(-50%);
  width: 12px;
  height: 2.5px;
  border-radius: 999px;
  background: var(--sw-accent);
  box-shadow: 0 0 8px var(--sw-accent);
}

.stellar-dock-menu {
  position: fixed;
  z-index: 220;
  min-width: 160px;
  padding: 5px;
  display: flex;
  flex-direction: column;
  background: var(--sw-menu-bg);
  border: 1px solid var(--sw-border-strong);
  border-radius: 12px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  color: var(--sw-menu-text);
  font-size: 12.5px;
}

.stellar-dock-menu button {
  padding: 7px 10px;
  border: none;
  border-radius: 7px;
  background: transparent;
  color: var(--sw-menu-text);
  font-weight: 500;
  text-align: left;
  cursor: pointer;
}

.stellar-dock-menu button:hover {
  background: var(--sw-accent-soft);
}

.dock-menu-divider {
  height: 1px;
  margin: 4px 6px;
  background: var(--sw-hairline);
}

.stellar-dock-menu button.danger-item {
  color: var(--sw-danger);
}
.dock-rail::after {
  content: '';
  position: absolute;
  left: 16%;
  right: 16%;
  bottom: -1px;
  height: 1px;
  background: linear-gradient(90deg, transparent, var(--sw-accent), transparent);
  opacity: 0.45;
  pointer-events: none;
}

.moon-pill {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  opacity: 0.92;
}

.dock-rail.is-stellar-dock {
  background: transparent;
  border-color: transparent;
  box-shadow: none;
  backdrop-filter: none;
  padding: 8px 16px 12px;
}

.dock-rail.is-stellar-dock::after {
  display: none;
}

.stellar-dock-arc {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  width: 100%;
  height: 18px;
  pointer-events: none;
}

.dock-rail.is-stellar-dock .dock-item {
  position: relative;
  border-radius: 50%;
  background: transparent;
  border: 1px solid transparent;
}

.dock-rail.is-stellar-dock .dock-item::after {
  content: '';
  position: absolute;
  bottom: -4px;
  left: 50%;
  transform: translateX(-50%);
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: rgba(232, 201, 138, 0.8);
  box-shadow: 0 0 6px rgba(232, 201, 138, 0.85);
}

.dock-rail.is-stellar-dock .dock-item:hover {
  background: radial-gradient(circle, rgba(138, 180, 255, 0.24), transparent 72%);
  border-color: rgba(232, 201, 138, 0.45);
}
</style>
