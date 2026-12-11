<script setup lang="ts">
const props = defineProps<{
  modelValue?: boolean;
}>();

const emit = defineEmits<{
  'update:modelValue': [value: boolean];
  change: [value: boolean];
}>();

function toggle(): void {
  const next = !props.modelValue;
  emit('update:modelValue', next);
  emit('change', next);
}
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="modelValue"
    class="sw-toggle"
    :class="{ 'is-on': modelValue }"
    @click.stop="toggle"
  >
    <span class="sw-toggle-thumb" />
  </button>
</template>

<style scoped>
.sw-toggle {
  position: relative;
  width: 38px;
  height: 22px;
  padding: 2px;
  border-radius: 999px;
  border: 1px solid var(--sw-border-strong);
  background: rgba(12, 16, 30, 0.45);
  cursor: pointer;
  flex-shrink: 0;
  transition: background 180ms ease, border-color 180ms ease, box-shadow 180ms ease;
}

.sw-toggle.is-on {
  background: var(--sw-accent);
  border-color: transparent;
  box-shadow: 0 0 12px var(--sw-accent-soft);
}

.sw-toggle-thumb {
  display: block;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
  transform: translateX(0);
  transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1);
}

.sw-toggle.is-on .sw-toggle-thumb {
  transform: translateX(16px);
}
</style>
