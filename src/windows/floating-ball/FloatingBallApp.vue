<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';
import type { OrbStylePreset } from '@/core/plugin-host/types';

const menuOpen = ref(false);
const dockedSide = ref<'left' | 'right'>('right');
const orbStyle = ref<OrbStylePreset>('orb');
const cpuPercent = ref(0);
const isIdle = ref(false);
const isHovered = ref(false);

let idleTimer: ReturnType<typeof setTimeout> | null = null;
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

function clearIdleTimer(): void {
  if (idleTimer) {
    clearTimeout(idleTimer);
    idleTimer = null;
  }
}

function scheduleIdle(): void {
  clearIdleTimer();
  idleTimer = setTimeout(() => {
    if (!isHovered.value && !menuOpen.value) {
      isIdle.value = true;
    }
  }, 2200);
}

function onStageEnter(): void {
  isHovered.value = true;
  isIdle.value = false;
  clearIdleTimer();
}

function onStageLeave(): void {
  isHovered.value = false;
  scheduleIdle();
}

function onPointerDown(e: MouseEvent): void {
  if (e.button !== 0) return;
  if ((e.target as HTMLElement | null)?.closest('.orb-menu')) return;
  isIdle.value = false;
  clearIdleTimer();

  const downX = e.screenX;
  const downY = e.screenY;
  let didDrag = false;

  const cleanup = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
    window.removeEventListener('blur', onBlur);
  };

  const onMove = async (moveEv: MouseEvent) => {
    const dist = Math.hypot(moveEv.screenX - downX, moveEv.screenY - downY);
    if (dist > 6) {
      didDrag = true;
      cleanup();
      if (isTauriRuntime()) {
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        await getCurrentWindow().startDragging();
        dockedSide.value = await tauriBridge.snapFloatingBallToEdge();
      }
      isHovered.value = false;
      scheduleIdle();
    }
  };

  const onUp = () => {
    cleanup();
    if (!didDrag) {
      if (menuOpen.value) {
        menuOpen.value = false;
      } else {
        void tauriBridge.toggleWorkbench();
      }
    }
    scheduleIdle();
  };

  const onBlur = () => {
    cleanup();
    scheduleIdle();
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
  window.addEventListener('blur', onBlur);
}

function onContextMenu(e: MouseEvent): void {
  e.preventDefault();
  isIdle.value = false;
  clearIdleTimer();
  if (isTauriRuntime()) {
    void tauriBridge.showOrbContextMenu();
    scheduleIdle();
    return;
  }
  menuOpen.value = !menuOpen.value;
}

onMounted(async () => {
  const cfg = await tauriBridge.loadConfig();
  if (cfg.orbSide === 'left' || cfg.orbSide === 'right') {
    dockedSide.value = cfg.orbSide;
  } else if (typeof cfg.orbX === 'number') {
    dockedSide.value = cfg.orbX < window.screen.availWidth / 2 ? 'left' : 'right';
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
  document.addEventListener('pointerleave', onStageLeave);
  window.addEventListener('blur', onStageLeave);
  scheduleIdle();
});

onUnmounted(() => {
  clearIdleTimer();
  stopCpuPolling();
  document.removeEventListener('pointerleave', onStageLeave);
  window.removeEventListener('blur', onStageLeave);
  if (unlistenConfig) unlistenConfig();
});
</script>

<template>
  <div class="orb-stage" :class="`dock-${dockedSide}`">
    <div
      class="orb-hitbox"
      :class="`dock-${dockedSide}`"
      @mouseenter="onStageEnter"
      @mouseleave="onStageLeave"
      @mousedown="onPointerDown"
      @contextmenu="onContextMenu"
    >
      <button
        class="stellar-orb"
        type="button"
        :class="[
          `dock-${dockedSide}`,
          `style-${orbStyle}`,
          { 'is-idle': isIdle && !isHovered && !menuOpen },
        ]"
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
  </div>
</template>

<style scoped>
.orb-stage {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  background: transparent;
  overflow: hidden;
}

.orb-stage.dock-right {
  justify-content: flex-end;
}

.orb-stage.dock-left {
  justify-content: flex-start;
}

.orb-hitbox {
  width: 58px;
  height: 58px;
  display: flex;
  align-items: center;
  background: rgba(10, 14, 30, 0.012);
  cursor: pointer;
  overflow: hidden;
}

.orb-hitbox.dock-right {
  justify-content: flex-end;
  padding-right: 4px;
}

.orb-hitbox.dock-left {
  justify-content: flex-start;
  padding-left: 4px;
}

.stellar-orb {
  width: 48px;
  height: 48px;
  border-radius: 50%;
  border: 1.5px solid rgba(176, 204, 255, 0.58);
  background: radial-gradient(
    circle at 32% 28%,
    rgba(96, 134, 232, 0.94),
    rgba(20, 28, 56, 0.94) 68%,
    rgba(10, 14, 30, 0.96)
  );
  box-shadow:
    inset 0 1px 2px rgba(255, 255, 255, 0.35),
    0 4px 14px rgba(10, 18, 42, 0.55);
  color: #f3f7ff;
  cursor: pointer;
  display: grid;
  place-items: center;
  opacity: 0.94;
  position: relative;
  transition: transform 240ms cubic-bezier(0.22, 1, 0.36, 1), opacity 240ms ease, border-color 150ms ease;
}

.stellar-orb.style-pill {
  width: 18px;
  height: 52px;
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

.orb-hitbox.dock-right .stellar-orb.is-idle {
  transform: translateX(26px);
  opacity: 0.5;
}

.orb-hitbox.dock-left .stellar-orb.is-idle {
  transform: translateX(-26px);
  opacity: 0.5;
}

.orb-hitbox.dock-right .stellar-orb.style-pill.is-idle {
  transform: translateX(8px);
}

.orb-hitbox.dock-left .stellar-orb.style-pill.is-idle {
  transform: translateX(-8px);
}

.orb-hitbox:hover .stellar-orb,
.stellar-orb:hover {
  opacity: 1;
  transform: translateX(0) scale(1);
  border-color: rgba(210, 228, 255, 0.9);
}

.stellar-orb:active {
  transform: translateX(0) scale(0.96);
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
