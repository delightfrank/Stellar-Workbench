<script setup lang="ts">
import { ref } from 'vue';
import type { DesktopItem, WorkflowScene } from '@/core/plugin-host/types';

defineProps<{
  open: boolean;
  workflows: WorkflowScene[];
  desktopItems: DesktopItem[];
}>();

const emit = defineEmits<{
  close: [];
  runWorkflow: [scene: WorkflowScene];
  saveWorkflow: [scene: WorkflowScene];
  deleteWorkflow: [id: string];
}>();

const creating = ref(false);
const draftName = ref('');
const draftIcon = ref('⚡');
const selectedTargets = ref<Set<string>>(new Set());

function toggleTarget(path: string): void {
  const next = new Set(selectedTargets.value);
  if (next.has(path)) next.delete(path);
  else next.add(path);
  selectedTargets.value = next;
}

const launchingWfId = ref<string | null>(null);
const activeNodeStep = ref(-1);

function constellationPoints(count: number): Array<{ x: number; y: number }> {
  const n = Math.min(6, Math.max(1, count));
  const xs = [20, 60, 102, 144, 186, 222];
  const ys = [46, 22, 50, 18, 44, 24];
  return Array.from({ length: n }, (_, i) => ({ x: xs[i], y: ys[i] }));
}

function triggerConstellation(wf: WorkflowScene): void {
  launchingWfId.value = wf.id;
  activeNodeStep.value = 0;
  const total = Math.min(6, Math.max(1, wf.targets.length));
  for (let i = 1; i < total; i += 1) {
    setTimeout(() => {
      if (launchingWfId.value === wf.id) activeNodeStep.value = i;
    }, i * 110);
  }
  setTimeout(() => {
    launchingWfId.value = null;
    activeNodeStep.value = -1;
    emit('runWorkflow', wf);
    emit('close');
  }, total * 110 + 120);
}

function submitNew(): void {
  const name = draftName.value.trim();
  if (!name || selectedTargets.value.size === 0) return;
  emit('saveWorkflow', {
    id: `wf-${Date.now()}`,
    name,
    icon: draftIcon.value || '⚡',
    targets: Array.from(selectedTargets.value),
  });
  draftName.value = '';
  selectedTargets.value = new Set();
  creating.value = false;
}
</script>

<template>
  <div v-if="open" class="wf-popover" @click.stop>
    <div class="wf-head">
      <span>⚡ 一键工作流场景</span>
      <button type="button" class="mini-btn" @click="creating = !creating">
        {{ creating ? '返回' : '+ 新建' }}
      </button>
    </div>

    <div v-if="creating" class="wf-creator">
      <div class="wf-row">
        <input v-model="draftIcon" class="icon-in" type="text" maxlength="2" />
        <input v-model="draftName" class="name-in" type="text" placeholder="场景名 (如: 晨间开发)" />
      </div>
      <div class="wf-pick-list">
        <label v-for="item in desktopItems.slice(0, 40)" :key="item.path" class="pick-item">
          <input
            type="checkbox"
            :checked="selectedTargets.has(item.path)"
            @change="toggleTarget(item.path)"
          />
          <span>{{ item.alias || item.name }}</span>
        </label>
      </div>
      <button type="button" class="save-btn" @click="submitNew">保存场景</button>
    </div>

    <div v-else class="wf-list">
      <div v-if="workflows.length === 0" class="wf-empty">
        暂无工作流场景，点击右上角「+ 新建」将常用软件组合打包一键启动
      </div>
      <div v-for="wf in workflows" :key="wf.id" class="wf-item-col">
        <div class="wf-item">
          <button type="button" class="wf-run" @click="triggerConstellation(wf)">
            <span>{{ wf.icon }} {{ wf.name }}</span>
            <span class="wf-count">✦ {{ wf.targets.length }} 星</span>
          </button>
          <button type="button" class="wf-del" @click="emit('deleteWorkflow', wf.id)">✕</button>
        </div>
        <svg class="wf-constellation-svg" viewBox="0 0 240 62" preserveAspectRatio="none">
          <polyline
            :points="constellationPoints(wf.targets.length).map((p) => `${p.x},${p.y}`).join(' ')"
            fill="none"
            stroke="rgba(138, 180, 255, 0.36)"
            stroke-width="1.2"
          />
          <circle
            v-for="(pt, idx) in constellationPoints(wf.targets.length)"
            :key="idx"
            :cx="pt.x"
            :cy="pt.y"
            :r="launchingWfId === wf.id && activeNodeStep >= idx ? 4.2 : 2.8"
            :fill="launchingWfId === wf.id && activeNodeStep >= idx ? '#e8c98a' : '#8ab4ff'"
          />
        </svg>
      </div>
    </div>
  </div>
</template>

<style scoped>
.wf-popover {
  position: absolute;
  top: 40px;
  right: 0;
  width: 280px;
  padding: 10px;
  z-index: 98;
  display: flex;
  flex-direction: column;
  gap: 8px;
  background: var(--sw-surface-elevated);
  backdrop-filter: blur(var(--sw-blur));
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius-sm);
  box-shadow: var(--sw-shadow);
}

.wf-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 12.5px;
  font-weight: 600;
}

.mini-btn {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-accent-soft);
  cursor: pointer;
}

.wf-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: 240px;
  overflow-y: auto;
}

.wf-item {
  display: flex;
  align-items: center;
  gap: 4px;
}

.wf-run {
  flex: 1;
  display: flex;
  justify-content: space-between;
  padding: 6px 8px;
  border-radius: 7px;
  border: 1px solid transparent;
  background: var(--sw-panel-inset);
  cursor: pointer;
  font-size: 12px;
}

.wf-run:hover {
  border-color: var(--sw-border);
  background: var(--sw-accent-soft);
}

.wf-count {
  font-size: 11px;
  color: var(--sw-text-muted);
}

.wf-del {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.wf-empty {
  padding: 14px 6px;
  font-size: 11.5px;
  color: var(--sw-text-muted);
  text-align: center;
}

.wf-creator {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.wf-row {
  display: flex;
  gap: 6px;
}

.icon-in {
  width: 36px;
  text-align: center;
  padding: 4px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
}

.name-in {
  flex: 1;
  padding: 4px 8px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
}

.wf-pick-list {
  max-height: 150px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.pick-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  cursor: pointer;
}

.save-btn {
  padding: 6px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  cursor: pointer;
}
</style>
