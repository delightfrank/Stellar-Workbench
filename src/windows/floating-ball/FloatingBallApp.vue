<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const menuOpen = ref(false);
const hovered = ref(false);
const dockedSide = ref<'left' | 'right'>('left');
const currentMode = ref<'desktop-pinned' | 'background-hidden'>('desktop-pinned');

let lastDragEndTime = 0;

const orbShiftClass = computed(() => {
  if (hovered.value || menuOpen.value) return 'is-revealed';
  return dockedSide.value === 'right' ? 'dock-right-hidden' : 'dock-left-hidden';
});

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
      lastDragEndTime = Date.now();
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
      dockedSide.value = await tauriBridge.snapFloatingBallToEdge();
      lastDragEndTime = Date.now();
    }
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', cleanup);
  window.addEventListener('blur', cleanup);
}

async function onOrbClick(): Promise<void> {
  if (Date.now() - lastDragEndTime < 180) {
    return;
  }
  if (menuOpen.value) {
    menuOpen.value = false;
    return;
  }
  await tauriBridge.toggleWorkbench();
}

async function toggleModeFromOrb(): Promise<void> {
  const next = currentMode.value === 'desktop-pinned' ? 'background-hidden' : 'desktop-pinned';
  currentMode.value = next;
  await tauriBridge.setWorkbenchMode(next);
  const cfg = await tauriBridge.loadConfig();
  cfg.mode = next;
  await tauriBridge.saveConfig(cfg);
  menuOpen.value = false;
}

function onContextMenu(e: MouseEvent): void {
  e.preventDefault();
  if (isTauriRuntime()) {
    void tauriBridge.showOrbContextMenu();
    return;
  }
  menuOpen.value = !menuOpen.value;
}

onMounted(async () => {
  if (isTauriRuntime()) {
    dockedSide.value = await tauriBridge.snapFloatingBallToEdge();
  }
  const cfg = await tauriBridge.loadConfig();
  currentMode.value = cfg.mode;
});
</script>

<template>
  <div
    class="orb-stage"
    @mouseenter="hovered = true"
    @mouseleave="hovered = false"
    @contextmenu="onContextMenu"
  >
    <button
      class="stellar-orb"
      :class="orbShiftClass"
      type="button"
      title="左键唤出/收起 · 拖拽贴边吸附 · 右键菜单"
      @mousedown="onPointerDown"
      @click="onOrbClick"
    >
      <span class="orb-star">✦</span>
    </button>

    <div v-if="menuOpen" class="orb-menu">
      <button type="button" @click="tauriBridge.toggleWorkbench(); menuOpen = false">
        唤出/收起
      </button>
      <button type="button" @click="toggleModeFromOrb">
        {{ currentMode === 'desktop-pinned' ? '切至隐藏' : '切至贴底' }}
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
  width: 64px;
  height: 64px;
  display: grid;
  place-items: center;
  background: transparent;
  overflow: hidden;
}

.stellar-orb {
  width: 46px;
  height: 46px;
  border-radius: 50%;
  border: 1px solid rgba(164, 194, 255, 0.52);
  background: radial-gradient(circle at 32% 30%, rgba(62, 92, 178, 0.94), rgba(14, 19, 38, 0.94));
  box-shadow: 0 6px 18px rgba(6, 10, 24, 0.55);
  color: #eef4ff;
  cursor: pointer;
  display: grid;
  place-items: center;
  opacity: 0.78;
  transition: opacity 150ms ease, transform 150ms ease;
}

.stellar-orb.dock-left-hidden {
  opacity: 0.72;
  transform: translateX(-10px);
}

.stellar-orb.dock-right-hidden {
  opacity: 0.72;
  transform: translateX(10px);
}

.stellar-orb.is-revealed,
.stellar-orb:hover {
  opacity: 1;
  transform: translateX(0) scale(1.04);
}

.orb-star {
  font-size: 18px;
  pointer-events: none;
}

.orb-menu {
  position: fixed;
  inset: 2px;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 1px;
  padding: 3px;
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
