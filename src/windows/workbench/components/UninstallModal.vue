<script setup lang="ts">
defineProps<{
  installModeInfo: { mode: string; dataDir: string } | null;
  deleteData: boolean;
  confirmInput: string;
  countdown: number;
  canConfirm: boolean;
}>();

const emit = defineEmits<{
  'update:deleteData': [value: boolean];
  'update:confirmInput': [value: string];
  close: [];
  confirm: [];
}>();
</script>

<template>
  <div class="modal-mask" @click.self="emit('close')">
    <div class="modal-card" style="max-width: 440px;">
      <h3>卸载星空工作台</h3>
      <p class="modal-hint" style="line-height: 1.6;">
        卸载前将自动关闭开机自启并恢复 Windows 原生桌面图标，<strong>绝不会删除你桌面上的任何原文件</strong>。
      </p>
      <div
        v-if="installModeInfo"
        style="font-size: 12px; padding: 8px 10px; border-radius: 8px; background: var(--sw-panel-inset); margin-bottom: 10px;"
      >
        <div>
          运行模式：{{
            installModeInfo.mode === 'installed'
              ? '安装版（将调用卸载程序清理）'
              : installModeInfo.mode === 'portable'
                ? '便携版（仅清理工作台程序文件）'
                : '独立运行模式（仅退出并按需清理配置）'
          }}
        </div>
        <div style="opacity: 0.72; margin-top: 4px; word-break: break-all;">
          数据目录：{{ installModeInfo.dataDir }}
        </div>
      </div>
      <label style="display: flex; align-items: center; gap: 8px; font-size: 13px; cursor: pointer; margin-bottom: 10px;">
        <input
          :checked="deleteData"
          type="checkbox"
          @change="emit('update:deleteData', ($event.target as HTMLInputElement).checked)"
        />
        <span>同时删除本地配置、星域布局、自定义别名与缓存</span>
      </label>
      <div v-if="deleteData" style="margin-bottom: 10px;">
        <p class="modal-hint" style="margin-bottom: 6px; color: var(--sw-danger);">
          请输入 <strong>卸载</strong> 二字以确认连同用户数据一并清理：
        </p>
        <input
          :value="confirmInput"
          class="modal-input"
          type="text"
          placeholder="请输入：卸载"
          @input="emit('update:confirmInput', ($event.target as HTMLInputElement).value)"
        />
      </div>
      <div class="modal-actions">
        <button type="button" class="pill-btn" @click="emit('close')">取消</button>
        <button
          type="button"
          class="pill-btn uninstall-confirm-btn"
          :class="{ 'is-ready': canConfirm }"
          :disabled="!canConfirm"
          @click="emit('confirm')"
        >
          {{ countdown > 0 ? `确认卸载 (${countdown}s)` : '确认卸载' }}
        </button>
      </div>
    </div>
  </div>
</template>
