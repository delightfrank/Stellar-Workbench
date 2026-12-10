<script setup lang="ts">
import { ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const menuOpen = ref(false);

async function onOrbClick(): Promise<void> {
  if (menuOpen.value) {
    menuOpen.value = false;
    return;
  }
  await tauriBridge.toggleWorkbench();
}

async function onStartDrag(e: MouseEvent): Promise<void> {
  if (e.button !== 0 || !isTauriRuntime()) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().startDragging();
}

function onContextMenu(e: MouseEvent): void {
  e.preventDefault();
  menuOpen.value = !menuOpen.value;
}
</script>

<template>
  <div class="orb-stage" @contextmenu="onContextMenu">
    <button
      class="stellar-orb"
      type="button"
      title="左键唤出/收起星空工作台 · 右键快捷菜单"
      @mousedown.self="onStartDrag"
      @click="onOrbClick"
    >
      <span class="orb-star">✦</span>
    </button>

    <div v-if="menuOpen" class="orb-menu">
      <button type="button" @click="tauriBridge.toggleWorkbench(); menuOpen = false">
        唤出 / 收起
      </button>
      <button type="button" @click="tauriBridge.toggleNativeDesktopIcons(); menuOpen = false">
        原生桌面图标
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
}

.stellar-orb {
  width: 48px;
  height: 48px;
  border-radius: 50%;
  border: 1px solid rgba(148, 179, 255, 0.45);
  background: radial-gradient(circle at 32% 30%, rgba(56, 82, 160, 0.92), rgba(14, 19, 38, 0.92));
  box-shadow: 0 6px 18px rgba(6, 10, 24, 0.55);
  color: #e6efff;
  cursor: pointer;
  display: grid;
  place-items: center;
  opacity: 0.78;
  transition: opacity 140ms ease, transform 140ms ease;
}

.stellar-orb:hover {
  opacity: 1;
  transform: scale(1.04);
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
  gap: 2px;
  padding: 4px;
  border-radius: 10px;
  background: rgba(16, 22, 42, 0.95);
  border: 1px solid rgba(148, 179, 255, 0.35);
}

.orb-menu button {
  padding: 2px 4px;
  font-size: 10px;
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
