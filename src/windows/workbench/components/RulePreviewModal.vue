<script setup lang="ts">
import type { RuleReorgSuggestion } from '@/core/workspace/reconciler';

defineProps<{
  scope: 'inbox' | 'all';
  suggestions: RuleReorgSuggestion[];
  selectedPaths: Set<string>;
}>();

const emit = defineEmits<{
  switchScope: [scope: 'inbox' | 'all'];
  toggleSelect: [path: string];
  close: [];
  confirm: [];
}>();
</script>

<template>
  <div class="modal-mask" @click.self="emit('close')">
    <div class="modal-card" style="width: 540px; max-width: 94vw;">
      <h3>全桌面规则预览重排</h3>
      <div style="display: flex; gap: 6px; margin-bottom: 4px;">
        <button
          type="button"
          class="mini-pill"
          :class="{ primary: scope === 'inbox' }"
          @click="emit('switchScope', 'inbox')"
        >
          仅整理收件箱（推荐）
        </button>
        <button
          type="button"
          class="mini-pill"
          :class="{ primary: scope === 'all' }"
          @click="emit('switchScope', 'all')"
        >
          扫描全桌面所有盒
        </button>
      </div>
      <p class="modal-hint">
        扫描到 {{ suggestions.length }} 项可按最新规则归类（已自动跳过隐私锁定盒与映射文件夹盒）：
      </p>
      <div style="max-height: 280px; overflow-y: auto; display: flex; flex-direction: column; gap: 6px;">
        <label
          v-for="sug in suggestions"
          :key="sug.path"
          style="display: flex; align-items: center; gap: 8px; padding: 7px 10px; border-radius: 8px; background: var(--sw-modal-card); cursor: pointer; font-size: 12px;"
        >
          <input
            type="checkbox"
            :checked="selectedPaths.has(sug.path)"
            @change="emit('toggleSelect', sug.path)"
          />
          <span style="flex: 1; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
            {{ sug.name }}
          </span>
          <span style="opacity: 0.78; font-size: 11px; flex-shrink: 0;">
            {{ sug.fromBoxTitle }} → {{ sug.toBoxTitle }} · {{ sug.ruleName }}
          </span>
        </label>
      </div>
      <div class="modal-actions">
        <button type="button" class="pill-btn" @click="emit('close')">取消</button>
        <button
          type="button"
          class="pill-btn primary"
          :disabled="selectedPaths.size === 0"
          @click="emit('confirm')"
        >
          应用已选 ({{ selectedPaths.size }})
        </button>
      </div>
    </div>
  </div>
</template>
