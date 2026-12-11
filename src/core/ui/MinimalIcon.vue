<script setup lang="ts">
export type MinimalIconName =
  | 'workflow'
  | 'sparkle'
  | 'plus'
  | 'eye-off'
  | 'settings'
  | 'search'
  | 'chevron-up'
  | 'chevron-down'
  | 'close'
  | 'zen'
  | 'layout';

withDefaults(
  defineProps<{
    name: MinimalIconName;
    size?: number;
  }>(),
  {
    size: 15,
  },
);
</script>

<template>
  <svg
    class="minimal-icon"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path v-if="name === 'workflow'" d="M13 2 4 14h7l-1 8 9-12h-7l1-8z" />
    <path
      v-else-if="name === 'sparkle'"
      d="M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9L12 3z"
    />
    <path v-else-if="name === 'plus'" d="M12 5v14M5 12h14" />
    <template v-else-if="name === 'eye-off'">
      <path d="M9.9 4.2A10.4 10.4 0 0 1 12 4c5 0 9.3 3.1 11 8a11.7 11.7 0 0 1-2.5 4.1" />
      <path d="M6.6 6.6A11.6 11.6 0 0 0 1 12c1.7 4.9 6 8 11 8 1.6 0 3.1-.3 4.5-.9" />
      <path d="M2 2l20 20" />
    </template>
    <template v-else-if="name === 'settings'">
      <circle cx="12" cy="12" r="3" />
      <path
        d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"
      />
    </template>
    <template v-else-if="name === 'search'">
      <circle cx="11" cy="11" r="7" />
      <path d="m20 20-3.5-3.5" />
    </template>
    <path v-else-if="name === 'chevron-up'" d="m18 15-6-6-6 6" />
    <path v-else-if="name === 'chevron-down'" d="m6 9 6 6 6-6" />
    <path v-else-if="name === 'close'" d="M18 6 6 18M6 6l12 12" />
    <path v-else-if="name === 'zen'" d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />
    <template v-else-if="name === 'layout'">
      <rect x="3" y="3" width="7" height="7" rx="1.5" />
      <rect x="14" y="3" width="7" height="7" rx="1.5" />
      <rect x="3" y="14" width="7" height="7" rx="1.5" />
      <rect x="14" y="14" width="7" height="7" rx="1.5" />
    </template>
  </svg>
</template>

<style scoped>
.minimal-icon {
  display: inline-block;
  vertical-align: middle;
  flex-shrink: 0;
}
</style>
