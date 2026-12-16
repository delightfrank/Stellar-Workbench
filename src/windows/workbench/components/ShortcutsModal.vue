<script setup lang="ts">
defineProps<{
  open: boolean;
  hotkey: string;
}>();

const emit = defineEmits<{
  close: [];
}>();

const groups = [
  {
    title: '全局与搜索',
    items: [
      { keys: 'Alt + Space', desc: '全局呼出 / 降下工作台并聚焦搜索' },
      { keys: 'Ctrl + K / /', desc: '打开全局命令与文件秒搜面板' },
      { keys: 'Alt + V', desc: '呼出独立快捷剪贴板历史浮窗' },
      { keys: 'Space', desc: '选中文件后快速预览 (QuickLook)' },
      { keys: '?', desc: '打开 / 关闭快捷键速查面板' },
    ],
  },
  {
    title: '星域与高频星轨',
    items: [
      { keys: 'Ctrl + 1..9', desc: '快速切换到第 1–9 个星域' },
      { keys: 'Ctrl + Tab', desc: '切换到下一个星域' },
      { keys: 'Ctrl + Shift + Tab', desc: '切换到上一个星域' },
      { keys: 'Alt + 1..9', desc: '直接启动高频星轨第 1–9 项' },
    ],
  },
  {
    title: '整理与模式',
    items: [
      { keys: 'Ctrl + Z', desc: '撤销上一步分类/移动/删除操作' },
      { keys: '双击桌面空白处', desc: '一键隐藏工作台（双击悬浮球可唤回）' },
      { keys: 'Esc', desc: '关闭弹窗 / 退出禅模式' },
    ],
  },
];
</script>

<template>
  <Transition name="sw-modal">
    <div v-if="open" class="sc-mask" @click.self="emit('close')">
      <div class="sc-card">
        <div class="shortcuts-head">
          <h3>快捷键一览</h3>
          <button class="sc-esc-btn" type="button" @click="emit('close')">Esc</button>
        </div>
        <div class="shortcuts-groups">
          <div v-for="group in groups" :key="group.title" class="shortcut-group">
            <div class="shortcut-group-title">{{ group.title }}</div>
            <div v-for="item in group.items" :key="item.keys" class="shortcut-row">
              <span class="shortcut-desc">{{ item.desc }}</span>
              <kbd class="shortcut-kbd">{{ item.keys === 'Alt + Space' ? hotkey : item.keys }}</kbd>
            </div>
          </div>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.sc-mask {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: grid;
  place-items: center;
  background: rgba(3, 5, 14, 0.56);
  backdrop-filter: blur(8px);
}

.sc-card {
  width: min(520px, 92vw);
  padding: 18px 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  background: var(--sw-card-sheen), var(--sw-surface-elevated);
  backdrop-filter: blur(24px);
  border: 1px solid var(--sw-border-strong);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
  color: var(--sw-text);
}

.sc-esc-btn {
  padding: 4px 10px;
  font-size: 11.5px;
  font-weight: 600;
  border-radius: 7px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-input-bg);
  color: var(--sw-starlight);
  cursor: pointer;
}

.sc-esc-btn:hover {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.shortcuts-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.shortcuts-head h3 {
  margin: 0;
}

.shortcuts-groups {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-height: 62vh;
  overflow-y: auto;
}

.shortcut-group {
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-hairline);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.shortcut-group-title {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--sw-accent);
  margin-bottom: 2px;
}

.shortcut-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  font-size: 12.5px;
}

.shortcut-desc {
  color: var(--sw-text);
}

.shortcut-kbd {
  padding: 2px 8px;
  border-radius: 6px;
  font-family: inherit;
  font-size: 11px;
  font-weight: 500;
  color: var(--sw-starlight);
  background: var(--sw-input-bg);
  border: 1px solid var(--sw-border);
  box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.25);
  white-space: nowrap;
}
</style>
