<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { ScreenCaptureResult } from '@/core/plugin-host/types';

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const snapshot = ref<ScreenCaptureResult | null>(null);
const error = ref('');
const dragging = ref(false);
const startX = ref(0);
const startY = ref(0);
const curX = ref(0);
const curY = ref(0);

const selectionRect = computed(() => {
  const x = Math.min(startX.value, curX.value);
  const y = Math.min(startY.value, curY.value);
  const width = Math.abs(curX.value - startX.value);
  const height = Math.abs(curY.value - startY.value);
  return { x, y, width, height };
});

async function initCapture() {
  error.value = '';
  snapshot.value = null;
  dragging.value = false;
  try {
    snapshot.value = await tauriBridge.captureScreenSnapshot();
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err);
  }
}

watch(
  () => props.visible,
  (val) => {
    if (val) {
      void initCapture();
    } else {
      snapshot.value = null;
    }
  },
);

function onMouseDown(e: MouseEvent) {
  if (!snapshot.value) return;
  dragging.value = true;
  startX.value = e.clientX;
  startY.value = e.clientY;
  curX.value = e.clientX;
  curY.value = e.clientY;
}

function onMouseMove(e: MouseEvent) {
  if (!dragging.value) return;
  curX.value = e.clientX;
  curY.value = e.clientY;
}

async function onMouseUp() {
  if (!dragging.value || !snapshot.value) return;
  dragging.value = false;
  const rect = selectionRect.value;
  if (rect.width < 12 || rect.height < 12) {
    return;
  }

  const snap = snapshot.value;
  const img = new Image();
  img.src = snap.dataUrl;
  await new Promise<void>((resolve) => {
    img.onload = () => resolve();
    img.onerror = () => resolve();
  });

  const scaleX = snap.width / Math.max(1, window.innerWidth);
  const scaleY = snap.height / Math.max(1, window.innerHeight);
  const sx = Math.round(rect.x * scaleX);
  const sy = Math.round(rect.y * scaleY);
  const sw = Math.max(1, Math.round(rect.width * scaleX));
  const sh = Math.max(1, Math.round(rect.height * scaleY));

  const canvas = document.createElement('canvas');
  canvas.width = sw;
  canvas.height = sh;
  const ctx = canvas.getContext('2d');
  if (ctx) {
    ctx.drawImage(img, sx, sy, sw, sh, 0, 0, sw, sh);
    const croppedDataUrl = canvas.toDataURL('image/png');
    await tauriBridge.createPinWindow(
      croppedDataUrl,
      rect.x,
      rect.y,
      Math.round(rect.width),
      Math.round(rect.height),
    );
  }
  emit('close');
}

function handleKeydown(e: KeyboardEvent) {
  if (!props.visible) return;
  if (e.key === 'Escape') {
    e.preventDefault();
    emit('close');
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="props.visible"
      class="crop-overlay"
      @mousedown="onMouseDown"
      @mousemove="onMouseMove"
      @mouseup="onMouseUp"
    >
      <img v-if="snapshot" :src="snapshot.dataUrl" class="crop-bg" draggable="false" />
      <div class="crop-mask" />
      <div
        v-if="dragging || selectionRect.width > 0"
        class="crop-box"
        :style="{
          left: `${selectionRect.x}px`,
          top: `${selectionRect.y}px`,
          width: `${selectionRect.width}px`,
          height: `${selectionRect.height}px`,
        }"
      />
      <div class="crop-tip">
        <span v-if="error">{{ error }}</span>
        <span v-else>拖拽框选区域生成置顶贴图，按 Esc 取消</span>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.crop-overlay {
  position: fixed;
  inset: 0;
  z-index: 9500;
  cursor: crosshair;
  user-select: none;
}

.crop-bg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.crop-mask {
  position: absolute;
  inset: 0;
  background: rgba(4, 8, 18, 0.35);
}

.crop-box {
  position: absolute;
  border: 2px solid #6ec1ff;
  background: rgba(110, 193, 255, 0.12);
  box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.25);
  pointer-events: none;
}

.crop-tip {
  position: fixed;
  top: 16px;
  left: 50%;
  transform: translateX(-50%);
  padding: 6px 14px;
  border-radius: 999px;
  background: rgba(12, 18, 34, 0.9);
  border: 1px solid rgba(130, 175, 255, 0.4);
  color: #eaf0ff;
  font-size: 12px;
  pointer-events: none;
}
</style>
