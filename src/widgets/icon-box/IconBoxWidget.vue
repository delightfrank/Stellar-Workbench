<script setup lang="ts">
import { computed, ref } from 'vue';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';

const props = defineProps<{
  widget: GridWidgetPlacement;
  items: DesktopItem[];
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  toggleCollapse: [widgetId: string];
  toggleViewMode: [widgetId: string];
  moveItem: [itemPath: string, targetWidgetId: string];
}>();

const isDragOver = ref(false);
const contextItem = ref<{ item: DesktopItem; x: number; y: number } | null>(null);

const viewMode = computed(() => props.widget.viewMode ?? 'grid');

function glyphFor(item: DesktopItem): string {
  if (item.isDir) return '📁';
  const ext = item.extension.toLowerCase();
  if (ext === 'lnk' || ext === 'exe') return '✦';
  if (ext === 'url') return '🌐';
  if (['md', 'txt', 'pdf', 'docx'].includes(ext)) return '📄';
  return '◆';
}

function onDragStart(e: DragEvent, item: DesktopItem): void {
  if (!e.dataTransfer) return;
  e.dataTransfer.setData('text/stellar-item-path', item.path);
  e.dataTransfer.effectAllowed = 'move';
}

function onDragOver(e: DragEvent): void {
  if (e.dataTransfer?.types.includes('text/stellar-item-path')) {
    e.preventDefault();
    isDragOver.value = true;
  }
}

function onDragLeave(): void {
  isDragOver.value = false;
}

function onDrop(e: DragEvent): void {
  isDragOver.value = false;
  const itemPath = e.dataTransfer?.getData('text/stellar-item-path');
  if (itemPath) {
    emit('moveItem', itemPath, props.widget.id);
  }
}

function openContextMenu(e: MouseEvent, item: DesktopItem): void {
  e.preventDefault();
  contextItem.value = { item, x: e.clientX, y: e.clientY };
}

function closeContextMenu(): void {
  contextItem.value = null;
}
</script>

<template>
  <section
    class="icon-box"
    :class="{ 'is-drag-over': isDragOver, 'is-collapsed': widget.collapsed }"
    @dragover="onDragOver"
    @dragleave="onDragLeave"
    @drop="onDrop"
    @click="closeContextMenu"
  >
    <header class="box-header">
      <div class="box-title-group">
        <span class="box-dot" :class="{ inbox: widget.isInbox }" />
        <h3 class="box-title">{{ widget.title }}</h3>
        <span class="box-count">{{ items.length }}</span>
      </div>
      <div class="box-actions">
        <button
          class="icon-btn"
          type="button"
          :title="viewMode === 'grid' ? '切换列表视图' : '切换网格视图'"
          @click.stop="emit('toggleViewMode', widget.id)"
        >
          {{ viewMode === 'grid' ? '☰' : '⊞' }}
        </button>
        <button
          class="icon-btn"
          type="button"
          :title="widget.collapsed ? '展开' : '折叠'"
          @click.stop="emit('toggleCollapse', widget.id)"
        >
          {{ widget.collapsed ? '▾' : '▴' }}
        </button>
      </div>
    </header>

    <div v-if="!widget.collapsed" class="box-body" :class="viewMode">
      <div v-if="items.length === 0" class="empty-hint">
        {{ widget.isInbox ? '桌面新增图标会自动进入这里' : '拖拽图标到此处进行收纳' }}
      </div>
      <button
        v-for="item in items"
        :key="item.path"
        class="desktop-item"
        type="button"
        draggable="true"
        :title="item.path"
        @dragstart="onDragStart($event, item)"
        @click="emit('launch', item.path, false)"
        @contextmenu="openContextMenu($event, item)"
      >
        <span class="item-glyph">{{ glyphFor(item) }}</span>
        <span class="item-name">{{ item.alias || item.name }}</span>
      </button>
    </div>

    <div
      v-if="contextItem"
      class="context-menu"
      :style="{ left: `${contextItem.x}px`, top: `${contextItem.y}px` }"
      @click.stop
    >
      <button type="button" @click="emit('launch', contextItem.item.path, false); closeContextMenu()">
        打开
      </button>
      <button type="button" @click="emit('launch', contextItem.item.path, true); closeContextMenu()">
        以管理员身份运行
      </button>
      <button type="button" @click="emit('reveal', contextItem.item.path); closeContextMenu()">
        打开文件所在位置
      </button>
    </div>
  </section>
</template>

<style scoped>
.icon-box {
  position: relative;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--sw-surface);
  backdrop-filter: blur(var(--sw-blur));
  border: 1px solid var(--sw-border);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow);
  overflow: hidden;
  transition: border-color 140ms ease, background-color 140ms ease;
}

.icon-box.is-drag-over {
  border-color: var(--sw-accent);
  background: var(--sw-surface-elevated);
}

.box-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  border-bottom: 1px solid rgba(148, 179, 255, 0.12);
}

.box-title-group {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.box-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--sw-accent);
  flex-shrink: 0;
}

.box-dot.inbox {
  background: #ffd479;
}

.box-title {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.box-count {
  padding: 1px 6px;
  font-size: 11px;
  border-radius: 999px;
  background: rgba(148, 179, 255, 0.14);
  color: var(--sw-text-muted);
}

.box-actions {
  display: flex;
  gap: 4px;
}

.icon-btn {
  width: 24px;
  height: 24px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.icon-btn:hover {
  background: var(--sw-surface-hover);
  color: var(--sw-text);
}

.box-body {
  flex: 1;
  padding: 10px;
  overflow-y: auto;
}

.box-body.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(76px, 1fr));
  grid-auto-rows: max-content;
  gap: 8px;
}

.box-body.list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.empty-hint {
  grid-column: 1 / -1;
  padding: 24px 8px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.desktop-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 8px 6px;
  border: 1px solid transparent;
  border-radius: var(--sw-radius-sm);
  background: transparent;
  cursor: pointer;
  text-align: center;
}

.box-body.list .desktop-item {
  flex-direction: row;
  justify-content: flex-start;
  padding: 6px 8px;
  text-align: left;
}

.desktop-item:hover {
  background: var(--sw-surface-hover);
  border-color: var(--sw-border);
}

.item-glyph {
  width: 28px;
  height: 28px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  font-size: 14px;
  flex-shrink: 0;
}

.box-body.list .item-glyph {
  width: 22px;
  height: 22px;
  font-size: 12px;
}

.item-name {
  width: 100%;
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  word-break: break-word;
}

.box-body.list .item-name {
  -webkit-line-clamp: 1;
}

.context-menu {
  position: fixed;
  z-index: 90;
  min-width: 160px;
  padding: 4px;
  display: flex;
  flex-direction: column;
  background: var(--sw-surface-elevated);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius-sm);
  box-shadow: var(--sw-shadow);
}

.context-menu button {
  padding: 6px 10px;
  border: none;
  border-radius: 6px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.context-menu button:hover {
  background: var(--sw-accent-soft);
}
</style>
