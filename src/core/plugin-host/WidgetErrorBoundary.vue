<script setup lang="ts">
import { onErrorCaptured, ref } from 'vue';

defineProps<{
  widgetTitle: string;
}>();

const errorMessage = ref<string | null>(null);
const retryKey = ref(0);

onErrorCaptured((err) => {
  errorMessage.value = err instanceof Error ? err.message : String(err);
  return false;
});

function retry(): void {
  errorMessage.value = null;
  retryKey.value += 1;
}
</script>

<template>
  <div v-if="errorMessage" class="error-card">
    <div class="error-title">{{ widgetTitle }} 加载异常</div>
    <p class="error-msg">{{ errorMessage }}</p>
    <button class="retry-btn" type="button" @click="retry">重试渲染</button>
  </div>
  <div v-else :key="retryKey" class="boundary-slot">
    <slot />
  </div>
</template>

<style scoped>
.boundary-slot {
  width: 100%;
  height: 100%;
}

.error-card {
  width: 100%;
  height: 100%;
  padding: 16px;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: 8px;
  background: var(--sw-surface);
  border: 1px solid rgba(255, 123, 138, 0.45);
  border-radius: var(--sw-radius);
  text-align: center;
}

.error-title {
  font-weight: 600;
  color: var(--sw-danger);
}

.error-msg {
  margin: 0;
  font-size: 12px;
  color: var(--sw-text-muted);
  word-break: break-word;
}

.retry-btn {
  padding: 4px 12px;
  border-radius: 999px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-accent-soft);
  cursor: pointer;
}
</style>
