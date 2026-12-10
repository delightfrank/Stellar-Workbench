<script setup lang="ts">
import { computed, ref } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import { inspectUint32, parseUint32Input, swapEndian32, toggleBit32 } from '@/core/toolbox/bitLab';
import type { ChecksumResult, PickedColor } from '@/core/plugin-host/types';

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

type TabId = 'color' | 'bit' | 'encode' | 'checksum';
const activeTab = ref<TabId>('color');

// 1. 屏幕取色器
const pickedColor = ref<PickedColor | null>(null);
const pickingColor = ref(false);
const colorHint = ref('');

async function doPickColor() {
  pickingColor.value = true;
  colorHint.value = '正在抓取当前鼠标位置像素...';
  try {
    pickedColor.value = await tauriBridge.pickScreenColor();
    colorHint.value = '已抓取（可点击数值复制）';
  } catch (err) {
    colorHint.value = err instanceof Error ? err.message : String(err);
  } finally {
    pickingColor.value = false;
  }
}

async function copyText(val: string) {
  try {
    await navigator.clipboard.writeText(val);
    colorHint.value = `已复制: ${val}`;
  } catch {
    colorHint.value = '复制失败';
  }
}

// 2. 位运算与寄存器可视化
const bitInput = ref('0xA55A00FF');
const bitState = computed(() => {
  const parsed = parseUint32Input(bitInput.value);
  return inspectUint32(parsed ?? 0);
});
const bitValid = computed(() => parseUint32Input(bitInput.value) !== null);

function onToggleBit(bit: number) {
  const next = toggleBit32(bitState.value.u32, bit);
  bitInput.value = `0x${(next >>> 0).toString(16).toUpperCase().padStart(8, '0')}`;
}

function onSwapEndian() {
  const next = swapEndian32(bitState.value.u32);
  bitInput.value = `0x${(next >>> 0).toString(16).toUpperCase().padStart(8, '0')}`;
}

// 3. JSON / Base64 / 时间戳
const codecInput = ref('{"workbench":"stellar","version":6}');
const codecOutput = ref('');
const tsInput = ref(String(Math.floor(Date.now() / 1000)));
const tsResult = computed(() => {
  const n = Number(tsInput.value.trim());
  if (!Number.isFinite(n)) return '无效时间戳';
  const ms = Math.abs(n) < 1e12 ? n * 1000 : n;
  const d = new Date(ms);
  return Number.isNaN(d.getTime()) ? '无效时间戳' : d.toLocaleString();
});

function formatJson() {
  try {
    codecOutput.value = JSON.stringify(JSON.parse(codecInput.value), null, 2);
  } catch (err) {
    codecOutput.value = `JSON 解析失败: ${err instanceof Error ? err.message : String(err)}`;
  }
}

function encodeBase64() {
  try {
    codecOutput.value = btoa(unescape(encodeURIComponent(codecInput.value)));
  } catch (err) {
    codecOutput.value = `编码失败: ${err instanceof Error ? err.message : String(err)}`;
  }
}

function decodeBase64() {
  try {
    codecOutput.value = decodeURIComponent(escape(atob(codecInput.value.trim())));
  } catch (err) {
    codecOutput.value = `解码失败: ${err instanceof Error ? err.message : String(err)}`;
  }
}

// 4. CRC / SHA256 校验
const checksumInput = ref('123456789');
const checksumIsHex = ref(false);
const checksumIsFile = ref(false);
const checksumResult = ref<ChecksumResult | null>(null);
const checksumError = ref('');

async function runChecksum() {
  checksumError.value = '';
  try {
    checksumResult.value = await tauriBridge.computeChecksum(
      checksumInput.value,
      checksumIsFile.value,
      checksumIsHex.value,
    );
  } catch (err) {
    checksumError.value = err instanceof Error ? err.message : String(err);
  }
}
</script>

<template>
  <Teleport to="body">
    <div v-if="props.visible" class="tb-backdrop" @click.self="emit('close')">
      <div class="tb-modal">
        <header class="tb-header">
          <div class="tb-title">🧰 离线工程师百宝箱</div>
          <button class="tb-close" @click="emit('close')">✕</button>
        </header>

        <nav class="tb-tabs">
          <button :class="{ active: activeTab === 'color' }" @click="activeTab = 'color'">取色器</button>
          <button :class="{ active: activeTab === 'bit' }" @click="activeTab = 'bit'">位运算 / 寄存器</button>
          <button :class="{ active: activeTab === 'encode' }" @click="activeTab = 'encode'">JSON / Base64 / 时间戳</button>
          <button :class="{ active: activeTab === 'checksum' }" @click="activeTab = 'checksum'">CRC / SHA-256</button>
        </nav>

        <section v-if="activeTab === 'color'" class="tb-body">
          <div class="tb-row">
            <button class="tb-primary" :disabled="pickingColor" @click="doPickColor">
              {{ pickingColor ? '抓取中...' : '抓取当前鼠标像素' }}
            </button>
            <span class="tb-hint">{{ colorHint || '将鼠标悬停在目标像素上后点击或用快捷键触发' }}</span>
          </div>

          <div v-if="pickedColor" class="color-card">
            <div class="color-swatch" :style="{ background: pickedColor.hex }" />
            <div class="color-values">
              <button class="val-chip" @click="copyText(pickedColor.hex)">HEX: {{ pickedColor.hex }}</button>
              <button class="val-chip" @click="copyText(pickedColor.rgb)">RGB: {{ pickedColor.rgb }}</button>
              <button class="val-chip" @click="copyText(pickedColor.rgb565)">RGB565: {{ pickedColor.rgb565 }}</button>
              <span class="coord-text">坐标: ({{ pickedColor.x }}, {{ pickedColor.y }})</span>
            </div>
          </div>
        </section>

        <section v-else-if="activeTab === 'bit'" class="tb-body">
          <div class="tb-row">
            <input v-model="bitInput" class="tb-input" placeholder="输入 0xFF / 0b1010 / 十进制" />
            <button class="tb-btn" @click="onSwapEndian">大小端翻转</button>
          </div>
          <div v-if="!bitValid" class="tb-error">请输入合法的 32 位整数（十进制、0x 十六进制或 0b 二进制）</div>
          <div class="bit-summary">
            <span>HEX(BE): <b>{{ bitState.hexBE }}</b></span>
            <span>U32: <b>{{ bitState.u32 }}</b></span>
            <span>INT32: <b>{{ bitState.i32 }}</b></span>
          </div>
          <div class="bit-grid">
            <button
              v-for="bit in 32"
              :key="32 - bit"
              class="bit-cell"
              :class="{ on: bitState.bits[32 - bit] === 1 }"
              @click="onToggleBit(32 - bit)"
            >
              <span class="bit-idx">{{ 32 - bit }}</span>
              <span class="bit-val">{{ bitState.bits[32 - bit] }}</span>
            </button>
          </div>
        </section>

        <section v-else-if="activeTab === 'encode'" class="tb-body">
          <textarea v-model="codecInput" class="tb-textarea" rows="4" placeholder="输入 JSON 或文本..." />
          <div class="tb-row">
            <button class="tb-btn" @click="formatJson">JSON 格式化</button>
            <button class="tb-btn" @click="encodeBase64">Base64 编码</button>
            <button class="tb-btn" @click="decodeBase64">Base64 解码</button>
          </div>
          <textarea v-model="codecOutput" class="tb-textarea" rows="4" readonly placeholder="输出结果..." />
          <div class="tb-row">
            <input v-model="tsInput" class="tb-input" placeholder="Unix 时间戳 (秒/毫秒)" />
            <span class="tb-hint">本地时间: {{ tsResult }}</span>
          </div>
        </section>

        <section v-else class="tb-body">
          <div class="tb-row">
            <input v-model="checksumInput" class="tb-input" placeholder="输入文本、HEX 字节串或文件路径" />
            <button class="tb-primary" @click="runChecksum">计算校验</button>
          </div>
          <div class="tb-row">
            <label class="tb-check"><input v-model="checksumIsHex" type="checkbox" /> 按 HEX 字节解析</label>
            <label class="tb-check"><input v-model="checksumIsFile" type="checkbox" /> 输入为本地文件路径</label>
          </div>
          <div v-if="checksumError" class="tb-error">{{ checksumError }}</div>
          <div v-if="checksumResult" class="checksum-box">
            <div>字节数: <b>{{ checksumResult.byteLen }}</b></div>
            <div>CRC16-Modbus: <b>{{ checksumResult.crc16Modbus }}</b></div>
            <div>CRC32-IEEE: <b>{{ checksumResult.crc32 }}</b></div>
            <div>SHA-256: <b class="mono">{{ checksumResult.sha256 }}</b></div>
          </div>
        </section>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.tb-backdrop {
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

.tb-modal {
  width: min(760px, 94vw);
  max-height: 86vh;
  background: rgba(15, 22, 42, 0.96);
  border: 1px solid rgba(130, 170, 255, 0.3);
  border-radius: 14px;
  color: #eaf0ff;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.tb-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.tb-title {
  font-size: 15px;
  font-weight: 600;
}

.tb-close {
  border: none;
  background: rgba(255, 255, 255, 0.08);
  color: #eef4ff;
  border-radius: 6px;
  padding: 4px 10px;
  cursor: pointer;
}

.tb-tabs {
  display: flex;
  gap: 6px;
  padding: 10px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  flex-wrap: wrap;
}

.tb-tabs button {
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: rgba(255, 255, 255, 0.05);
  color: #cfdcf7;
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 12px;
  cursor: pointer;
}

.tb-tabs button.active {
  background: rgba(88, 166, 255, 0.24);
  border-color: rgba(108, 180, 255, 0.55);
  color: #ffffff;
}

.tb-body {
  padding: 16px;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.tb-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.tb-primary,
.tb-btn {
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid rgba(110, 175, 255, 0.45);
  background: rgba(88, 166, 255, 0.22);
  color: #eef5ff;
  font-size: 12px;
  cursor: pointer;
}

.tb-btn {
  border-color: rgba(255, 255, 255, 0.16);
  background: rgba(255, 255, 255, 0.08);
}

.tb-input,
.tb-textarea {
  flex: 1;
  min-width: 220px;
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: rgba(7, 11, 22, 0.85);
  color: #eaf0ff;
  font-family: Consolas, monospace;
  font-size: 12px;
}

.tb-hint {
  font-size: 12px;
  color: rgba(210, 224, 255, 0.72);
}

.tb-error {
  font-size: 12px;
  color: #ff8a8a;
}

.color-card {
  display: flex;
  gap: 14px;
  align-items: center;
  padding: 12px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.05);
}

.color-swatch {
  width: 56px;
  height: 56px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.25);
  flex-shrink: 0;
}

.color-values {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
}

.val-chip {
  padding: 5px 10px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.18);
  background: rgba(0, 0, 0, 0.25);
  color: #eef4ff;
  font-family: Consolas, monospace;
  font-size: 12px;
  cursor: pointer;
}

.coord-text {
  font-size: 12px;
  color: rgba(210, 224, 255, 0.75);
}

.bit-summary {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
  font-family: Consolas, monospace;
  font-size: 12px;
}

.bit-grid {
  display: grid;
  grid-template-columns: repeat(8, 1fr);
  gap: 6px;
}

.bit-cell {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 6px 4px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(255, 255, 255, 0.04);
  color: #c5d4f5;
  cursor: pointer;
}

.bit-cell.on {
  background: rgba(74, 178, 255, 0.28);
  border-color: rgba(110, 195, 255, 0.65);
  color: #ffffff;
}

.bit-idx {
  font-size: 10px;
  opacity: 0.65;
}

.bit-val {
  font-family: Consolas, monospace;
  font-size: 13px;
  font-weight: 600;
}

.tb-check {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
}

.checksum-box {
  padding: 12px;
  border-radius: 10px;
  background: rgba(7, 11, 22, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.1);
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
}

.mono {
  font-family: Consolas, monospace;
  word-break: break-all;
}
</style>
