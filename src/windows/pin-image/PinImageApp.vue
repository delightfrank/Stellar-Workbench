<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { isTauriRuntime, tauriBridge } from '@/core/tauri-bridge';

const imageUrl = ref('');
const opacity = ref(1);

async function onPointerDown(e: MouseEvent): Promise<void> {
  if (e.button !== 0 || !isTauriRuntime()) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest('.pin-toolbar')) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().startDragging();
}

async function onWheel(e: WheelEvent): Promise<void> {
  e.preventDefault();
  if (e.ctrlKey) {
    const delta = e.deltaY > 0 ? -0.08 : 0.08;
    opacity.value = Math.max(0.2, Math.min(1, Number((opacity.value + delta).toFixed(2))));
    return;
  }
  if (!isTauriRuntime()) return;
  const { getCurrentWindow, LogicalSize } = await import('@tauri-apps/api/window');
  const win = getCurrentWindow();
  const factor = e.deltaY > 0 ? 0.92 : 1.08;
  const size = await win.innerSize();
  const dpr = window.devicePixelRatio || 1;
  const w = Math.max(100, Math.round((size.width / dpr) * factor));
  const h = Math.max(80, Math.round((size.height / dpr) * factor));
  await win.setSize(new LogicalSize(w, h));
}

function saveImage(): void {
  if (!imageUrl.value) return;
  const a = document.createElement('a');
  a.href = imageUrl.value;
  a.download = `stellar-pin-${Date.now()}.png`;
  a.click();
}

async function closePin(): Promise<void> {
  if (!isTauriRuntime()) return;
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  await getCurrentWindow().close();
}

onMounted(async () => {
  if (isTauriRuntime()) {
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    const label = getCurrentWindow().label;
    const data = await tauriBridge.takePinImage(label);
    if (data) imageUrl.value = data;
  }
});
</script>

<template>
  <div
    class="pin-stage"
    :style="{ opacity }"
    @mousedown="onPointerDown"
    @wheel="onWheel"
  >
    <img v-if="imageUrl" :src="imageUrl" class="pin-img" alt="Pinned Reference" draggable="false" />
    <div class="pin-toolbar">
      <span class="pin-hint">滚轮缩放 · Ctrl+滚轮调透明</span>
      <button type="button" @click="saveImage">保存</button>
      <button type="button" class="close" @click="closePin">✕</button>
    </div>
  </div>
</template>

<style scoped>
:global(html),
:global(body),
:global(#pin-app) {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: transparent;
}

.pin-stage {
  position: relative;
  width: 100%;
  height: 100%;
  border: 2px solid rgba(138, 180, 255, 0.72);
  border-radius: 8px;
  box-sizing: border-box;
  overflow: hidden;
  cursor: grab;
  background: #0b1020;
}

.pin-stage:active {
  cursor: grabbing;
}

.pin-img {
  width: 100%;
  height: 100%;
  object-fit: contain;
  display: block;
}

.pin-toolbar {
  position: absolute;
  top: 6px;
  right: 6px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  border-radius: 999px;
  background: rgba(12, 18, 36, 0.86);
  border: 1px solid rgba(180, 206, 255, 0.35);
  color: #eef4ff;
  font-size: 11px;
  opacity: 0;
  transition: opacity 150ms ease;
}

.pin-stage:hover .pin-toolbar {
  opacity: 1;
}

.pin-hint {
  opacity: 0.75;
}

.pin-toolbar button {
  border: none;
  border-radius: 6px;
  padding: 2px 7px;
  background: rgba(138, 180, 255, 0.25);
  color: #eef4ff;
  cursor: pointer;
  font-size: 11px;
}

.pin-toolbar button.close:hover {
  background: rgba(255, 133, 148, 0.45);
}
</style>
