<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const menuOpen = ref(false);
const dockedSide = ref<'left' | 'right'>('right');
const isIdle = ref(false);
const isHovered = ref(false);

let lastDragEndTime = 0;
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
  if (e.button !== 0 || !isTauriRuntime()) return;
  const downX = e.screenX;
  const downY = e.screenY;

  const cleanup = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', cleanup);
    window.removeEventListener('blur', cleanup);
  };

  const onMove = async (moveEv: MouseEvent) => {
    const dist = Math.hypot(moveEv.screenX - downX, moveEv.screenY - downY);
    if (dist > 5) {
      cleanup();
      isIdle.value = false;
      clearIdleTimer();
      lastDragEndTime = Date.now();
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
      lastDragEndTime = Date.now();
      dockedSide.value = await tauriBridge.snapFloatingBallToEdge();
      scheduleIdle();
    }
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', cleanup);
  window.addEventListener('blur', cleanup);
}

async function onOrbClick(): Promise<void> {
  if (Date.now() - lastDragEndTime < 200) {
    return;
  }
  if (menuOpen.value) {
    menuOpen.value = false;
    return;
  }
  await tauriBridge.toggleWorkbench();
}

function onContextMenu(e: MouseEvent): void {
  e.preventDefault();
  if (isTauriRuntime()) {
    void tauriBridge.showOrbContextMenu();
    return;
  }
  menuOpen.value = !menuOpen.value;
}

onMounted(() => {
  scheduleIdle();
});

onUnmounted(() => {
  clearIdleTimer();
});
</script>

<template>
  <div
    class="orb-stage"
    :class="[
      `dock-${dockedSide}`,
      { 'is-idle': isIdle && !isHovered && !menuOpen },
    ]"
    @mouseenter="onStageEnter"
    @mouseleave="onStageLeave"
    @contextmenu="onContextMenu"
  >
    <button
      class="stellar-orb"
      type="button"
      title="左键显示/隐藏工作台 · 按住自由拖动并贴边 · 右键快捷菜单"
      @mousedown="onPointerDown"
      @click="onOrbClick"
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
  background: transparent;
  overflow: hidden;
  transition: transform 260ms cubic-bezier(0.22, 1, 0.36, 1), opacity 260ms ease;
}

.orb-stage.is-idle.dock-right {
  transform: translateX(22px);
  opacity: 0.38;
}

.orb-stage.is-idle.dock-left {
  transform: translateX(-22px);
  opacity: 0.38;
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
  opacity: 0.92;
  transition: opacity 150ms ease, transform 150ms ease, border-color 150ms ease;
}

.stellar-orb:hover {
  opacity: 1;
  transform: scale(1.06);
  border-color: rgba(210, 228, 255, 0.85);
}

.stellar-orb:active {
  transform: scale(0.96);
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
