<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';
import type { OrbStylePreset } from '@/core/plugin-host/types';

const menuOpen = ref(false);
const dockedSide = ref<'left' | 'right'>('right');
const orbStyle = ref<OrbStylePreset>('orb');
const cpuPercent = ref(0);
const isTucked = ref(false);
const isDragging = ref(false);

let leaveWatcher: ReturnType<typeof setInterval> | null = null;
let leaveIdleTicks = 0;
let mountTuckTimer: ReturnType<typeof setTimeout> | null = null;
let cpuTimer: ReturnType<typeof setInterval> | null = null;
let unlistenConfig: (() => void) | null = null;

const cpuDash = computed(() => {
  const c = 2 * Math.PI * 20;
  const pct = Math.max(0, Math.min(100, cpuPercent.value)) / 100;
  return `${(c * pct).toFixed(1)} ${c.toFixed(1)}`;
});

function startCpuPolling(): void {
  if (cpuTimer) return;
  const poll = async () => {
    const m = await tauriBridge.getSystemMetrics();
    cpuPercent.value = Math.round(m.cpuPercent);
  };
  void poll();
  cpuTimer = setInterval(() => {
    void poll();
  }, 3000);
}

function stopCpuPolling(): void {
  if (cpuTimer) {
    clearInterval(cpuTimer);
    cpuTimer = null;
  }
}

watch(orbStyle, (val) => {
  if (val === 'cpu-ring') startCpuPolling();
  else stopCpuPolling();
});

function stopLeaveWatcher(): void {
  if (leaveWatcher) {
    clearInterval(leaveWatcher);
    leaveWatcher = null;
  }
  leaveIdleTicks = 0;
}

function startLeaveWatcher(): void {
  if (leaveWatcher) return;
  leaveIdleTicks = 0;
  leaveWatcher = setInterval(async () => {
    if (isDragging.value || menuOpen.value) {
      leaveIdleTicks = 0;
      return;
    }
    const over = await tauriBridge.isCursorOverOrb();
    if (over) {
      leaveIdleTicks = 0;
    } else {
      leaveIdleTicks += 1;
      if (leaveIdleTicks >= 8) {
        stopLeaveWatcher();
        if (!isTucked.value) {
          isTucked.value = true;
          dockedSide.value = await tauriBridge.setOrbDockState(true, false);
        }
      }
    }
  }, 200);
}

async function ensureExpanded(): Promise<void> {
  if (mountTuckTimer) {
    clearTimeout(mountTuckTimer);
    mountTuckTimer = null;
  }
  if (isTucked.value) {
    isTucked.value = false;
    dockedSide.value = await tauriBridge.setOrbDockState(false, false);
  }
  startLeaveWatcher();
}

function onPointerEnter(): void {
  void ensureExpanded();
}

let activePointerId: number | null = null;
let dragOffsetX = 0;
let dragOffsetY = 0;
let downScreenX = 0;
let downScreenY = 0;
let rafPending = false;

async function onPointerDown(e: PointerEvent): Promise<void> {
  if (e.button !== 0) return;
  if ((e.target as HTMLElement | null)?.closest('.orb-menu')) return;

  activePointerId = e.pointerId;
  downScreenX = e.screenX;
  downScreenY = e.screenY;
  isDragging.value = false;
  (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);

  if (mountTuckTimer) {
    clearTimeout(mountTuckTimer);
    mountTuckTimer = null;
  }

  if (isTauriRuntime()) {
    const [cx, cy, wx, wy] = await tauriBridge.getOrbDragAnchor();
    dragOffsetX = cx - wx;
    dragOffsetY = cy - wy;
  }
}

function onPointerMove(e: PointerEvent): void {
  if (activePointerId !== e.pointerId) return;
  if (!isDragging.value) {
    const dist = Math.hypot(e.screenX - downScreenX, e.screenY - downScreenY);
    if (dist <= 5) return;
    isDragging.value = true;
    isTucked.value = false;
    stopLeaveWatcher();
  }
  if (!rafPending && isTauriRuntime()) {
    rafPending = true;
    requestAnimationFrame(() => {
      rafPending = false;
      if (isDragging.value) {
        void tauriBridge.moveOrbToCursor(dragOffsetX, dragOffsetY);
      }
    });
  }
}

let toggleBusy = false;
async function handleToggleClick(): Promise<void> {
  if (toggleBusy) return;
  toggleBusy = true;
  try {
    await tauriBridge.toggleWorkbench();
  } finally {
    setTimeout(() => {
      toggleBusy = false;
    }, 180);
  }
}

async function onPointerUp(e: PointerEvent): Promise<void> {
  if (activePointerId !== e.pointerId) return;
  activePointerId = null;
  try {
    (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
  } catch {
    // Ignore if already released
  }

  if (isDragging.value) {
    isDragging.value = false;
    isTucked.value = false;
    dockedSide.value = await tauriBridge.setOrbDockState(false, true);
    startLeaveWatcher();
  } else {
    if (menuOpen.value) {
      menuOpen.value = false;
    } else {
      await ensureExpanded();
      void handleToggleClick();
    }
  }
}

function onContextMenu(e: MouseEvent): void {
  e.preventDefault();
  if (isTauriRuntime()) {
    void tauriBridge.showOrbContextMenu();
    startLeaveWatcher();
    return;
  }
  menuOpen.value = !menuOpen.value;
}

onMounted(async () => {
  const cfg = await tauriBridge.loadConfig();
  if (cfg.orbSide === 'left' || cfg.orbSide === 'right') {
    dockedSide.value = cfg.orbSide;
  }
  if (cfg.orbStyle) {
    orbStyle.value = cfg.orbStyle;
  }
  unlistenConfig = await tauriBridge.onConfigUpdated((next) => {
    if (next.orbStyle) orbStyle.value = next.orbStyle;
    if (next.orbSide === 'left' || next.orbSide === 'right') {
      dockedSide.value = next.orbSide;
    }
  });
  mountTuckTimer = setTimeout(async () => {
    const over = await tauriBridge.isCursorOverOrb();
    if (!over && !isDragging.value && !menuOpen.value) {
      isTucked.value = true;
      dockedSide.value = await tauriBridge.setOrbDockState(true, false);
    } else {
      startLeaveWatcher();
    }
  }, 2000);
});

onUnmounted(() => {
  if (mountTuckTimer) clearTimeout(mountTuckTimer);
  stopLeaveWatcher();
  stopCpuPolling();
  if (unlistenConfig) unlistenConfig();
});
</script>

<template>
  <div
    class="orb-stage"
    @pointerenter="onPointerEnter"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @contextmenu="onContextMenu"
  >
    <button
      class="stellar-orb"
      type="button"
      :class="[`dock-${dockedSide}`, `style-${orbStyle}`, { 'is-tucked': isTucked }]"
      title="左键显示/隐藏工作台 · 按住自由拖动并贴边 · 右键快捷菜单"
    >
      <template v-if="orbStyle === 'cpu-ring'">
        <svg viewBox="0 0 48 48" class="cpu-svg">
          <circle cx="24" cy="24" r="20" class="cpu-bg" />
          <circle cx="24" cy="24" r="20" class="cpu-fg" :stroke-dasharray="cpuDash" />
        </svg>
        <span class="cpu-text">{{ cpuPercent }}%</span>
      </template>
      <span v-else-if="orbStyle === 'pill'" class="pill-bar" />
      <svg v-else class="orb-svg" viewBox="0 0 32 32" aria-hidden="true">
        <ellipse
          cx="16"
          cy="16"
          rx="12"
          ry="4.2"
          transform="rotate(-28 16 16)"
          fill="none"
          stroke="rgba(138, 200, 255, 0.72)"
          stroke-width="1.35"
        />
        <path
          d="M16 5.5 Q16.8 15.2 26.5 16 Q16.8 16.8 16 26.5 Q15.2 16.8 5.5 16 Q15.2 15.2 16 5.5 Z"
          fill="#eef6ff"
        />
      </svg>
    </button>

    <div v-if="menuOpen" class="orb-menu">
      <button type="button" @click="tauriBridge.toggleWorkbench(); menuOpen = false">
        显示/隐藏
      </button>
      <button type="button" @click="tauriBridge.toggleNativeDesktopIcons(); menuOpen = false">
        原生图标
      </button>
      <button type="button" @click="tauriBridge.quitApp()">退出</button>
    </div>
  </div>
</template>

<style scoped>
.orb-stage {
  width: 100%;
  height: 100%;
  padding: 4px;
  display: grid;
  place-items: center;
  background: transparent;
  cursor: pointer;
  touch-action: none;
}

.stellar-orb {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  border: 1.5px solid rgba(176, 204, 255, 0.62);
  background: radial-gradient(
    circle at 32% 28%,
    rgba(96, 134, 232, 0.94),
    rgba(20, 28, 56, 0.94) 68%,
    rgba(10, 14, 30, 0.96)
  );
  box-shadow: inset 0 1px 2px rgba(255, 255, 255, 0.35);
  color: #f3f7ff;
  cursor: pointer;
  display: grid;
  place-items: center;
  opacity: 0.96;
  position: relative;
  transition: opacity 220ms ease, border-color 150ms ease, transform 140ms ease;
}

.stellar-orb.is-tucked {
  opacity: 0.54;
}

.orb-stage:hover .stellar-orb {
  opacity: 1;
  border-color: rgba(210, 228, 255, 0.92);
}

.orb-stage:active .stellar-orb {
  transform: scale(0.95);
}

.stellar-orb.style-pill {
  width: 20px;
  height: 100%;
  border-radius: 999px;
}

.pill-bar {
  width: 4px;
  height: 22px;
  border-radius: 999px;
  background: rgba(210, 228, 255, 0.88);
  box-shadow: 0 0 8px rgba(138, 180, 255, 0.75);
}

.cpu-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}

.cpu-bg {
  fill: none;
  stroke: rgba(180, 206, 255, 0.16);
  stroke-width: 3;
}

.cpu-fg {
  fill: none;
  stroke: #8ab4ff;
  stroke-width: 3;
  stroke-linecap: round;
  transition: stroke-dasharray 300ms ease;
}

.cpu-text {
  font-size: 10.5px;
  font-weight: 600;
  pointer-events: none;
}

.orb-svg {
  width: 26px;
  height: 26px;
  pointer-events: none;
  filter: drop-shadow(0 0 6px rgba(138, 196, 255, 0.65));
}

.orb-menu {
  position: fixed;
  inset: 2px;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 2px;
  padding: 4px;
  border-radius: 10px;
  background: rgba(16, 22, 42, 0.95);
  border: 1px solid rgba(148, 179, 255, 0.35);
}

.orb-menu button {
  padding: 2px 3px;
  font-size: 10px;
  line-height: 1.2;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: #eef3ff;
  cursor: pointer;
}

.orb-menu button:hover {
  background: rgba(122, 162, 255, 0.22);
}
</style>
