<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';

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
  <div v-if="open" class="modal-mask" @click.self="emit('close')">
    <div class="modal-card">
      <h3>{{ isEditMode ? '编辑外部快捷入口' : '添加外部快捷入口' }}</h3>
      <p class="modal-hint">支持任意磁盘软件/文档路径、文件夹路径或 https:// 网址（只保存引用）。</p>
      <input
        v-model="draft.path"
        class="modal-input"
        type="text"
        placeholder="路径或网址 (如 D:\Tools\app.exe 或 https://github.com)"
      />
      <div class="browse-row">
        <button class="mini-pill" type="button" @click="pickPath(false)">浏览文件…</button>
        <button class="mini-pill" type="button" @click="pickPath(true)">浏览文件夹…</button>
        <button class="mini-pill" type="button" @click="pickCustomIcon">选择本地图标…</button>
        <button
          v-if="isExternalUrl"
          class="mini-pill"
          type="button"
          :disabled="fetchingWebMeta"
          @click="handleFetchWebMeta"
        >
          {{ fetchingWebMeta ? '抓取中…' : '自动获取标题与图标' }}
        </button>
        <img
          v-if="draft.iconDataUrl"
          :src="draft.iconDataUrl"
          alt="favicon"
          style="width: 20px; height: 20px; border-radius: 4px; object-fit: contain;"
        />
        <button
          v-if="draft.iconDataUrl"
          class="mini-pill"
          type="button"
          @click="draft.iconDataUrl = null"
        >
          清除
        </button>
      </div>
      <input
        v-model="draft.name"
        class="modal-input"
        type="text"
        placeholder="显示名称 (可选)"
      />
      <label class="setting-row">
        <span>这是文件夹</span>
        <input v-model="draft.isDir" type="checkbox" />
      </label>
      <select v-if="!isEditMode" v-model="draft.targetBoxId" class="modal-input">
        <option value="">放入星尘收件箱</option>
        <option v-for="box in categoryBoxes" :key="box.id" :value="box.id">
          {{ box.label }}
        </option>
      </select>
      <div class="modal-actions">
        <button class="pill-btn" type="button" @click="emit('close')">取消</button>
        <button class="pill-btn primary" type="button" @click="submit">
          {{ isEditMode ? '保存' : '添加' }}
        </button>
      </div>
    </div>
  </div>
</template>
