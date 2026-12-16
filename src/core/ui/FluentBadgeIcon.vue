<script setup lang="ts">
export type FluentBadgeName =
  | 'general'
  | 'appearance'
  | 'search'
  | 'rules'
  | 'update'
  | 'about'
  | 'clipboard'
  | 'notes';

withDefaults(
  defineProps<{
    name: FluentBadgeName;
    size?: number;
  }>(),
  {
    size: 18,
  },
);
</script>

<template>
  <svg
    class="fluent-badge-icon"
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
  >
    <defs>
      <linearGradient id="sw-fg-general" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#fb923c" />
        <stop offset="100%" stop-color="#ea580c" />
      </linearGradient>
      <linearGradient id="sw-fg-appearance" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#fbbf24" />
        <stop offset="100%" stop-color="#a855f7" />
      </linearGradient>
      <linearGradient id="sw-fg-search" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#38bdf8" />
        <stop offset="100%" stop-color="#2563eb" />
      </linearGradient>
      <linearGradient id="sw-fg-rules" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#34d399" />
        <stop offset="100%" stop-color="#0d9488" />
      </linearGradient>
      <linearGradient id="sw-fg-update" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#818cf8" />
        <stop offset="100%" stop-color="#4f46e5" />
      </linearGradient>
      <linearGradient id="sw-fg-about" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#22d3ee" />
        <stop offset="100%" stop-color="#0284c7" />
      </linearGradient>
      <linearGradient id="sw-fg-clipboard" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#c084fc" />
        <stop offset="100%" stop-color="#ec4899" />
      </linearGradient>
      <linearGradient id="sw-fg-notes" x1="0" y1="0" x2="24" y2="24" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#fcd34d" />
        <stop offset="100%" stop-color="#f59e0b" />
      </linearGradient>
    </defs>

    <template v-if="name === 'general'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-general)" />
      <path d="M8 9h8M8 15h8" stroke="#fff" stroke-width="1.8" stroke-linecap="round" />
      <circle cx="10" cy="9" r="1.6" fill="#fff" />
      <circle cx="14" cy="15" r="1.6" fill="#fff" />
    </template>

    <template v-else-if="name === 'appearance'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-appearance)" />
      <path d="M12 6.5l1.4 3.6 3.6 1.4-3.6 1.4L12 16.5l-1.4-3.6L7 11.5l3.6-1.4L12 6.5z" fill="#fff" />
    </template>

    <template v-else-if="name === 'search'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-search)" />
      <circle cx="11" cy="11" r="3.6" stroke="#fff" stroke-width="1.8" />
      <path d="M14 14l2.8 2.8" stroke="#fff" stroke-width="1.8" stroke-linecap="round" />
    </template>

    <template v-else-if="name === 'rules'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-rules)" />
      <path d="M7.5 8.5h9l-3.4 4v3.2l-2.2 1v-4.2l-3.4-4z" fill="#fff" />
    </template>

    <template v-else-if="name === 'update'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-update)" />
      <path d="M16.2 9.5A5 5 0 0 0 7.4 10M7.8 14.5a5 5 0 0 0 8.8-.5" stroke="#fff" stroke-width="1.8" stroke-linecap="round" />
      <path d="M16.5 6.8v3h-3" stroke="#fff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
    </template>

    <template v-else-if="name === 'about'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-about)" />
      <circle cx="12" cy="8.2" r="1.1" fill="#fff" />
      <path d="M12 11.2v5" stroke="#fff" stroke-width="2" stroke-linecap="round" />
    </template>

    <template v-else-if="name === 'clipboard'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-clipboard)" />
      <rect x="8.5" y="7" width="7" height="2" rx="1" fill="#fff" />
      <path d="M8.5 11.5h7M8.5 14.5h4.5" stroke="#fff" stroke-width="1.6" stroke-linecap="round" />
    </template>

    <template v-else-if="name === 'notes'">
      <rect x="3" y="3" width="18" height="18" rx="5" fill="url(#sw-fg-notes)" />
      <path d="M8 9h8M8 12.5h8M8 16h5" stroke="#fff" stroke-width="1.7" stroke-linecap="round" />
    </template>
  </svg>
</template>

<style scoped>
.fluent-badge-icon {
  display: inline-block;
  vertical-align: middle;
  flex-shrink: 0;
  filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.22));
}
</style>
