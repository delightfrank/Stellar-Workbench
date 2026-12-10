<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import WidgetCardShell from '@/core/plugin-host/WidgetCardShell.vue';
import { pluginActionBus } from '@/core/plugin-host/actionBus';
import { createStellarSDK } from '@/core/plugin-host/sdk';
import { tauriBridge } from '@/core/tauri-bridge';
import type { GridWidgetPlacement } from '@/core/plugin-host/types';

const props = defineProps<{ widget: GridWidgetPlacement }>();
const emit = defineEmits<{
  toggleCollapse: [widgetId: string];
  deleteWidget: [widgetId: string];
  startMove: [widgetId: string, event: MouseEvent];
  startResize: [widgetId: string, event: MouseEvent];
}>();

const containerRef = ref<HTMLElement | null>(null);
const loadError = ref<string | null>(null);

onMounted(async () => {
  try {
    const plugins = await tauriBridge.listExternalPlugins();
    const meta = plugins.find((p) => p.id === props.widget.pluginId);
    if (!meta) {
      loadError.value = `未在 plugins/ 目录找到插件 ${props.widget.pluginId}`;
      return;
    }
    const code = await tauriBridge.loadExternalPluginCode(meta.id);
    const blob = new Blob([code], { type: 'text/javascript' });
    const url = URL.createObjectURL(blob);
    try {
      const mod = (await import(/* @vite-ignore */ url)) as {
        mount?: (el: HTMLElement, sdk: unknown) => Promise<void> | void;
      };
      if (typeof mod.mount !== 'function') {
        throw new Error('插件入口未导出 mount(container, sdk) 函数');
      }
      const sdk = createStellarSDK(meta.id, meta.permissions, {
        pluginName: meta.name,
        agentTools: meta.agentTools,
      });
      if (containerRef.value) {
        await mod.mount(containerRef.value, sdk);
      }
    } finally {
      URL.revokeObjectURL(url);
    }
  } catch (err) {
    loadError.value = err instanceof Error ? err.message : String(err);
  }
});

onUnmounted(() => {
  pluginActionBus.unregisterByPlugin(props.widget.pluginId);
});
</script>

<template>
  <WidgetCardShell
    :widget="widget"
    badge="外部插件"
    @toggle-collapse="emit('toggleCollapse', $event)"
    @delete-widget="emit('deleteWidget', $event)"
    @start-move="(id, ev) => emit('startMove', id, ev)"
    @start-resize="(id, ev) => emit('startResize', id, ev)"
  >
    <div v-if="loadError" class="ext-err">{{ loadError }}</div>
    <div v-else ref="containerRef" class="ext-mount" />
  </WidgetCardShell>
</template>

<style scoped>
.ext-mount {
  width: 100%;
  height: 100%;
}

.ext-err {
  padding: 12px;
  font-size: 12px;
  color: var(--sw-danger);
}
</style>
