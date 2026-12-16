<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import FluentBadgeIcon from '@/core/ui/FluentBadgeIcon.vue';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import { tauriBridge } from '@/core/tauri-bridge';

interface ClipEntry {
  id: string;
  text: string;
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
const activeIndex = ref(0);
const inputRef = ref<HTMLInputElement | null>(null);

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase();
  const list = q
    ? entries.value.filter((e) => e.text.toLowerCase().includes(q))
    : entries.value;
  return list.slice(0, 30);
});

async function loadAndRefresh(): Promise<void> {
  const saved = await tauriBridge.pluginStorageGet<ClipEntry[]>('com.stellar.clipboard', 'history');
  if (saved) entries.value = saved;

  const latest = await tauriBridge.readClipboardText();
  if (latest && latest[1]?.trim()) {
    const text = latest[1];
    const idx = entries.value.findIndex((e) => e.text === text);
    if (idx >= 0) {
      const [item] = entries.value.splice(idx, 1);
      entries.value.unshift(item);
    } else {
      entries.value.unshift({ id: String(Date.now()), text, pinned: false });
    }
    if (entries.value.length > 25) {
      const pinned = entries.value.filter((e) => e.pinned);
      const unpinned = entries.value.filter((e) => !e.pinned).slice(0, Math.max(0, 25 - pinned.length));
      entries.value = [...pinned, ...unpinned];
    }
    void tauriBridge.pluginStorageSet('com.stellar.clipboard', 'history', entries.value);
  }
}

async function copyEntry(entry: ClipEntry): Promise<void> {
  await tauriBridge.writeClipboardText(entry.text);
  emit('copied', '已复制到剪贴板');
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
