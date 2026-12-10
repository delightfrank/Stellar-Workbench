<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from 'vue';
import {
  DEFAULT_AI_CONFIG,
  parseAiCategorizePlan,
  sendAiChat,
  type AiCategorizeSuggestion,
  type AiChatMessage,
  type AiConfig,
} from '@/core/ai/aiClient';
import { tauriBridge } from '@/core/tauri-bridge';
import type { DesktopItem } from '@/core/plugin-host/types';

const props = defineProps<{
  open: boolean;
  initialPrompt?: string;
  inboxItems: DesktopItem[];
  allBoxes: Array<{ id: string; label: string }>;
}>();

const emit = defineEmits<{
  close: [];
  applyCategorize: [plan: AiCategorizeSuggestion[]];
}>();

const aiConfig = ref<AiConfig>({ ...DEFAULT_AI_CONFIG });
const showConfig = ref(false);
const messages = ref<AiChatMessage[]>([]);
const inputDraft = ref('');
const loading = ref(false);
const pendingPlan = ref<AiCategorizeSuggestion[] | null>(null);
const listRef = ref<HTMLElement | null>(null);

async function saveAiConfig(): Promise<void> {
  await tauriBridge.pluginStorageSet('com.stellar.ai-copilot', 'config', aiConfig.value);
  showConfig.value = false;
}

async function scrollBottom(): Promise<void> {
  await nextTick();
  if (listRef.value) {
    listRef.value.scrollTop = listRef.value.scrollHeight;
  }
}

async function sendPrompt(text?: string): Promise<void> {
  const q = (text ?? inputDraft.value).trim();
  if (!q || loading.value) return;
  if (!text) inputDraft.value = '';

  if (!aiConfig.value.apiKey.trim()) {
    showConfig.value = true;
    messages.value.push({
      role: 'assistant',
      content: '请先在上方填入你的 API Key（支持 DeepSeek、OpenAI 兼容接口或 Gemini，密钥仅保存在本地）。',
    });
    return;
  }

  messages.value.push({ role: 'user', content: q });
  loading.value = true;
  await scrollBottom();

  try {
    const reply = await sendAiChat(aiConfig.value, [
      {
        role: 'system',
        content: '你是星空工作台（Stellar Workbench）内置的轻量 AI 副驾助手，回答简洁高效。',
      },
      ...messages.value.slice(-10),
    ]);
    messages.value.push({ role: 'assistant', content: reply });
  } catch (err) {
    messages.value.push({
      role: 'assistant',
      content: `请求失败：${err instanceof Error ? err.message : String(err)}`,
    });
  } finally {
    loading.value = false;
    await scrollBottom();
  }
}

async function runSmartCategorize(): Promise<void> {
  if (props.inboxItems.length === 0) {
    messages.value.push({ role: 'assistant', content: '当前星尘收件箱为空，无需整理 ✦' });
    return;
  }
  if (!aiConfig.value.apiKey.trim()) {
    showConfig.value = true;
    return;
  }

  loading.value = true;
  pendingPlan.value = null;
  messages.value.push({
    role: 'user',
    content: `帮我智能分类收件箱中的 ${props.inboxItems.length} 个桌面图标`,
  });
  await scrollBottom();

  const itemsBrief = props.inboxItems.slice(0, 40).map((i) => ({
    name: i.alias || i.name,
    path: i.path,
    isDir: i.isDir,
  }));
  const boxesBrief = props.allBoxes.map((b) => ({ id: b.id, label: b.label }));

  try {
    const reply = await sendAiChat(aiConfig.value, [
      {
        role: 'system',
        content:
          '你是桌面图标分类助手。请根据用户提供的分类盒列表和待分类图标，输出纯 JSON 数组：[{"boxId":"...","itemPaths":["..."]}]，只包含能明确归类的图标，不要多余解释。',
      },
      {
        role: 'user',
        content: `分类盒：${JSON.stringify(boxesBrief)}\n待分类图标：${JSON.stringify(itemsBrief)}`,
      },
    ]);
    const plan = parseAiCategorizePlan(reply);
    if (plan.length > 0) {
      pendingPlan.value = plan;
      const total = plan.reduce((s, p) => s + p.itemPaths.length, 0);
      messages.value.push({
        role: 'assistant',
        content: `已生成归类方案，可自动将 ${total} 个图标整理到对应分类盒中。点击下方按钮即可一键应用！`,
      });
    } else {
      messages.value.push({ role: 'assistant', content: reply });
    }
  } catch (err) {
    messages.value.push({
      role: 'assistant',
      content: `智能分类失败：${err instanceof Error ? err.message : String(err)}`,
    });
  } finally {
    loading.value = false;
    await scrollBottom();
  }
}

watch(
  () => props.open,
  (val) => {
    if (val && props.initialPrompt?.trim()) {
      void sendPrompt(props.initialPrompt);
    }
  },
);

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<AiConfig>('com.stellar.ai-copilot', 'config');
  if (saved) aiConfig.value = { ...DEFAULT_AI_CONFIG, ...saved };
});
</script>

<template>
  <aside v-if="open" class="ai-drawer" @click.stop>
    <header class="ai-header">
      <div class="ai-title">
        <span class="star">✦</span>
        <span>AI 工作台副驾</span>
      </div>
      <div class="ai-head-actions">
        <button type="button" class="mini-pill" @click="showConfig = !showConfig">API 设置</button>
        <button type="button" class="mini-pill" @click="messages = []; pendingPlan = null">清空</button>
        <button type="button" class="close-btn" @click="emit('close')">✕</button>
      </div>
    </header>

    <div v-if="showConfig" class="ai-config-panel">
      <select v-model="aiConfig.provider">
        <option value="openai">OpenAI 兼容 (DeepSeek / 硅基流动 / Ollama 等)</option>
        <option value="gemini">Google Gemini 官方 API</option>
      </select>
      <input
        v-model="aiConfig.baseUrl"
        type="text"
        placeholder="Base URL (如 https://api.deepseek.com/v1)"
      />
      <input v-model="aiConfig.model" type="text" placeholder="模型名 (如 deepseek-chat / gemini-2.5-flash)" />
      <input v-model="aiConfig.apiKey" type="password" placeholder="填入你的 API Key（仅存本地）" />
      <button type="button" class="save-btn" @click="saveAiConfig">保存 API 配置</button>
    </div>

    <div class="ai-skills">
      <button type="button" class="skill-chip" @click="runSmartCategorize">
        🗂 智能整理收件箱 ({{ inboxItems.length }})
      </button>
    </div>

    <div ref="listRef" class="ai-messages">
      <div v-if="messages.length === 0" class="ai-welcome">
        支持自带 API Key（BYOK），不填 Key 零后台开销。<br />
        你可以让我帮你整理收件箱图标，或随时问答。
      </div>
      <div
        v-for="(m, idx) in messages"
        :key="idx"
        class="msg-bubble"
        :class="m.role"
      >
        {{ m.content }}
      </div>
      <button
        v-if="pendingPlan"
        type="button"
        class="apply-plan-btn"
        @click="emit('applyCategorize', pendingPlan); pendingPlan = null"
      >
        ✦ 一键应用 AI 归类方案
      </button>
      <div v-if="loading" class="loading-tip">思考中…</div>
    </div>

    <footer class="ai-input-bar">
      <input
        v-model="inputDraft"
        type="text"
        placeholder="向 AI 工作台助手提问…"
        @keydown.enter="sendPrompt()"
      />
      <button type="button" class="send-btn" :disabled="loading" @click="sendPrompt()">发送</button>
    </footer>
  </aside>
</template>

<style scoped>
.ai-drawer {
  position: fixed;
  top: 16px;
  right: 16px;
  bottom: 16px;
  width: 370px;
  z-index: 80;
  display: flex;
  flex-direction: column;
  background: var(--sw-surface-elevated);
  backdrop-filter: blur(22px);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow);
}

.ai-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 14px;
  border-bottom: 1px solid var(--sw-border);
}

.ai-title {
  display: flex;
  align-items: center;
  gap: 6px;
  font-weight: 600;
}

.star {
  color: var(--sw-accent);
}

.ai-head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.mini-pill {
  padding: 3px 8px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  cursor: pointer;
}

.close-btn {
  border: none;
  background: transparent;
  cursor: pointer;
}

.ai-config-panel {
  padding: 10px 14px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  border-bottom: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.3);
}

.ai-config-panel input,
.ai-config-panel select {
  padding: 6px 8px;
  font-size: 12px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.65);
}

.save-btn,
.apply-plan-btn {
  padding: 6px 10px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  cursor: pointer;
  font-size: 12px;
}

.ai-skills {
  padding: 8px 14px;
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  border-bottom: 1px solid rgba(180, 206, 255, 0.08);
}

.skill-chip {
  padding: 4px 10px;
  font-size: 11.5px;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: var(--sw-surface);
  cursor: pointer;
}

.ai-messages {
  flex: 1;
  overflow-y: auto;
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ai-welcome {
  padding: 20px 10px;
  text-align: center;
  font-size: 12px;
  color: var(--sw-text-muted);
  line-height: 1.6;
}

.msg-bubble {
  padding: 8px 11px;
  border-radius: 10px;
  font-size: 12.5px;
  line-height: 1.5;
  white-space: pre-wrap;
  word-break: break-word;
}

.msg-bubble.user {
  align-self: flex-end;
  max-width: 85%;
  background: var(--sw-accent-soft);
  border: 1px solid var(--sw-border-strong);
}

.msg-bubble.assistant {
  align-self: flex-start;
  max-width: 92%;
  background: rgba(8, 12, 24, 0.36);
  border: 1px solid var(--sw-border);
}

.loading-tip {
  font-size: 11.5px;
  color: var(--sw-text-muted);
}

.ai-input-bar {
  display: flex;
  gap: 6px;
  padding: 10px 14px;
  border-top: 1px solid var(--sw-border);
}

.ai-input-bar input {
  flex: 1;
  padding: 7px 10px;
  font-size: 12.5px;
  border-radius: 8px;
  border: 1px solid var(--sw-border);
  background: rgba(8, 12, 24, 0.45);
  outline: none;
}

.send-btn {
  padding: 7px 14px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  cursor: pointer;
}
</style>
