<script setup lang="ts">
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

defineProps<{
  widget: GridWidgetPlacement;
  badge?: string;
}>();

const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

function onHeaderMouseDown(e: MouseEvent, widgetId: string): void {
  if (e.button !== 0) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest('.widget-actions') || target?.closest('button')) return;
  emit('startMove', widgetId, e);
}

function onCardMouseMove(e: MouseEvent): void {
  const el = e.currentTarget as HTMLElement | null;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  el.style.setProperty('--star-mx', `${e.clientX - rect.left}px`);
  el.style.setProperty('--star-my', `${e.clientY - rect.top}px`);
}
</script>

<template>
  <section class="widget-shell" :class="{ 'is-collapsed': widget.collapsed }" @mousemove="onCardMouseMove">
    <header
      class="widget-header"
      title="按住标题栏可拖动位置"
      @mousedown="onHeaderMouseDown($event, widget.id)"
    >
      <div class="widget-title-group">
        <span
          class="widget-dot"
          :style="widget.accentColor ? { background: widget.accentColor } : undefined"
        />
        <h3 class="widget-title">{{ widget.title }}</h3>
        <span v-if="badge" class="widget-badge">{{ badge }}</span>
      </div>
      <div class="widget-actions">
        <slot name="header-extra" />
        <button
          class="icon-btn"
          type="button"
          :title="widget.collapsed ? '展开' : '折叠'"
          @click.stop="emit('toggleCollapse', widget.id)"
        >
          <MinimalIcon :name="widget.collapsed ? 'chevron-down' : 'chevron-up'" :size="13" />
        </button>
        <button
          class="icon-btn danger"
          type="button"
          title="移除组件"
          @click.stop="emit('deleteWidget', widget.id)"
        >
          <MinimalIcon name="close" :size="13" />
        </button>
      </div>
    </header>

    <div v-if="!widget.collapsed" class="widget-body">
      <slot />
    </div>

    <div
      v-if="!widget.collapsed"
      class="resize-handle"
      title="拖拽调整组件大小"
      @mousedown.stop.prevent="emit('startResize', widget.id, $event)"
    />
  </section>
</template>

<style scoped>
.widget-shell {
  position: relative;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--sw-card-sheen), var(--sw-surface);
  border: 1px solid var(--sw-border);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow), var(--sw-specular);
  overflow: hidden;
  transition: border-color 180ms var(--sw-ease), box-shadow 180ms var(--sw-ease);
}

.widget-shell:hover {
  border-color: var(--sw-border-strong);
}

.widget-shell::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  padding: 1px;
  pointer-events: none;
  opacity: 0;
  background: radial-gradient(
    220px circle at var(--star-mx, 50%) var(--star-my, 50%),
    rgba(168, 212, 255, 0.72),
    transparent 60%
  );
  -webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
  -webkit-mask-composite: xor;
  mask-composite: exclude;
  transition: opacity 200ms ease;
  z-index: 2;
}

.widget-shell::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  pointer-events: none;
  opacity: 0;
  background: radial-gradient(
    260px circle at var(--star-mx, 50%) var(--star-my, 50%),
    rgba(138, 180, 255, 0.08),
    transparent 65%
  );
  transition: opacity 220ms ease;
  z-index: 0;
}

.widget-shell:hover::before,
.widget-shell:hover::after {
  opacity: 1;
}

.widget-shell.is-collapsed {
  height: 44px;
}

.widget-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 40px;
  padding: 8px 14px;
  border-bottom: 1px solid var(--sw-hairline);
  cursor: grab;
}

.widget-header:active {
  cursor: grabbing;
}

.widget-title-group {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.widget-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--sw-accent);
  box-shadow: 0 0 8px var(--sw-accent);
  flex-shrink: 0;
}

.widget-title {
  margin: 0;
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: -0.01em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.widget-badge {
  padding: 1px 6px;
  font-size: 10px;
  border-radius: 999px;
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
}

.widget-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  opacity: 0;
  transition: opacity 160ms ease;
}

.widget-shell:hover .widget-actions {
  opacity: 1;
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
  color: var(--sw-starlight);
}

.icon-btn.danger:hover {
  color: var(--sw-danger);
}

.widget-body {
  flex: 1;
  min-height: 0;
  padding: 10px 12px;
  overflow-y: auto;
}

.resize-handle {
  position: absolute;
  right: 0;
  bottom: 0;
  width: 20px;
  height: 20px;
  cursor: nwse-resize;
  display: flex;
  align-items: flex-end;
  justify-content: flex-end;
  padding: 5px;
}

.resize-handle::after {
  content: '';
  width: 7px;
  height: 7px;
  border-right: 2px solid rgba(180, 206, 255, 0.4);
  border-bottom: 2px solid rgba(180, 206, 255, 0.4);
  border-bottom-right-radius: 3px;
  opacity: 0;
  transition: opacity 160ms ease;
}

.widget-shell:hover .resize-handle::after {
  opacity: 0.65;
}
</style>
