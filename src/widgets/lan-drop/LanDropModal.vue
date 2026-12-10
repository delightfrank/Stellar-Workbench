<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import { renderQrSvg } from '@/core/qrcode/qrSvg';
import type { LanDropInfo } from '@/core/plugin-host/types';

const props = defineProps<{
  visible: boolean;
  receivedFiles?: string[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const info = ref<LanDropInfo | null>(null);
const sharedText = ref('');
const sharedFilesText = ref('');
const statusMsg = ref('');
const loading = ref(false);

const qrSvg = computed(() => (info.value?.url ? renderQrSvg(info.value.url, 4) : ''));

async function startService() {
  loading.value = true;
  statusMsg.value = '';
  try {
    info.value = await tauriBridge.lanDropStart();
    statusMsg.value = '局域网快传服务已开启';
  } catch (err) {
    statusMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    loading.value = false;
  }
}

async function stopService() {
  try {
    await tauriBridge.lanDropStop();
    info.value = null;
    statusMsg.value = '服务已停止';
  } catch (err) {
    statusMsg.value = err instanceof Error ? err.message : String(err);
  }
}

async function updateShared() {
  const files = sharedFilesText.value
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter(Boolean);
  try {
    await tauriBridge.lanDropSetShared(sharedText.value, files);
    statusMsg.value = '已更新共享内容，手机端刷新即可获取';
  } catch (err) {
    statusMsg.value = err instanceof Error ? err.message : String(err);
  }
}

watch(
  () => props.visible,
  (val) => {
    if (val && !info.value) {
      void startService();
    }
  },
);

onUnmounted(() => {
  if (info.value) {
    void tauriBridge.lanDropStop();
  }
});
</script>

<template>
  <Teleport to="body">
    <div v-if="props.visible" class="lan-backdrop" @click.self="emit('close')">
      <div class="lan-modal">
        <header class="lan-header">
          <div class="lan-title">📱 局域网双向快传</div>
          <button class="lan-close" @click="emit('close')">✕</button>
        </header>

        <div class="lan-body">
          <div class="lan-top">
            <div class="lan-qr" v-html="qrSvg" />
            <div class="lan-info">
              <div class="lan-row">
                <button v-if="!info" class="lan-primary" :disabled="loading" @click="startService">
                  启动快传服务
                </button>
                <button v-else class="lan-btn" @click="stopService">停止服务</button>
                <span class="lan-status">{{ statusMsg || '同一 Wi-Fi 下手机扫码即可互传' }}</span>
              </div>
              <div v-if="info" class="lan-url">
                <div>访问地址: <b>{{ info.url }}</b></div>
                <div>访问令牌: <b>{{ info.token }}</b></div>
                <div>接收目录: <b>Downloads\StellarDrop</b></div>
              </div>
            </div>
          </div>

          <div class="lan-share">
            <label class="lan-label">共享文字给手机</label>
            <textarea v-model="sharedText" class="lan-textarea" rows="2" placeholder="输入要发给手机的文本或链接..." />
            <label class="lan-label">共享文件路径（每行一个本地文件路径）</label>
            <textarea v-model="sharedFilesText" class="lan-textarea" rows="2" placeholder="C:\path\to\file.zip" />
            <button class="lan-primary" :disabled="!info" @click="updateShared">更新共享内容</button>
          </div>

          <div v-if="props.receivedFiles?.length" class="lan-received">
            <div class="lan-label">本次已接收文件:</div>
            <div v-for="(file, idx) in props.receivedFiles" :key="idx" class="lan-file-item">
              {{ file }}
            </div>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.lan-backdrop {
  position: fixed;
  inset: 0;
  z-index: 9000;
  background: rgba(5, 8, 18, 0.72);
  backdrop-filter: blur(8px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
}

.lan-modal {
  width: min(680px, 94vw);
  max-height: 86vh;
  background: rgba(15, 22, 42, 0.96);
  border: 1px solid rgba(130, 170, 255, 0.3);
  border-radius: 14px;
  color: #eaf0ff;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.lan-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.lan-title {
  font-size: 15px;
  font-weight: 600;
}

.lan-close {
  border: none;
  background: rgba(255, 255, 255, 0.08);
  color: #eef4ff;
  border-radius: 6px;
  padding: 4px 10px;
  cursor: pointer;
}

.lan-body {
  padding: 16px;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.lan-top {
  display: flex;
  gap: 16px;
  align-items: center;
  flex-wrap: wrap;
}

.lan-qr {
  width: 148px;
  height: 148px;
  background: #ffffff;
  border-radius: 10px;
  padding: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.lan-qr :deep(svg) {
  width: 100%;
  height: 100%;
}

.lan-info {
  flex: 1;
  min-width: 240px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.lan-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.lan-primary,
.lan-btn {
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid rgba(110, 175, 255, 0.45);
  background: rgba(88, 166, 255, 0.22);
  color: #eef5ff;
  font-size: 12px;
  cursor: pointer;
}

.lan-btn {
  border-color: rgba(255, 255, 255, 0.16);
  background: rgba(255, 255, 255, 0.08);
}

.lan-status {
  font-size: 12px;
  color: rgba(210, 224, 255, 0.75);
}

.lan-url {
  font-size: 12px;
  line-height: 1.7;
  background: rgba(255, 255, 255, 0.05);
  padding: 10px;
  border-radius: 8px;
  word-break: break-all;
}

.lan-share {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.lan-label {
  font-size: 12px;
  color: rgba(210, 224, 255, 0.8);
}

.lan-textarea {
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: rgba(7, 11, 22, 0.85);
  color: #eaf0ff;
  font-size: 12px;
}

.lan-received {
  padding: 10px;
  border-radius: 8px;
  background: rgba(65, 195, 125, 0.12);
  border: 1px solid rgba(65, 195, 125, 0.3);
  font-size: 12px;
}

.lan-file-item {
  margin-top: 4px;
  font-family: Consolas, monospace;
}
</style>
