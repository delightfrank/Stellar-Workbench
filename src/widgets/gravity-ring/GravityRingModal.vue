<script setup lang="ts">
import { computed } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';

const props = defineProps<{
  paths: string[];
}>();

const emit = defineEmits<{
  close: [];
  addFiles: [paths: string[]];
  removeFile: [path: string];
  clearAll: [];
  copyAll: [];
  launchFile: [path: string];
}>();

const nodes = computed(() => {
  const list = props.paths.slice(0, 10);
  const total = list.length;
  return list.map((p, idx) => {
    const angle = (idx / Math.max(1, total)) * Math.PI * 2 - Math.PI / 2;
    const x = 50 + Math.cos(angle) * 37;
    const y = 50 + Math.sin(angle) * 37;
    const name = p.split(/[\\/]/).filter(Boolean).pop() || p;
    return { path: p, name, x, y };
  });
});

async function pickAndAdd(): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(false);
  if (picked) {
    emit('addFiles', [picked]);
  }
}
</script>

<template>
  <div class="modal-mask" @click.self="emit('close')">
    <div class="gravity-card" @click.stop>
      <header class="gravity-head">
        <div>
          <h3>✦ 引力星环 · 跨软件文件中转站</h3>
          <p>暂存不同目录文件，切到微信/浏览器一键复制粘贴发送（Alt+G）</p>
        </div>
        <button type="button" class="close-btn" @click="emit('close')">✕</button>
      </header>

      <div class="gravity-ring-stage">
        <svg class="gravity-svg" viewBox="0 0 100 100" preserveAspectRatio="none">
          <circle cx="50" cy="50" r="37" fill="none" stroke="rgba(138, 180, 255, 0.3)" stroke-width="0.5" stroke-dasharray="2 2.2" />
          <line
            v-for="n in nodes"
            :key="n.path"
            x1="50"
            y1="50"
            :x2="n.x"
            :y2="n.y"
            stroke="rgba(232, 201, 138, 0.25)"
            stroke-width="0.4"
          />
        </svg>

        <button
          type="button"
          class="gravity-core"
          :title="paths.length > 0 ? '点击释放并清空星环' : '点击吸入文件'"
          @click="paths.length > 0 ? emit('clearAll') : pickAndAdd()"
        >
          <strong>{{ paths.length }}</strong>
          <span>{{ paths.length > 0 ? '释放星环' : '空轨道' }}</span>
        </button>

        <div
          v-for="n in nodes"
          :key="n.path"
          class="gravity-node"
          :style="{ left: `${n.x}%`, top: `${n.y}%` }"
          :title="n.path"
        >
          <button type="button" class="gn-open" @click="emit('launchFile', n.path)">
            📄 {{ n.name }}
          </button>
          <button type="button" class="gn-del" title="移出星环" @click="emit('removeFile', n.path)">✕</button>
        </div>
      </div>

      <footer class="gravity-actions">
        <button type="button" class="pill-btn" @click="pickAndAdd">+ 吸入文件</button>
        <button
          type="button"
          class="pill-btn primary"
          :disabled="paths.length === 0"
          @click="emit('copyAll')"
        >
          一键复制全部文件 ({{ paths.length }})
        </button>
      </footer>
    </div>
  </div>
</template>

<style scoped>
.gravity-card {
  width: 460px;
  max-width: 94vw;
  padding: 18px;
  border-radius: 18px;
  background: var(--sw-modal-bg);
  border: 1px solid rgba(138, 180, 255, 0.32);
  box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  color: var(--sw-modal-text);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.gravity-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}

.gravity-head h3 {
  margin: 0;
  font-size: 15px;
}

.gravity-head p {
  margin: 4px 0 0;
  font-size: 11.5px;
  color: var(--sw-modal-muted);
}

.gravity-ring-stage {
  position: relative;
  height: 270px;
  border-radius: 14px;
  background: radial-gradient(circle at 50% 50%, rgba(138, 180, 255, 0.12), rgba(10, 14, 26, 0.55));
  border: 1px solid var(--sw-modal-border);
  overflow: hidden;
}

.gravity-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.gravity-core {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  width: 78px;
  height: 78px;
  border-radius: 50%;
  border: 1px solid rgba(232, 201, 138, 0.55);
  background: radial-gradient(circle, rgba(138, 180, 255, 0.25), rgba(14, 20, 38, 0.88));
  color: var(--sw-modal-text);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  box-shadow: 0 0 22px rgba(138, 180, 255, 0.24);
}

.gravity-core strong {
  font-size: 20px;
  color: #e8c98a;
}

.gravity-core span {
  font-size: 10.5px;
  opacity: 0.85;
}

.gravity-node {
  position: absolute;
  transform: translate(-50%, -50%);
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px 8px;
  border-radius: 999px;
  background: var(--sw-modal-card);
  border: 1px solid rgba(138, 180, 255, 0.35);
  max-width: 140px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
}

.gn-open {
  border: none;
  background: transparent;
  color: var(--sw-modal-text);
  font-size: 11px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
  padding: 0;
}

.gn-del {
  border: none;
  background: transparent;
  color: var(--sw-modal-muted);
  font-size: 10px;
  cursor: pointer;
  padding: 0 2px;
}

.gravity-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
