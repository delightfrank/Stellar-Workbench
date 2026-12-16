<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import FluentBadgeIcon from '@/core/ui/FluentBadgeIcon.vue';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import { tauriBridge } from '@/core/tauri-bridge';

interface ClipEntry {
  id: string;
  kind?: 'text' | 'image';
  text: string;
  imagePath?: string;
  thumbDataUrl?: string;
  pinned: boolean;
}

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  close: [];
  copied: [message: string];
}>();

const entries = ref<ClipEntry[]>([]);
const query = ref('');
const kindFilter = ref<'all' | 'text' | 'image'>('all');
const activeIndex = ref(0);
const inputRef = ref<HTMLInputElement | null>(null);

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase();
  const list = entries.value.filter((e) => {
    const isImg = e.kind === 'image';
    if (kindFilter.value === 'image' && !isImg) return false;
    if (kindFilter.value === 'text' && isImg) return false;
    if (!q) return true;
    return (e.text || '').toLowerCase().includes(q);
  });
  return list.slice(0, 30);
});

async function loadAndRefresh(): Promise<void> {
  const saved = await tauriBridge.pluginStorageGet<ClipEntry[]>('com.stellar.clipboard', 'history');
  if (saved) entries.value = saved;

  const img = await tauriBridge.readClipboardImage();
  if (img) {
    const idx = entries.value.findIndex((e) => e.kind === 'image' && e.imagePath === img.filePath);
    if (idx >= 0) {
      const [item] = entries.value.splice(idx, 1);
      entries.value.unshift(item);
    } else {
      entries.value.unshift({
        id: String(Date.now()),
        kind: 'image',
        text: `截图 #${img.seq}`,
        imagePath: img.filePath,
        thumbDataUrl: img.thumbDataUrl,
        pinned: false,
      });
    }
  } else {
    const latest = await tauriBridge.readClipboardText();
    if (latest && latest[1]?.trim()) {
      const text = latest[1];
      const idx = entries.value.findIndex((e) => e.kind !== 'image' && e.text === text);
      if (idx >= 0) {
        const [item] = entries.value.splice(idx, 1);
        entries.value.unshift(item);
      } else {
        entries.value.unshift({ id: String(Date.now()), kind: 'text', text, pinned: false });
      }
    }
  }

  if (entries.value.length > 25) {
    const pinned = entries.value.filter((e) => e.pinned);
    const unpinned = entries.value.filter((e) => !e.pinned).slice(0, Math.max(0, 25 - pinned.length));
    entries.value = [...pinned, ...unpinned];
  }
  void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
}

async function copyEntry(entry: ClipEntry): Promise<void> {
  if (entry.kind === 'image' && entry.imagePath) {
    await tauriBridge.writeClipboardImage(entry.imagePath);
    emit('copied', '已将图片回填到剪贴板');
  } else {
    await tauriBridge.writeClipboardText(entry.text);
    emit('copied', '已复制到剪贴板');
  }
  emit('close');
}

function togglePin(entry: ClipEntry): void {
  entry.pinned = !entry.pinned;
  void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
}

function onKeydown(e: KeyboardEvent): void {
  const len = filtered.value.length;
  if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (len > 0) activeIndex.value = (activeIndex.value + 1) % len;
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (len > 0) activeIndex.value = (activeIndex.value - 1 + len) % len;
  } else if (e.key === 'Enter') {
    e.preventDefault();
    const target = filtered.value[activeIndex.value];
    if (target) void copyEntry(target);
  } else if (e.key === 'Escape') {
    e.preventDefault();
    emit('close');
  }
}

watch(
  () => props.open,
  async (val) => {
    if (val) {
      activeIndex.value = 0;
      query.value = '';
      await loadAndRefresh();
      await nextTick();
      inputRef.value?.focus();
    }
  },
);
</script>

<template>
  <Transition name="sw-modal">
    <div v-if="open" class="qp-mask" @click.self="emit('close')">
      <div class="qp-card" @keydown="onKeydown">
        <header class="qp-header">
          <div class="qp-title-wrap">
            <FluentBadgeIcon name="clipboard" :size="18" />
            <span class="qp-title">快捷剪贴板历史</span>
            <kbd class="qp-kbd">Alt+V</kbd>
          </div>
          <button class="qp-close" type="button" @click="emit('close')">
            <MinimalIcon name="close" :size="14" />
          </button>
        </header>

        <div class="qp-search-row">
          <MinimalIcon name="search" :size="14" class="qp-search-icon" />
          <input
            ref="inputRef"
            v-model="query"
            class="qp-input"
            type="text"
            placeholder="筛选历史剪贴板片段…"
          />
          <div class="qp-filter-pills">
            <button
              v-for="tab in ([['all', '全部'], ['text', '文本'], ['image', '图片']] as const)"
              :key="tab[0]"
              type="button"
              class="qp-filter-pill"
              :class="{ active: kindFilter === tab[0] }"
              @click="kindFilter = tab[0]; activeIndex = 0"
            >
              {{ tab[1] }}
            </button>
          </div>
        </div>

        <div class="qp-list">
          <div v-if="filtered.length === 0" class="qp-empty">
            暂无匹配的剪贴板记录
          </div>
          <div
            v-for="(item, idx) in filtered"
            :key="item.id"
            class="qp-row"
            :class="{ active: idx === activeIndex }"
            @mouseenter="activeIndex = idx"
            @click="copyEntry(item)"
          >
            <img
              v-if="item.kind === 'image' && item.thumbDataUrl"
              :src="item.thumbDataUrl"
              alt="clip"
              class="qp-thumb"
            />
            <div class="qp-text">{{ item.text }}</div>
            <button
              type="button"
              class="qp-pin-btn"
              :class="{ pinned: item.pinned }"
              :title="item.pinned ? '取消固定' : '星标固定'"
              @click.stop="togglePin(item)"
            >
              {{ item.pinned ? '★' : '☆' }}
            </button>
          </div>
        </div>

        <footer class="qp-footer">
          <span>共 {{ entries.length }} 条记录</span>
          <span>↑↓ 选择 · Enter 复制 · Esc 关闭</span>
        </footer>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.qp-mask {
  position: fixed;
  inset: 0;
  z-index: 125;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 12vh;
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(10px);
}

.qp-card {
  width: min(560px, 92vw);
  max-height: 74vh;
  display: flex;
  flex-direction: column;
  background: var(--sw-card-sheen), var(--sw-surface-elevated);
  backdrop-filter: blur(24px);
  border: 1px solid var(--sw-border-strong);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  overflow: hidden;
}

.qp-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 13px 16px;
  border-bottom: 1px solid var(--sw-hairline);
}

.qp-title-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
}

.qp-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--sw-starlight);
}

.qp-kbd {
  padding: 2px 6px;
  font-size: 10.5px;
  border-radius: 5px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
}

.qp-close {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
  display: grid;
  place-items: center;
  cursor: pointer;
}

.qp-search-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 16px;
  border-bottom: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
}

.qp-search-icon {
  color: var(--sw-text-muted);
}

.qp-input {
  flex: 1;
  border: none;
  background: transparent;
  color: var(--sw-text);
  font-size: 13px;
  outline: none;
}

.qp-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.qp-empty {
  padding: 28px 12px;
  text-align: center;
  color: var(--sw-text-muted);
  font-size: 12.5px;
}

.qp-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 9px 12px;
  border-radius: 9px;
  border: 1px solid transparent;
  cursor: pointer;
}

.qp-row.active {
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
  box-shadow: inset 3px 0 0 var(--sw-accent);
}

.qp-text {
  flex: 1;
  min-width: 0;
  font-size: 12.5px;
  color: var(--sw-text);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  word-break: break-all;
}

.qp-thumb {
  width: 64px;
  height: 44px;
  object-fit: cover;
  border-radius: 6px;
  border: 1px solid var(--sw-modal-border);
  flex-shrink: 0;
}

.qp-filter-pills {
  display: inline-flex;
  gap: 4px;
  flex-shrink: 0;
}

.qp-filter-pill {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-modal-border);
  background: transparent;
  color: var(--sw-modal-sub);
  cursor: pointer;
}

.qp-filter-pill.active {
  background: var(--sw-accent);
  border-color: var(--sw-accent);
  color: var(--sw-accent-contrast);
  font-weight: 600;
}

.qp-pin-btn {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  font-size: 14px;
  cursor: pointer;
  flex-shrink: 0;
}

.qp-pin-btn.pinned {
  color: #fbbf24;
}

.qp-footer {
  display: flex;
  justify-content: space-between;
  padding: 8px 16px;
  font-size: 11px;
  color: var(--sw-text-muted);
  background: var(--sw-panel-inset);
  border-top: 1px solid var(--sw-hairline);
}
</style>
