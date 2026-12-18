<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue';

const emit = defineEmits<{
  close: [];
  capture: [payload: { kind: 'todo' | 'note'; text: string }];
}>();

const kind = ref<'todo' | 'note'>('todo');
const text = ref('');
const inputRef = ref<HTMLInputElement | null>(null);

function submit(): void {
  const val = text.value.trim();
  if (!val) return;
  emit('capture', { kind: kind.value, text: val });
  text.value = '';
  emit('close');
}

onMounted(() => {
  void nextTick(() => inputRef.value?.focus());
});
</script>

<template>
  <div class="meteor-mask" @mousedown.self="emit('close')">
    <div class="meteor-capsule" @click.stop>
      <div class="meteor-kind">
        <button type="button" :class="{ active: kind === 'todo' }" @click="kind = 'todo'">待办</button>
        <button type="button" :class="{ active: kind === 'note' }" @click="kind = 'note'">随记</button>
      </div>
      <input
        ref="inputRef"
        v-model="text"
        class="meteor-input"
        type="text"
        :placeholder="kind === 'todo' ? '✦ 流星速记待办，回车收进星笺…' : '✦ 流星速记灵感，回车收进星笺…'"
        @keydown.enter.prevent="submit"
        @keydown.esc.prevent="emit('close')"
      />
      <kbd class="meteor-kbd">↵</kbd>
    </div>
  </div>
</template>

<style scoped>
.meteor-mask {
  position: fixed;
  inset: 0;
  z-index: 140;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 16vh;
  background: rgba(6, 10, 20, 0.28);
}

.meteor-capsule {
  width: 540px;
  max-width: 92vw;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-radius: 999px;
  background: var(--sw-modal-bg);
  border: 1px solid rgba(138, 180, 255, 0.55);
  box-shadow: 0 0 28px rgba(138, 180, 255, 0.25), 0 14px 36px rgba(0, 0, 0, 0.4);
}

.meteor-kind {
  display: inline-flex;
  gap: 4px;
  padding: 2px;
  border-radius: 999px;
  background: var(--sw-modal-card);
}

.meteor-kind button {
  border: none;
  background: transparent;
  color: var(--sw-modal-muted);
  font-size: 11.5px;
  padding: 4px 10px;
  border-radius: 999px;
  cursor: pointer;
}

.meteor-kind button.active {
  background: var(--sw-accent);
  color: #0b1220;
  font-weight: 600;
}

.meteor-input {
  flex: 1;
  border: none;
  outline: none;
  background: transparent;
  color: var(--sw-modal-text);
  font-size: 14px;
}

.meteor-kbd {
  font-size: 11px;
  padding: 2px 7px;
  border-radius: 6px;
  background: var(--sw-modal-card);
  color: var(--sw-modal-muted);
}
</style>
