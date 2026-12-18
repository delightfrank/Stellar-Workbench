<script setup lang="ts">
import type { ParsedBookmark } from '@/core/workspace/bookmarkImporter';

defineProps<{
  totalCount: number;
  selectedCount: number;
  search: string;
  folder: string;
  targetBoxId: string;
  folders: string[];
  targetBoxes: Array<{ id: string; label: string }>;
  filteredBookmarks: ParsedBookmark[];
  selectedUrls: Set<string>;
}>();

const emit = defineEmits<{
  'update:search': [value: string];
  'update:folder': [value: string];
  'update:targetBoxId': [value: string];
  selectAll: [];
  clearSelection: [];
  toggleSelect: [url: string];
  close: [];
  confirm: [];
}>();
</script>

<template>
  <div class="modal-mask" @click.self="emit('close')">
    <div class="modal-card" style="width: 560px; max-width: 94vw;">
      <h3>精选导入浏览器书签</h3>
      <p class="modal-hint">
        共解析 {{ totalCount }} 条书签，已选 {{ selectedCount }} 条。
      </p>
      <div style="display: flex; gap: 8px; flex-wrap: wrap;">
        <input
          :value="search"
          class="modal-input"
          type="text"
          placeholder="搜索书签标题、网址或文件夹…"
          style="flex: 1; min-width: 180px;"
          @input="emit('update:search', ($event.target as HTMLInputElement).value)"
        />
        <select
          :value="folder"
          class="batch-select"
          @change="emit('update:folder', ($event.target as HTMLSelectElement).value)"
        >
          <option value="__all__">全部文件夹</option>
          <option v-for="f in folders" :key="f" :value="f">{{ f }}</option>
        </select>
        <select
          :value="targetBoxId"
          class="batch-select"
          @change="emit('update:targetBoxId', ($event.target as HTMLSelectElement).value)"
        >
          <option v-for="b in targetBoxes" :key="b.id" :value="b.id">
            导入至：{{ b.label }}
          </option>
        </select>
      </div>
      <div style="display: flex; gap: 8px;">
        <button type="button" class="mini-pill" @click="emit('selectAll')">全选当前筛选</button>
        <button type="button" class="mini-pill" @click="emit('clearSelection')">清空勾选</button>
      </div>
      <div style="max-height: 260px; overflow-y: auto; display: flex; flex-direction: column; gap: 5px;">
        <label
          v-for="bm in filteredBookmarks.slice(0, 150)"
          :key="bm.url"
          style="display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: 8px; background: var(--sw-modal-card); cursor: pointer; font-size: 12px;"
        >
          <input
            type="checkbox"
            :checked="selectedUrls.has(bm.url)"
            @change="emit('toggleSelect', bm.url)"
          />
          <img v-if="bm.iconDataUrl" :src="bm.iconDataUrl" alt="" style="width: 16px; height: 16px; flex-shrink: 0;" />
          <span style="flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">{{ bm.title }}</span>
          <span style="opacity: 0.65; font-size: 11px; flex-shrink: 0;">{{ bm.folder }}</span>
        </label>
      </div>
      <div class="modal-actions">
        <button type="button" class="pill-btn" @click="emit('close')">取消</button>
        <button
          type="button"
          class="pill-btn primary"
          :disabled="selectedCount === 0"
          @click="emit('confirm')"
        >
          导入已选 ({{ selectedCount }})
        </button>
      </div>
    </div>
  </div>
</template>
