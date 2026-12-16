<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { BUILTIN_WIDGET_CATALOG } from '@/core/plugin-host/registry';
import { tauriBridge } from '@/core/tauri-bridge';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
import type { ExternalPluginMeta } from '@/core/plugin-host/types';

defineProps<{ open: boolean }>();

const emit = defineEmits<{
  close: [];
  createBox: [];
  createMappedFolderBox: [];
  addSystemShortcut: [kind: 'this_pc' | 'recycle_bin' | 'task_manager'];
  openExternal: [];
  addWidget: [payload: { pluginId: string; title: string; w: number; h: number }];
  applyLayout: [preset: 'hero-left' | 'three-col' | 'compact-grid'];
}>();

const hubTab = ref<'quick' | 'widgets' | 'external'>('quick');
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
          <h3><MinimalIcon name="sparkle" :size="15" class="hub-title-icon" /> 星域组装中心</h3>
          <p class="hub-sub">自由拼装桌面分类盒、离线效率组件与 plugins/ 外部热插拔插件</p>
        </div>
        <button class="close-btn" type="button" @click="emit('close')">
          <MinimalIcon name="close" :size="14" />
        </button>
      </header>

      <div class="hub-tabs">
        <button
          type="button"
          class="hub-tab-btn"
          :class="{ active: hubTab === 'quick' }"
          @click="hubTab = 'quick'"
        >
          快捷新建 & 排版
        </button>
        <button
          type="button"
          class="hub-tab-btn"
          :class="{ active: hubTab === 'widgets' }"
          @click="hubTab = 'widgets'"
        >
          内置精品组件 ({{ BUILTIN_WIDGET_CATALOG.length }})
        </button>
        <button
          type="button"
          class="hub-tab-btn"
          :class="{ active: hubTab === 'external' }"
          @click="hubTab = 'external'"
        >
          外部插件 ({{ externalPlugins.length }})
        </button>
      </div>

      <template v-if="hubTab === 'quick'">
      <div class="hub-primary-actions">
        <button class="primary-action-card" type="button" @click="emit('createBox'); emit('close')">
          <span class="action-icon-box"><MinimalIcon name="box" :size="16" /></span>
          <div class="action-meta">
            <strong>新建图标分类盒</strong>
            <span>在当前星域新增空白分类容器</span>
          </div>
        </button>
        <button class="primary-action-card" type="button" @click="emit('createMappedFolderBox'); emit('close')">
          <span class="action-icon-box"><MinimalIcon name="folder-search" :size="16" /></span>
          <div class="action-meta">
            <strong>映射真实文件夹盒</strong>
            <span>原地只读同步磁盘目录，不搬文件</span>
          </div>
        </button>
        <button class="primary-action-card" type="button" @click="emit('openExternal'); emit('close')">
          <span class="action-icon-box"><MinimalIcon name="link" :size="16" /></span>
          <div class="action-meta">
            <strong>添加外部入口 / 网址</strong>
            <span>软件路径、文件夹或 https:// 书签</span>
          </div>
        </button>
      </div>

      <div class="quick-row">
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'hero-left'); emit('close')">
          ◧ 排版：左主右辅
        </button>
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'three-col'); emit('close')">
          ▥ 排版：均衡三栏
        </button>
        <button class="quick-btn" type="button" @click="emit('applyLayout', 'compact-grid'); emit('close')">
          ⊞ 排版：紧凑网格
        </button>
        <button class="quick-btn" type="button" @click="emit('addSystemShortcut', 'this_pc'); emit('close')">
          🖥️ + 此电脑
        </button>
        <button class="quick-btn" type="button" @click="emit('addSystemShortcut', 'recycle_bin'); emit('close')">
          🗑️ + 回收站
        </button>
        <button class="quick-btn" type="button" @click="emit('addSystemShortcut', 'task_manager'); emit('close')">
          📊 + 任务管理器
        </button>
        <button class="quick-btn" type="button" @click="tauriBridge.openPluginsFolder()">
          📂 打开 plugins/ 目录
        </button>
      </div>
      </template>

      <section v-if="hubTab === 'widgets'" class="hub-section">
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

      <section v-if="hubTab === 'external'" class="hub-section">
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
        <div v-if="extNotice" class="ext-notice">
          {{ extNotice }}
        </div>
        <div v-if="showCreateTpl" class="tpl-creator-box">
          <input
            v-model="tplId"
            type="text"
            class="tpl-input"
            placeholder="插件 ID (如 com.custom.my-plugin)"
          />
          <input
            v-model="tplName"
            type="text"
            class="tpl-input"
            placeholder="插件名称 (如 我的效率小组件)"
          />
          <input
            v-model="tplDesc"
            type="text"
            class="tpl-input"
            placeholder="一句话简介（可选）"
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
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(6px);
}

.hub-card {
  width: min(780px, 92vw);
  max-height: 84vh;
  overflow-y: auto;
  padding: 22px 26px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  background: var(--sw-modal-bg);
  border: 1px solid var(--sw-modal-border);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated);
  color: var(--sw-modal-text);
}

.hub-tabs {
  display: flex;
  gap: 6px;
  padding: 4px;
  border-radius: 10px;
  background: var(--sw-modal-sidebar);
  border: 1px solid var(--sw-modal-border);
}

.hub-tab-btn {
  flex: 1;
  padding: 7px 12px;
  border-radius: 7px;
  border: none;
  background: transparent;
  color: var(--sw-modal-sub);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
}

.hub-tab-btn.active {
  background: var(--sw-modal-card);
  color: var(--sw-modal-text);
  font-weight: 600;
}

.hub-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--sw-hairline);
}

.hub-header h3 {
  margin: 0;
  font-size: 16px;
  display: flex;
  align-items: center;
  gap: 7px;
}

.hub-title-icon {
  color: var(--sw-accent);
}

.hub-sub {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.close-btn {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
  display: grid;
  place-items: center;
  cursor: pointer;
}

.close-btn:hover {
  color: var(--sw-text);
  border-color: var(--sw-border-strong);
}

.hub-primary-actions {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.primary-action-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  border-radius: 12px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  text-align: left;
  cursor: pointer;
  transition: border-color 140ms ease, background-color 140ms ease, transform 120ms ease;
}

.primary-action-card:hover {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  transform: translateY(-1px);
}

.action-icon-box {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: var(--sw-accent-soft);
  border: 1px solid var(--sw-border);
  color: var(--sw-accent);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.action-meta {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.action-meta strong {
  font-size: 13px;
  color: var(--sw-starlight);
}

.action-meta span {
  font-size: 11px;
  color: var(--sw-text-muted);
}

.quick-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.quick-btn {
  padding: 5px 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text);
  cursor: pointer;
  font-size: 11.5px;
}

.quick-btn:hover {
  border-color: var(--sw-border-strong);
  background: var(--sw-surface-hover);
}

.ext-notice {
  font-size: 12px;
  color: var(--sw-accent);
  margin-bottom: 4px;
}

.tpl-creator-box {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  border-radius: 10px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-border);
  margin-bottom: 6px;
}

.tpl-input {
  padding: 7px 10px;
  border-radius: 8px;
  border: 1px solid var(--sw-border);
  background: var(--sw-input-bg);
  color: var(--sw-text);
  font-size: 12px;
  outline: none;
}

.tpl-input:focus {
  border-color: var(--sw-accent);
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
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.catalog-item {
  padding: 14px 16px;
  border-radius: 12px;
  border: 1px solid var(--sw-modal-border);
  background: var(--sw-modal-card);
  display: flex;
  flex-direction: column;
  gap: 8px;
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
