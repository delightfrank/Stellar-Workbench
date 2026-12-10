<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const menuOpen = ref(false);
const dockedSide = ref<'left' | 'right'>('right');
const isIdle = ref(false);
const isHovered = ref(false);

let idleTimer: ReturnType<typeof setTimeout> | null = null;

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
  }, 3000);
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
  }
  scheduleIdle();
});

onUnmounted(() => {
  clearIdleTimer();
});
</script>

<template>
  <div
    class="orb-stage"
    @mouseenter="onStageEnter"
    @mouseleave="onStageLeave"
    @contextmenu="onContextMenu"
  >
    <button
      class="stellar-orb"
      type="button"
      :class="[
        `dock-${dockedSide}`,
        { 'is-idle': isIdle && !isHovered && !menuOpen },
      ]"
      title="左键显示/隐藏工作台 · 按住自由拖动并贴边 · 右键快捷菜单"
      @mousedown="onPointerDown"
    >
      <span class="orb-star">✦</span>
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
  width: 68px;
  height: 68px;
  display: grid;
  place-items: center;
  /* Non-zero alpha keeps the entire 68x68 hit-test zone clickable in transparent WebView2 */
  background: rgba(10, 14, 30, 0.012);
  overflow: hidden;
  cursor: pointer;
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
  transition: transform 240ms cubic-bezier(0.22, 1, 0.36, 1), opacity 240ms ease, border-color 150ms ease;
}

.stellar-orb.is-idle.dock-right {
  transform: translateX(14px);
  opacity: 0.52;
}

.stellar-orb.is-idle.dock-left {
  transform: translateX(-14px);
  opacity: 0.52;
}

.stellar-orb:hover {
  opacity: 1;
  transform: translateX(0) scale(1.06);
  border-color: rgba(210, 228, 255, 0.85);
}

.stellar-orb:active {
  transform: translateX(0) scale(0.96);
}

.orb-star {
  font-size: 19px;
  line-height: 1;
  pointer-events: none;
  text-shadow: 0 0 8px rgba(178, 208, 255, 0.75);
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
