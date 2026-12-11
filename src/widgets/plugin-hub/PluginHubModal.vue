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
  applyLayout: [preset: 'hero-left' | 'three-col' | 'compact-grid'];
}>();

const externalPlugins = ref<ExternalPluginMeta[]>([]);
const showCreateTpl = ref(false);
const tplId = ref('com.custom.my-plugin');
const tplName = ref('');
const tplDesc = ref('');
const extNotice = ref('');

async function refreshExternal(): Promise<void> {
  externalPlugins.value = await tauriBridge.listExternalPlugins();
}

async function handleCreateTemplate(): Promise<void> {
  extNotice.value = '';
  try {
    const meta = await tauriBridge.createExternalPluginTemplate(
      tplId.value,
      tplName.value,
      tplDesc.value,
    );
    showCreateTpl.value = false;
    tplName.value = '';
    tplDesc.value = '';
    await refreshExternal();
    extNotice.value = `已生成插件模板「${meta.name}」(${meta.id})`;
  } catch (err) {
    extNotice.value = err instanceof Error ? err.message : String(err);
  }
}

async function handleImportZip(): Promise<void> {
  extNotice.value = '';
  try {
    const picked = await tauriBridge.pickPathDialog(false);
    if (!picked) return;
    const meta = await tauriBridge.importExternalPluginZip(picked);
    await refreshExternal();
    extNotice.value = `已导入插件「${meta.name}」(${meta.id})`;
  } catch (err) {
    extNotice.value = err instanceof Error ? err.message : String(err);
  }
}

async function handleUninstall(pluginId: string, name: string): Promise<void> {
  extNotice.value = '';
  try {
    await tauriBridge.uninstallExternalPlugin(pluginId);
    await refreshExternal();
    extNotice.value = `已卸载插件「${name}」`;
  } catch (err) {
    extNotice.value = err instanceof Error ? err.message : String(err);
  }
}

onMounted(() => {
  void refreshExternal();
});
</script>

<template>
  <Transition name="sw-modal">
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
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'hero-left'); emit('close')">
          ◧ 排版：左主右辅
        </button>
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'three-col'); emit('close')">
          ▥ 排版：均衡三栏
        </button>
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'compact-grid'); emit('close')">
          ⊞ 排版：紧凑网格
        </button>
      </div>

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
          <div style="display:flex;gap:6px;flex-wrap:wrap;">
            <button class="mini-refresh" type="button" @click="showCreateTpl = !showCreateTpl">
              ＋ 新建模板
            </button>
            <button class="mini-refresh" type="button" @click="handleImportZip">
              📦 导入 .zip
            </button>
            <button class="mini-refresh" type="button" @click="refreshExternal">刷新扫描</button>
          </div>
        </div>
        <div v-if="extNotice" style="font-size:12px;color:#8ab4ff;margin-bottom:8px;">
          {{ extNotice }}
        </div>
        <div
          v-if="showCreateTpl"
          style="display:flex;flex-direction:column;gap:6px;padding:10px;border-radius:10px;background:rgba(255,255,255,.04);border:1px solid var(--sw-border);margin-bottom:10px;"
        >
          <input
            v-model="tplId"
            type="text"
            placeholder="插件 ID (如 com.custom.my-plugin)"
            style="padding:6px 8px;border-radius:6px;border:1px solid var(--sw-border);background:rgba(8,12,24,.5);color:#eef4ff;font-size:12px;"
          />
          <input
            v-model="tplName"
            type="text"
            placeholder="插件名称 (如 我的效率小组件)"
            style="padding:6px 8px;border-radius:6px;border:1px solid var(--sw-border);background:rgba(8,12,24,.5);color:#eef4ff;font-size:12px;"
          />
          <input
            v-model="tplDesc"
            type="text"
            placeholder="一句话简介（可选）"
            style="padding:6px 8px;border-radius:6px;border:1px solid var(--sw-border);background:rgba(8,12,24,.5);color:#eef4ff;font-size:12px;"
          />
          <div style="display:flex;gap:8px;justify-content:flex-end;">
            <button class="mini-refresh" type="button" @click="showCreateTpl = false">取消</button>
            <button class="add-btn" type="button" style="width:auto;padding:5px 12px;" @click="handleCreateTemplate">
              生成模板
            </button>
          </div>
        </div>
        <div v-if="externalPlugins.length === 0" class="empty-ext">
          暂无外部插件（可点击上方「＋ 新建模板」或「📦 导入 .zip」）
        </div>
        <div v-else class="catalog-grid">
          <div v-for="p in externalPlugins" :key="p.id" class="catalog-item">
            <div class="item-top">
              <strong>{{ p.name }}</strong>
              <span class="badge">v{{ p.version }}</span>
            </div>
            <p class="item-desc">{{ p.description || p.id }}</p>
            <div style="display:flex;gap:6px;margin-top:auto;">
              <button
                class="add-btn"
                type="button"
                @click="emit('addWidget', { pluginId: p.id, title: p.name, w: p.defaultSize.w, h: p.defaultSize.h }); emit('close')"
              >
                ＋ 组装到当前星域
              </button>
              <button
                class="mini-refresh"
                type="button"
                title="卸载此外部插件"
                @click="handleUninstall(p.id, p.name)"
              >
                卸载
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
    </div>
  </Transition>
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
