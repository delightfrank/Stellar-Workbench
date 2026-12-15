<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import type { FilePreviewData } from '@/core/plugin-host/types';

const props = defineProps<{
  path: string | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const loading = ref(false);
const error = ref('');
const preview = ref<FilePreviewData | null>(null);

async function loadPreview(targetPath: string | null) {
  if (!targetPath) {
    preview.value = null;
    error.value = '';
    return;
  }
  loading.value = true;
  error.value = '';
  try {
    preview.value = await tauriBridge.previewFileQuick(targetPath);
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err);
    preview.value = null;
  } finally {
    loading.value = false;
  }
}

watch(
  () => props.path,
  (val) => {
    void loadPreview(val);
  },
  { immediate: true },
);

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(2)} MB`;
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`;
}

function handleKeydown(e: KeyboardEvent) {
  if (!props.path) return;
  if (e.code === 'Space' || e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    emit('close');
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown, true);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown, true);
});
</script>

<template>
  <Teleport to="body">
    <div v-if="path" class="ql-backdrop" @click.self="emit('close')">
      <div class="ql-card">
        <header class="ql-header">
          <div class="ql-title-wrap">
            <span class="ql-badge">QuickLook</span>
            <h3 class="ql-title" :title="path">{{ preview?.name || path }}</h3>
          </div>
          <div class="ql-actions">
            <button
              v-if="path"
              class="ql-btn"
              @click="tauriBridge.launchItem(path, false)"
            >
              打开
            </button>
            <button class="ql-btn ql-close" @click="emit('close')">✕</button>
          </div>
        </header>

        <div v-if="loading" class="ql-state">正在读取预览...</div>
        <div v-else-if="error" class="ql-state ql-error">{{ error }}</div>
        <div v-else-if="preview" class="ql-body">
          <div class="ql-meta">
            <span>类型: {{ preview.kind }}</span>
            <span>大小: {{ formatSize(preview.sizeBytes) }}</span>
          </div>

          <div v-if="preview.kind === 'image' && preview.imageDataUrl" class="ql-image-wrap">
            <img :src="preview.imageDataUrl" :alt="preview.name" class="ql-image" />
          </div>

          <pre v-else-if="preview.kind === 'text'" class="ql-text">{{ preview.textContent }}</pre>

          <div v-else-if="preview.kind === 'dir'" class="ql-dir">
            <div v-if="!preview.dirEntries?.length" class="ql-state">空文件夹</div>
            <div v-else class="ql-dir-list">
              <div v-for="(entry, idx) in preview.dirEntries" :key="idx" class="ql-dir-item">
                {{ entry.isDir ? '📁 ' : '📄 ' }}{{ entry.name }}
              </div>
            </div>
          </div>

          <div v-else class="ql-state">
            不支持直接预览此二进制文件，可点击右上角「打开」使用默认程序打开。
          </div>
        </div>

        <footer class="ql-footer">按 Space 或 Esc 关闭预览</footer>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.ql-backdrop {
  position: fixed;
  inset: 0;
  z-index: 9000;
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(8px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.ql-card {
  width: min(820px, 92vw);
  max-height: 84vh;
  background: rgba(16, 22, 42, 0.96);
  border: 1px solid rgba(130, 170, 255, 0.3);
  border-radius: 14px;
  box-shadow: 0 24px 60px rgba(0, 0, 0, 0.65);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  color: #e8efff;
}

.ql-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  gap: 12px;
}

.ql-title-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.ql-badge {
  font-size: 11px;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(88, 166, 255, 0.2);
  color: #7cc4ff;
  border: 1px solid rgba(88, 166, 255, 0.35);
  flex-shrink: 0;
}

.ql-title {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ql-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.ql-btn {
  padding: 4px 10px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: rgba(255, 255, 255, 0.08);
  color: var(--sw-text);
  font-size: 12px;
  cursor: pointer;
}

.ql-btn:hover {
  background: rgba(255, 255, 255, 0.16);
}

.ql-body {
  padding: 14px 16px;
  overflow: auto;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.ql-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.ql-image-wrap {
  display: flex;
  justify-content: center;
  align-items: center;
  background: rgba(0, 0, 0, 0.28);
  border-radius: 10px;
  padding: 12px;
}

.ql-image {
  max-width: 100%;
  max-height: 56vh;
  object-fit: contain;
  border-radius: 6px;
}

.ql-text {
  margin: 0;
  padding: 12px;
  border-radius: 10px;
  background: rgba(7, 11, 22, 0.85);
  border: 1px solid rgba(255, 255, 255, 0.08);
  font-family: Consolas, 'Cascadia Code', monospace;
  font-size: 12px;
  line-height: 1.5;
  white-space: pre-wrap;
  word-break: break-all;
  max-height: 54vh;
  overflow: auto;
}

.ql-dir-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 6px;
}

.ql-dir-item {
  padding: 6px 10px;
  border-radius: 6px;
  background: rgba(255, 255, 255, 0.05);
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ql-state {
  padding: 28px 16px;
  text-align: center;
  color: var(--sw-text-muted);
  font-size: 13px;
}

.ql-error {
  color: var(--sw-danger);
}

.ql-footer {
  padding: 8px 16px;
  font-size: 11px;
  color: var(--sw-text-muted);
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  text-align: right;
}
</style>
