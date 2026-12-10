<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const menuOpen = ref(false);
const hovered = ref(false);
const dockedSide = ref<'left' | 'right'>('left');
const currentMode = ref<'desktop-pinned' | 'background-hidden'>('desktop-pinned');

let downX = 0;
let downY = 0;
let didDrag = false;

const orbShiftClass = computed(() => {
  if (hovered.value || menuOpen.value) return 'is-revealed';
  return dockedSide.value === 'right' ? 'dock-right-hidden' : 'dock-left-hidden';
});

async function onPointerDown(e: MouseEvent): Promise<void> {
  if (e.button !== 0) return;
  downX = e.screenX;
  downY = e.screenY;
  didDrag = false;

  if (!isTauriRuntime()) return;

  const onMove = async (moveEv: MouseEvent) => {
    const dist = Math.hypot(moveEv.screenX - downX, moveEv.screenY - downY);
    if (dist > 4 && !didDrag) {
      didDrag = true;
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
      dockedSide.value = await tauriBridge.snapFloatingBallToEdge();
    }
  };

  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
}

async function onOrbClick(): Promise<void> {
  if (didDrag) {
    didDrag = false;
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
      title="左键唤出/收起 · 拖拽贴边吸附 · 右键快捷菜单"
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
  border: 1px solid rgba(148, 179, 255, 0.45);
  background: radial-gradient(circle at 32% 30%, rgba(56, 82, 160, 0.92), rgba(14, 19, 38, 0.92));
  box-shadow: 0 6px 18px rgba(6, 10, 24, 0.55);
  color: #e6efff;
  cursor: pointer;
  display: grid;
  place-items: center;
  opacity: 0.85;
  transition: opacity 160ms ease, transform 160ms ease;
}

.stellar-orb.dock-left-hidden {
  opacity: 0.45;
  transform: translateX(-20px);
}

.stellar-orb.dock-right-hidden {
  opacity: 0.45;
  transform: translateX(20px);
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
