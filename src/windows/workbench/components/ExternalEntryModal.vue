<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import ToggleSwitch from '@/core/ui/ToggleSwitch.vue';

export interface ExternalEntryDraft {
  editingPath?: string;
  path: string;
  name: string;
  isDir: boolean;
  targetBoxId: string;
  iconDataUrl: string | null;
}

const props = defineProps<{
  open: boolean;
  initialDraft: ExternalEntryDraft;
  categoryBoxes: Array<{ id: string; label: string }>;
}>();

const emit = defineEmits<{
  close: [];
  save: [draft: ExternalEntryDraft];
  toast: [message: string];
}>();

const draft = ref<ExternalEntryDraft>({ ...props.initialDraft });
const fetchingWebMeta = ref(false);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      draft.value = { ...props.initialDraft };
      fetchingWebMeta.value = false;
    }
  },
);

const isEditMode = computed(() => Boolean(draft.value.editingPath));

const isExternalUrl = computed(() => {
  const p = draft.value.path.trim();
  return p.startsWith('http://') || p.startsWith('https://');
});

async function pickPath(pickFolder: boolean): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(pickFolder);
  if (picked) {
    draft.value.path = picked;
    draft.value.isDir = pickFolder;
  }
}

async function pickCustomIcon(): Promise<void> {
  const picked = await tauriBridge.pickPathDialog(false);
  if (!picked) return;
  try {
    draft.value.iconDataUrl = await tauriBridge.readLocalImageDataUrl(picked);
  } catch (err) {
    emit('toast', `读取图标失败：${err instanceof Error ? err.message : String(err)}`);
  }
}

async function handleFetchWebMeta(): Promise<void> {
  const url = draft.value.path.trim();
  if (!isExternalUrl.value || fetchingWebMeta.value) return;
  fetchingWebMeta.value = true;
  try {
    const meta = await tauriBridge.fetchWebEntryMeta(url);
    if (!draft.value.name.trim() && meta.title) {
      draft.value.name = meta.title;
    }
    draft.value.iconDataUrl = meta.iconDataUrl ?? draft.value.iconDataUrl;
  } finally {
    fetchingWebMeta.value = false;
  }
}

function submit(): void {
  if (!draft.value.path.trim()) return;
  emit('save', { ...draft.value });
}
</script>

<template>
  <Transition name="sw-modal">
    <div v-if="open" class="ext-mask" @click.self="emit('close')">
      <div class="ext-card">
        <header class="ext-header">
          <div>
            <h3>{{ isEditMode ? '编辑外部快捷入口' : '添加外部快捷入口' }}</h3>
            <p class="ext-hint">支持任意磁盘软件/文档路径、文件夹路径或 https:// 网址（只保存引用）。</p>
          </div>
          <button class="ext-close" type="button" @click="emit('close')">
            <MinimalIcon name="close" :size="14" />
          </button>
        </header>

        <div class="ext-body">
          <div class="ext-field">
            <label class="ext-label">目标路径或网址</label>
            <input
              v-model="draft.path"
              class="ext-input"
              type="text"
              placeholder="路径或网址 (如 D:\Tools\app.exe 或 https://github.com)"
            />
            <div class="ext-actions-bar">
              <button class="ext-pill" type="button" @click="pickPath(false)">浏览文件…</button>
              <button class="ext-pill" type="button" @click="pickPath(true)">浏览文件夹…</button>
              <button
                v-if="isExternalUrl"
                class="ext-pill accent"
                type="button"
                :disabled="fetchingWebMeta"
                @click="handleFetchWebMeta"
              >
                <MinimalIcon name="globe" :size="12" />
                <span>{{ fetchingWebMeta ? '抓取中…' : '自动获取标题与图标' }}</span>
              </button>
            </div>
          </div>

          <div class="icon-preview-card">
            <div class="icon-preview-box">
              <img v-if="draft.iconDataUrl" :src="draft.iconDataUrl" alt="icon" />
              <MinimalIcon v-else :name="isExternalUrl ? 'globe' : 'image'" :size="18" class="icon-fallback" />
            </div>
            <div class="icon-preview-meta">
              <span class="icon-preview-title">入口图标</span>
              <span class="icon-preview-sub">{{ draft.iconDataUrl ? '已设置自定义/网页图标' : '默认自动提取系统或网页图标' }}</span>
            </div>
            <div class="icon-preview-btns">
              <button class="ext-pill" type="button" @click="pickCustomIcon">选择本地图标…</button>
              <button v-if="draft.iconDataUrl" class="ext-pill" type="button" @click="draft.iconDataUrl = null">
                清除
              </button>
            </div>
          </div>

          <div class="ext-field">
            <label class="ext-label">显示名称 (可选)</label>
            <input
              v-model="draft.name"
              class="ext-input"
              type="text"
              placeholder="留空则自动识别名称"
            />
          </div>

          <div class="ext-row-card">
            <span>这是文件夹</span>
            <ToggleSwitch v-model="draft.isDir" />
          </div>

          <div v-if="!isEditMode" class="ext-field">
            <label class="ext-label">放入分类盒</label>
            <select v-model="draft.targetBoxId" class="ext-input">
              <option value="">放入星尘收件箱</option>
              <option v-for="box in categoryBoxes" :key="box.id" :value="box.id">
                {{ box.label }}
              </option>
            </select>
          </div>
        </div>

        <footer class="ext-footer">
          <button class="ext-btn" type="button" @click="emit('close')">取消</button>
          <button class="ext-btn primary" type="button" @click="submit">
            {{ isEditMode ? '保存更改' : '添加入口' }}
          </button>
        </footer>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.ext-mask {
  position: fixed;
  inset: 0;
  z-index: 115;
  display: grid;
  place-items: center;
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(8px);
}

.ext-card {
  width: min(460px, 92vw);
  display: flex;
  flex-direction: column;
  background: var(--sw-card-sheen), var(--sw-surface-elevated);
  backdrop-filter: blur(24px);
  border: 1px solid var(--sw-border-strong);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  overflow: hidden;
}

.ext-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 16px 20px;
  border-bottom: 1px solid var(--sw-hairline);
}

.ext-header h3 {
  margin: 0;
  font-size: 15.5px;
  font-weight: 600;
  color: var(--sw-starlight);
}

.ext-hint {
  margin: 4px 0 0;
  font-size: 11.5px;
  color: var(--sw-text-muted);
}

.ext-close {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
  display: grid;
  place-items: center;
  cursor: pointer;
  flex-shrink: 0;
}

.ext-close:hover {
  color: var(--sw-text);
  border-color: var(--sw-border-strong);
}

.ext-body {
  padding: 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.ext-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.ext-label {
  font-size: 12px;
  font-weight: 500;
  color: var(--sw-text-muted);
}

.ext-input {
  width: 100%;
  padding: 8px 11px;
  border-radius: 9px;
  border: 1px solid var(--sw-border);
  background: var(--sw-input-bg);
  color: var(--sw-text);
  font-size: 12.5px;
  outline: none;
  box-sizing: border-box;
}

.ext-input:focus {
  border-color: var(--sw-accent);
}

.ext-actions-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 2px;
}

.ext-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 10px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text);
  cursor: pointer;
}

.ext-pill:hover {
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-hover);
}

.ext-pill.accent {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
}

.icon-preview-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border-radius: 11px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
}

.icon-preview-box {
  width: 42px;
  height: 42px;
  border-radius: 10px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  display: grid;
  place-items: center;
  flex-shrink: 0;
  overflow: hidden;
}

.icon-preview-box img {
  width: 28px;
  height: 28px;
  object-fit: contain;
}

.icon-fallback {
  color: var(--sw-text-muted);
}

.icon-preview-meta {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.icon-preview-title {
  font-size: 12px;
  font-weight: 500;
  color: var(--sw-text);
}

.icon-preview-sub {
  font-size: 11px;
  color: var(--sw-text-muted);
}

.icon-preview-btns {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}

.ext-row-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 9px 12px;
  border-radius: 10px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  font-size: 12.5px;
  color: var(--sw-text);
}

.ext-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 12px 20px;
  border-top: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
}

.ext-btn {
  padding: 7px 14px;
  font-size: 12.5px;
  font-weight: 500;
  border-radius: 9px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  color: var(--sw-text);
  cursor: pointer;
}

.ext-btn:hover {
  border-color: var(--sw-border-strong);
}

.ext-btn.primary {
  background: var(--sw-accent);
  border-color: var(--sw-accent);
  color: var(--sw-accent-contrast);
  font-weight: 600;
}
</style>
