<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { BUILTIN_WIDGET_CATALOG } from '@/core/plugin-host/registry';
import { tauriBridge } from '@/core/tauri-bridge';
import type { ExternalPluginMeta } from '@/core/plugin-host/types';

defineProps<{ open: boolean }>();

const emit = defineEmits<{
  close: [];
  createBox: [];
  openExternal: [];
  addWidget: [payload: { pluginId: string; title: string; w: number; h: number }];
  launchTool: [toolId: 'screen-pin' | 'dev-toolbox' | 'lan-drop'];
}>();

const externalPlugins = ref<ExternalPluginMeta[]>([]);

async function refreshExternal(): Promise<void> {
  externalPlugins.value = await tauriBridge.listExternalPlugins();
}

onMounted(() => {
  void refreshExternal();
});
</script>

<template>
  <div v-if="open" class="hub-mask" @click.self="emit('close')">
    <div class="hub-card">
      <header class="hub-header">
        <div>
          <h3>✦ 星域组装中心</h3>
          <p class="hub-sub">自由拼装桌面分类盒、离线效率组件与 plugins/ 外部热插拔插件</p>
        </div>
        <button class="close-btn" type="button" @click="emit('close')">✕</button>
      </header>

      <div class="quick-row">
        <button class="quick-btn" type="button" @click="emit('createBox'); emit('close')">
          ＋ 新建图标分类盒
        </button>
        <button class="quick-btn" type="button" @click="emit('openExternal'); emit('close')">
          ＋ 添加外部软件 / 文件夹 / 网址
        </button>
        <button class="quick-btn" type="button" @click="tauriBridge.openPluginsFolder()">
          📂 打开 plugins/ 目录
        </button>
      </div>

      <section class="hub-section">
        <div class="sec-title">🧰 工具箱 / 功能小程序（即开即用）</div>
        <div class="catalog-grid">
          <div class="catalog-item">
            <div class="item-top">
              <strong>✂ 屏幕贴图截屏</strong>
              <span class="badge">小程序</span>
            </div>
            <p class="item-desc">框选屏幕任意区域生成置顶悬浮贴图窗口</p>
            <button class="add-btn" type="button" @click="emit('launchTool', 'screen-pin'); emit('close')">
              ▶ 立即启动
            </button>
          </div>
          <div class="catalog-item">
            <div class="item-top">
              <strong>🧰 离线工程师百宝箱</strong>
              <span class="badge">小程序</span>
            </div>
            <p class="item-desc">屏幕取色、32位寄存器、JSON/Base64、CRC/SHA256</p>
            <button class="add-btn" type="button" @click="emit('launchTool', 'dev-toolbox'); emit('close')">
              ▶ 立即启动
            </button>
          </div>
          <div class="catalog-item">
            <div class="item-top">
              <strong>📱 局域网双向快传</strong>
              <span class="badge">小程序</span>
            </div>
            <p class="item-desc">同一 Wi-Fi 下手机扫码极速互传文件与文本</p>
            <button class="add-btn" type="button" @click="emit('launchTool', 'lan-drop'); emit('close')">
              ▶ 立即启动
            </button>
          </div>
        </div>
      </section>

      <section class="hub-section">
        <div class="sec-title">内置精选组件</div>
        <div class="catalog-grid">
          <div v-for="w in BUILTIN_WIDGET_CATALOG" :key="w.pluginId" class="catalog-item">
            <div class="item-top">
              <strong>{{ w.name }}</strong>
              <span class="badge">{{ w.badge }}</span>
            </div>
            <p class="item-desc">{{ w.description }}</p>
            <button
              class="add-btn"
              type="button"
              @click="emit('addWidget', { pluginId: w.pluginId, title: w.name, w: w.defaultW, h: w.defaultH }); emit('close')"
            >
              ＋ 组装到当前星域
            </button>
          </div>
        </div>
      </section>

      <section class="hub-section">
        <div class="sec-title-row">
          <span class="sec-title">外部插件 (plugins/)</span>
          <button class="mini-refresh" type="button" @click="refreshExternal">刷新扫描</button>
        </div>
        <div v-if="externalPlugins.length === 0" class="empty-ext">
          暂无外部插件（可将插件放入数据目录 plugins/ 后点击刷新）
        </div>
        <div v-else class="catalog-grid">
          <div v-for="p in externalPlugins" :key="p.id" class="catalog-item">
            <div class="item-top">
              <strong>{{ p.name }}</strong>
              <span class="badge">v{{ p.version }}</span>
            </div>
            <p class="item-desc">{{ p.description || p.id }}</p>
            <button
              class="add-btn"
              type="button"
              @click="emit('addWidget', { pluginId: p.id, title: p.name, w: p.defaultSize.w, h: p.defaultSize.h }); emit('close')"
            >
              ＋ 组装到当前星域
            </button>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.hub-mask {
  position: fixed;
  inset: 0;
  z-index: 110;
  display: grid;
  place-items: center;
  background: rgba(5, 8, 18, 0.56);
  backdrop-filter: blur(6px);
}

.hub-card {
  width: min(720px, 92vw);
  max-height: 82vh;
  overflow-y: auto;
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  background: var(--sw-surface-elevated);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow);
}

.hub-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
}

.hub-header h3 {
  margin: 0;
  font-size: 16px;
}

.hub-sub {
  margin: 3px 0 0;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.close-btn {
  border: none;
  background: transparent;
  cursor: pointer;
  font-size: 15px;
}

.quick-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.quick-btn {
  padding: 6px 12px;
  border-radius: 999px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-accent-soft);
  cursor: pointer;
  font-size: 12px;
}

.hub-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.sec-title-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.sec-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--sw-text-muted);
}

.mini-refresh {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  cursor: pointer;
}

.catalog-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 10px;
}

.catalog-item {
  padding: 10px 12px;
  border-radius: var(--sw-radius-sm);
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.28);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.item-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 6px;
  font-size: 13px;
}

.badge {
  padding: 1px 6px;
  font-size: 10px;
  border-radius: 999px;
  background: var(--sw-accent-soft);
  color: var(--sw-accent);
  flex-shrink: 0;
}

.item-desc {
  margin: 0;
  flex: 1;
  font-size: 11.5px;
  color: var(--sw-text-muted);
  line-height: 1.45;
}

.add-btn {
  padding: 5px 10px;
  font-size: 11.5px;
  border-radius: 8px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  cursor: pointer;
}

.add-btn:hover {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.empty-ext {
  padding: 12px;
  font-size: 12px;
  color: var(--sw-text-muted);
  text-align: center;
}
</style>
