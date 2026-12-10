<script setup lang="ts">
import { computed, ref } from 'vue';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';

const props = defineProps<{
  widget: GridWidgetPlacement;
  items: DesktopItem[];
  newPaths?: Set<string>;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  toggleCollapse: [widgetId: string];
  toggleViewMode: [widgetId: string];
  moveItem: [itemPath: string, targetWidgetId: string];
  renameBox: [widgetId: string, title: string];
  deleteBox: [widgetId: string];
  smartOrganize: [];
  editAlias: [item: DesktopItem];
  returnToInbox: [itemPath: string];
  removeExternal: [itemPath: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const isDragOver = ref(false);
const editingTitle = ref(false);
const titleDraft = ref('');
const contextItem = ref<{ item: DesktopItem; x: number; y: number } | null>(null);

const viewMode = computed(() => props.widget.viewMode ?? 'grid');

function glyphFor(item: DesktopItem): string {
  if (item.isDir) return '📁';
  const ext = item.extension.toLowerCase();
  if (ext === 'lnk' || ext === 'exe') return '✦';
  if (ext === 'url' || isHttpUrl(item.path)) return '🌐';
  if (['md', 'txt', 'pdf', 'docx'].includes(ext)) return '📄';
  return '◆';
}

function isHttpUrl(path: string): boolean {
  return path.startsWith('http://') || path.startsWith('https://');
}

function isNewItem(path: string): boolean {
  return Boolean(props.newPaths?.has(path));
}

function startRename(): void {
  if (props.widget.isInbox) return;
  titleDraft.value = props.widget.title;
  editingTitle.value = true;
}

function commitRename(): void {
  if (!editingTitle.value) return;
  editingTitle.value = false;
  const trimmed = titleDraft.value.trim();
  if (trimmed && trimmed !== props.widget.title) {
    emit('renameBox', props.widget.id, trimmed);
  }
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
  const maxX = Math.max(8, window.innerWidth - 188);
  const maxY = Math.max(8, window.innerHeight - 190);
  contextItem.value = {
    item,
    x: Math.min(e.clientX, maxX),
    y: Math.min(e.clientY, maxY),
  };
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
        <span
          class="drag-grip"
          title="按住拖拽移动位置"
          @mousedown.stop.prevent="emit('startMove', widget.id, $event)"
        >
          ⋮⋮
        </span>
        <span class="box-dot" :class="{ inbox: widget.isInbox }" />
        <input
          v-if="editingTitle"
          v-model="titleDraft"
          class="title-input"
          type="text"
          autofocus
          @blur="commitRename"
          @keydown.enter="commitRename"
          @keydown.esc="editingTitle = false"
        />
        <h3
          v-else
          class="box-title"
          :title="widget.isInbox ? widget.title : '双击重命名分类盒'"
          @dblclick="startRename"
        >
          {{ widget.title }}
        </h3>
        <span class="box-count">{{ items.length }}</span>
      </div>
      <div class="box-actions">
        <button
          v-if="widget.isInbox && items.length > 0"
          class="mini-action-btn"
          type="button"
          title="按自动分流规则整理收件箱"
          @click.stop="emit('smartOrganize')"
        >
          一键整理
        </button>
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
        <button
          v-if="!widget.isInbox"
          class="icon-btn danger"
          type="button"
          title="删除分类盒（图标自动回流收件箱，不删原文件）"
          @click.stop="emit('deleteBox', widget.id)"
        >
          ✕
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
        <span v-if="isNewItem(item.path)" class="new-badge" title="新发现图标">NEW</span>
        <span class="item-glyph">
          <img
            v-if="item.iconDataUrl"
            class="item-icon-img"
            :src="item.iconDataUrl"
            :alt="item.alias || item.name"
            loading="lazy"
          />
          <template v-else>{{ glyphFor(item) }}</template>
        </span>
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
      <button
        v-if="!isHttpUrl(contextItem.item.path)"
        type="button"
        @click="emit('launch', contextItem.item.path, true); closeContextMenu()"
      >
        以管理员身份运行
      </button>
      <button
        v-if="!isHttpUrl(contextItem.item.path)"
        type="button"
        @click="emit('reveal', contextItem.item.path); closeContextMenu()"
      >
        打开文件所在位置
      </button>
      <button type="button" @click="emit('editAlias', contextItem.item); closeContextMenu()">
        设置显示别名
      </button>
      <button
        v-if="!widget.isInbox"
        type="button"
        @click="emit('returnToInbox', contextItem.item.path); closeContextMenu()"
      >
        移回星尘收件箱
      </button>
      <button
        v-if="contextItem.item.source === 'external_ref'"
        class="danger-item"
        type="button"
        @click="emit('removeExternal', contextItem.item.path); closeContextMenu()"
      >
        移除外部入口
      </button>
    </div>

    <div
      v-if="!widget.collapsed"
      class="resize-handle"
      title="拖拽调整分类盒大小"
      @mousedown.stop.prevent="emit('startResize', widget.id, $event)"
    />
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
  flex: 1;
}

.box-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--sw-accent);
  flex-shrink: 0;
}

.drag-grip {
  color: var(--sw-text-muted);
  font-size: 12px;
  letter-spacing: -1px;
  cursor: grab;
  padding: 2px 3px;
  border-radius: 4px;
}

.drag-grip:hover {
  color: var(--sw-text);
  background: var(--sw-surface-hover);
}

.resize-handle {
  position: absolute;
  right: 3px;
  bottom: 3px;
  width: 12px;
  height: 12px;
  cursor: nwse-resize;
  border-right: 2px solid rgba(148, 179, 255, 0.35);
  border-bottom: 2px solid rgba(148, 179, 255, 0.35);
  border-bottom-right-radius: 4px;
  opacity: 0.65;
}

.resize-handle:hover {
  opacity: 1;
  border-color: var(--sw-accent);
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

.title-input {
  width: 140px;
  padding: 2px 6px;
  font-size: 12px;
  border-radius: 6px;
  border: 1px solid var(--sw-accent);
  background: rgba(8, 12, 24, 0.72);
  outline: none;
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
  align-items: center;
  gap: 4px;
}

.mini-action-btn {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  cursor: pointer;
}

.mini-action-btn:hover {
  border-color: var(--sw-accent);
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

.icon-btn.danger:hover {
  color: var(--sw-danger);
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
  position: relative;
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

.new-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  padding: 0 4px;
  font-size: 9px;
  font-weight: 700;
  border-radius: 999px;
  background: rgba(255, 212, 121, 0.9);
  color: #101628;
}

.item-glyph {
  width: 32px;
  height: 32px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  font-size: 15px;
  flex-shrink: 0;
  overflow: hidden;
}

.item-icon-img {
  width: 28px;
  height: 28px;
  object-fit: contain;
  pointer-events: none;
}

.box-body.list .item-glyph {
  width: 24px;
  height: 24px;
  font-size: 12px;
}

.box-body.list .item-icon-img {
  width: 20px;
  height: 20px;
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
  min-width: 172px;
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

.context-menu button.danger-item {
  color: var(--sw-danger);
}
</style>
