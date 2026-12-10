<script setup lang="ts">
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

export type MiniToolId = 'screen-pin' | 'dev-toolbox' | 'lan-drop';

defineProps<{ widget: GridWidgetPlacement }>();

const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
  launchTool: [toolId: MiniToolId];
}>();

const MINI_TOOLS: Array<{ id: MiniToolId; icon: string; name: string; desc: string }> = [
  { id: 'screen-pin', icon: '✂', name: '屏幕贴图截屏', desc: '框选并置顶钉在桌面' },
  { id: 'dev-toolbox', icon: '🧰', name: '工程师百宝箱', desc: '取色 / 位运算 / CRC' },
  { id: 'lan-drop', icon: '📱', name: '局域网快传', desc: '手机扫码互传文件' },
];
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div class="tool-grid">
      <button
        v-for="tool in MINI_TOOLS"
        :key="tool.id"
        class="tool-tile"
        type="button"
        @click.stop="emit('launchTool', tool.id)"
      >
        <span class="tool-icon">{{ tool.icon }}</span>
        <span class="tool-name">{{ tool.name }}</span>
        <span class="tool-desc">{{ tool.desc }}</span>
      </button>
    </div>
  </WidgetCardShell>
</template>

<style scoped>
.tool-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
  gap: 8px;
}

.tool-tile {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  padding: 10px;
  border-radius: 10px;
  border: 1px solid rgba(140, 180, 255, 0.2);
  background: rgba(255, 255, 255, 0.05);
  color: #eaf0ff;
  text-align: left;
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease, transform 0.15s ease;
}

.tool-tile:hover {
  background: rgba(88, 166, 255, 0.16);
  border-color: rgba(110, 185, 255, 0.5);
  transform: translateY(-1px);
}

.tool-icon {
  font-size: 18px;
  line-height: 1;
}

.tool-name {
  font-size: 12px;
  font-weight: 600;
}

.tool-desc {
  font-size: 10px;
  color: rgba(210, 224, 255, 0.68);
  line-height: 1.3;
}
</style>
