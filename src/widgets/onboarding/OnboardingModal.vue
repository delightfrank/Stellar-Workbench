<script setup lang="ts">
import { ref, watch } from 'vue';
import ToggleSwitch from '@/core/ui/ToggleSwitch.vue';
import { THEME_PRESETS } from '@/core/theme/themes';
import { IDENTITY_PRESETS, type IdentityPresetId } from '@/core/workspace/presets';
import { DEFAULT_AI_CONFIG, type AiConfig } from '@/core/ai/aiClient';
import type { ThemeId } from '@/core/plugin-host/types';

const props = defineProps<{
  open: boolean;
  desktopCount: number;
  currentThemeId: ThemeId;
}>();

const emit = defineEmits<{
  close: [];
  previewTheme: [themeId: ThemeId];
  complete: [
    payload: {
      presetId: IdentityPresetId;
      themeId: ThemeId;
      hideNativeIcons: boolean;
      aiConfig?: AiConfig;
    },
  ];
}>();

const step = ref<1 | 2 | 3 | 4>(1);
const selectedPreset = ref<IdentityPresetId>('office');
const selectedTheme = ref<ThemeId>(props.currentThemeId || 'starlight-mist');
const hideNativeIcons = ref(true);
const aiDraft = ref<AiConfig>({ ...DEFAULT_AI_CONFIG });

const CURATED_THEMES = THEME_PRESETS.filter((t) =>
  ['starlight-mist', 'midnight-obsidian', 'aurora-cyan', 'frosted-slate'].includes(t.id),
);

watch(
  () => props.open,
  (val) => {
    if (val) {
      step.value = 1;
      selectedTheme.value = props.currentThemeId || 'starlight-mist';
    }
  },
);

function pickTheme(id: ThemeId): void {
  selectedTheme.value = id;
  emit('previewTheme', id);
}

function finish(): void {
  emit('complete', {
    presetId: selectedPreset.value,
    themeId: selectedTheme.value,
    hideNativeIcons: hideNativeIcons.value,
    aiConfig: aiDraft.value.apiKey.trim() ? { ...aiDraft.value } : undefined,
  });
}
</script>

<template>
  <Transition name="sw-modal">
    <div v-if="open" class="ob-backdrop">
      <div class="ob-modal" @click.stop>
        <header class="ob-header">
          <div class="ob-brand">✦ 欢迎使用星空工作台</div>
          <div class="ob-steps">
            <span :class="{ active: step >= 1 }">1. 场景</span>
            <span :class="{ active: step >= 2 }">2. 氛围</span>
            <span :class="{ active: step >= 3 }">3. AI 接入</span>
            <span :class="{ active: step >= 4 }">4. 接管</span>
          </div>
        </header>

        <div v-if="step === 1" class="ob-body">
          <h3>选择你的主要使用场景</h3>
          <p class="ob-sub">将为你自动创建专属星域与分类盒，并匹配百款常见软件词库</p>
          <div class="ob-grid">
            <button
              v-for="p in IDENTITY_PRESETS"
              :key="p.id"
              type="button"
              class="ob-card"
              :class="{ active: selectedPreset === p.id }"
              @click="selectedPreset = p.id"
            >
              <div class="ob-card-title">{{ p.title }}</div>
              <div class="ob-card-sub">{{ p.subtitle }}</div>
              <div class="ob-tags">
                <span v-for="t in p.tags" :key="t" class="ob-tag">{{ t }}</span>
              </div>
            </button>
          </div>
        </div>

        <div v-else-if="step === 2" class="ob-body">
          <h3>挑选喜欢的桌面氛围</h3>
          <p class="ob-sub">点击即可实时预览，后续随时可在设置中心微调透明度与壁纸</p>
          <div class="ob-grid">
            <button
              v-for="t in CURATED_THEMES"
              :key="t.id"
              type="button"
              class="ob-card ob-theme-card"
              :class="{ active: selectedTheme === t.id }"
              @click="pickTheme(t.id)"
            >
              <span class="ob-swatch" :style="{ background: t.previewColor }" />
              <div>
                <div class="ob-card-title">{{ t.name }}</div>
                <div class="ob-card-sub">{{ t.isLight ? '通透浅色磨砂' : '深邃护眼毛玻璃' }}</div>
              </div>
            </button>
          </div>
        </div>

        <div v-else-if="step === 3" class="ob-body">
          <h3>接入 AI 副驾（可选，可跳过）</h3>
          <p class="ob-sub">
            选填：接入后可开启自然语言复杂编排；不填也可免费使用全部离线指令，直接点「下一步」即可。
          </p>
          <div class="ob-ai-form">
            <select v-model="aiDraft.provider" class="ob-input">
              <option value="openai">OpenAI / DeepSeek 兼容接口</option>
              <option value="gemini">Google Gemini</option>
            </select>
            <input
              v-model="aiDraft.baseUrl"
              class="ob-input"
              type="text"
              placeholder="Base URL (如 https://api.deepseek.com/v1)"
            />
            <input
              v-model="aiDraft.model"
              class="ob-input"
              type="text"
              placeholder="模型名 (如 deepseek-chat / gemini-2.5-flash)"
            />
            <input
              v-model="aiDraft.apiKey"
              class="ob-input"
              type="password"
              placeholder="填入 API Key（仅存本地，留空则跳过）"
            />
          </div>
        </div>

        <div v-else class="ob-body">
          <h3>准备接管你的桌面</h3>
          <p class="ob-sub">已扫描到桌面 {{ desktopCount }} 个项目，即将为你自动归类整理</p>
          <div class="ob-trust-list">
            <div class="ob-trust-item">✓ <b>零侵入只读</b>：绝不移动、重命名或破坏原桌面文件</div>
            <div class="ob-trust-item">✓ <b>极轻量纯本地</b>：无广告无弹窗，离线秒开</div>
            <div class="ob-trust-item">✓ <b>随时可还原</b>：退出工作台自动恢复原生桌面图标</div>
          </div>
          <div class="ob-toggle-row">
            <span>隐藏 Windows 原生桌面图标（推荐）</span>
            <ToggleSwitch v-model="hideNativeIcons" />
          </div>
        </div>

        <footer class="ob-footer">
          <button type="button" class="ob-skip" @click="emit('close')">跳过引导</button>
          <div class="ob-nav-btns">
            <button v-if="step > 1" type="button" class="ob-btn" @click="step = (step - 1) as 1 | 2 | 3">
              上一步
            </button>
            <button
              v-if="step < 4"
              type="button"
              class="ob-btn ob-primary"
              @click="step = (step + 1) as 2 | 3 | 4"
            >
              {{ step === 3 && !aiDraft.apiKey.trim() ? '跳过此步' : '下一步' }}
            </button>
            <button v-else type="button" class="ob-btn ob-primary" @click="finish">
              ✨ 一键整理 {{ desktopCount }} 个项目并开始
            </button>
          </div>
        </footer>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.ob-backdrop {
  position: fixed;
  inset: 0;
  z-index: 95;
  display: grid;
  place-items: center;
  background: rgba(4, 8, 18, 0.52);
  backdrop-filter: blur(8px);
}

.ob-modal {
  width: min(640px, 92vw);
  background: var(--sw-surface-elevated);
  border: 1px solid var(--sw-border-strong);
  border-radius: 20px;
  box-shadow: 0 24px 64px rgba(2, 5, 16, 0.6), var(--sw-highlight);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  color: var(--sw-text);
}

.ob-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 22px;
  border-bottom: 1px solid var(--sw-border);
}

.ob-brand {
  font-size: 15px;
  font-weight: 600;
  color: var(--sw-starlight);
}

.ob-steps {
  display: flex;
  gap: 12px;
  font-size: 12px;
  color: var(--sw-text-muted);
}

.ob-steps span.active {
  color: var(--sw-accent);
  font-weight: 600;
}

.ob-body {
  padding: 20px 22px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.ob-body h3 {
  margin: 0;
  font-size: 17px;
}

.ob-sub {
  margin: 0;
  font-size: 12.5px;
  color: var(--sw-text-muted);
}

.ob-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
  margin-top: 4px;
}

.ob-card {
  padding: 12px 14px;
  border-radius: 14px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.04);
  text-align: left;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 6px;
  transition: border-color 150ms ease, background 150ms ease;
}

.ob-card.active {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.ob-theme-card {
  flex-direction: row;
  align-items: center;
  gap: 12px;
}

.ob-swatch {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  flex-shrink: 0;
  border: 2px solid rgba(255, 255, 255, 0.35);
}

.ob-card-title {
  font-size: 14px;
  font-weight: 600;
}

.ob-card-sub {
  font-size: 11.5px;
  color: var(--sw-text-muted);
}

.ob-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 2px;
}

.ob-tag {
  font-size: 10.5px;
  padding: 2px 6px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  color: var(--sw-text-muted);
}

.ob-trust-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sw-border);
  font-size: 12.5px;
}

.ob-toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid var(--sw-border);
  font-size: 13px;
}

.ob-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 22px;
  border-top: 1px solid var(--sw-border);
}

.ob-skip {
  border: none;
  background: transparent;
  color: var(--sw-text-muted);
  font-size: 12px;
  cursor: pointer;
}

.ob-nav-btns {
  display: flex;
  gap: 8px;
}

.ob-btn {
  padding: 7px 14px;
  border-radius: 10px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.06);
  font-size: 12.5px;
  cursor: pointer;
}

.ob-btn.ob-primary {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
  color: var(--sw-starlight);
  font-weight: 600;
}

.ob-ai-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ob-input {
  padding: 8px 10px;
  border-radius: 10px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.45);
  color: var(--sw-text);
  font-size: 12.5px;
  outline: none;
}
</style>
