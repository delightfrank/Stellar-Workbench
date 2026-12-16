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
import {
  buildAgentSystemPrompt,
  parseAgentResponse,
  parseLocalWorkbenchCommand,
  type WorkbenchAction,
  type WorkbenchAgentContext,
} from '@/core/ai/workbenchAgent';
import { tauriBridge } from '@/core/tauri-bridge';
import type { DesktopItem } from '@/core/plugin-host/types';

export interface AgentExecutionResult {
  text: string;
  suggestPinPluginId?: string;
  suggestPinTitle?: string;
}

const props = defineProps<{
  open: boolean;
  initialPrompt?: string;
  categorizeTrigger?: number;
  inboxItems: DesktopItem[];
  allBoxes: Array<{ id: string; label: string }>;
  agentContext: WorkbenchAgentContext;
  executeActions: (actions: WorkbenchAction[]) => Promise<AgentExecutionResult[]>;
}>();

const emit = defineEmits<{
  close: [];
  applyCategorize: [plan: AiCategorizeSuggestion[]];
}>();

const aiConfig = ref<AiConfig>({ ...DEFAULT_AI_CONFIG });
const showConfig = ref(false);
const messages = ref<
  Array<
    AiChatMessage & {
      executedSummaries?: string[];
      suggestPins?: Array<{ pluginId: string; title: string }>;
    }
  >
>([]);
const inputDraft = ref('');
const loading = ref(false);
const pendingPlan = ref<AiCategorizeSuggestion[] | null>(null);
const pendingConfirmActions = ref<WorkbenchAction[]>([]);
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

async function dispatchAgentActions(
  replyText: string,
  actions: WorkbenchAction[],
): Promise<void> {
  const safeActions = actions.filter((a) => a.risk === 'safe');
  const confirmActions = actions.filter((a) => a.risk === 'confirm');
  let executedSummaries: string[] = [];
  const suggestPins: Array<{ pluginId: string; title: string }> = [];
  if (safeActions.length > 0) {
    const results = await props.executeActions(safeActions);
    executedSummaries = results.map((r) => r.text);
    for (const r of results) {
      if (
        r.suggestPinPluginId &&
        r.suggestPinTitle &&
        !suggestPins.some((p) => p.pluginId === r.suggestPinPluginId)
      ) {
        suggestPins.push({ pluginId: r.suggestPinPluginId, title: r.suggestPinTitle });
      }
    }
  }
  if (confirmActions.length > 0) {
    pendingConfirmActions.value = confirmActions;
  }
  messages.value.push({
    role: 'assistant',
    content: replyText || (executedSummaries.length > 0 ? '已为你执行以下操作：' : '已完成。'),
    executedSummaries,
    suggestPins,
  });
}

async function confirmPendingActions(): Promise<void> {
  if (pendingConfirmActions.value.length === 0) return;
  const actions = [...pendingConfirmActions.value];
  pendingConfirmActions.value = [];
  const results = await props.executeActions(actions);
  messages.value.push({
    role: 'assistant',
    content: '已确认并执行操作：',
    executedSummaries: results.map((r) => r.text),
  });
  await scrollBottom();
}

async function pinSuggestedWidget(pluginId: string, title: string): Promise<void> {
  const widget = props.agentContext.widgets.find((w) => w.pluginId === pluginId);
  await props.executeActions([
    {
      type: 'add_widget',
      risk: 'safe',
      summary: `固定组件「${title}」到桌面`,
      pluginId,
      title,
      w: widget?.defaultW ?? 4,
      h: widget?.defaultH ?? 4,
    },
  ]);
}

async function sendPrompt(text?: string): Promise<void> {
  const q = (text ?? inputDraft.value).trim();
  if (!q || loading.value) return;
  if (!text) inputDraft.value = '';

  const localMatched = parseLocalWorkbenchCommand(q, props.agentContext);
  if (!aiConfig.value.apiKey.trim()) {
    messages.value.push({ role: 'user', content: q });
    if (localMatched) {
      await dispatchAgentActions(localMatched.reply, localMatched.actions);
    } else {
      showConfig.value = true;
      messages.value.push({
        role: 'assistant',
        content:
          '未识别到离线快捷指令。你可以直接说：\n• 「打开 微信」「启动 办公模式」\n• 「新建星域 摸鱼」「新建分类盒 常用工具」\n• 「添加 番茄钟 / 多窗口分屏」「切换 极光青 主题」\n• 「一键整理桌面」「隐藏原生桌面图标」\n如需自由对话与复杂编排，请在上方填入 API Key。',
      });
    }
    await scrollBottom();
    return;
  }

  messages.value.push({ role: 'user', content: q });
  loading.value = true;
  await scrollBottom();

  try {
    const reply = await sendAiChat(aiConfig.value, [
      {
        role: 'system',
        content: buildAgentSystemPrompt(props.agentContext),
      },
      ...messages.value.slice(-10).map((m) => ({ role: m.role, content: m.content })),
    ]);
    const parsed = parseAgentResponse(reply, props.agentContext);
    await dispatchAgentActions(parsed.text, parsed.actions);
    const catPlan = parseAiCategorizePlan(reply, props.inboxItems, props.allBoxes);
    if (catPlan.length > 0) {
      pendingPlan.value = catPlan;
    }
  } catch (err) {
    if (localMatched) {
      await dispatchAgentActions(localMatched.reply, localMatched.actions);
    } else {
      messages.value.push({
        role: 'assistant',
        content: `请求失败：${err instanceof Error ? err.message : String(err)}`,
      });
    }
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

  const itemsBrief = props.inboxItems.slice(0, 50).map((i, idx) => ({
    idx,
    name: i.alias || i.name,
    isDir: i.isDir,
  }));
  const boxesBrief = props.allBoxes.map((b) => ({ id: b.id, label: b.label }));

  try {
    const reply = await sendAiChat(aiConfig.value, [
      {
        role: 'system',
        content:
          '你是桌面图标分类助手。请根据用户提供的分类盒列表和待分类图标（含 idx 编号），输出纯 JSON 数组：[{"boxId":"...","itemIndices":[0,2]}]，只包含能明确归类的图标，不要多余解释。',
      },
      {
        role: 'user',
        content: `分类盒：${JSON.stringify(boxesBrief)}\n待分类图标：${JSON.stringify(itemsBrief)}`,
      },
    ]);
    const plan = parseAiCategorizePlan(reply, props.inboxItems, props.allBoxes);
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

watch(
  () => props.categorizeTrigger,
  (val, prev) => {
    if (val && val !== prev && props.open) {
      void runSmartCategorize();
    }
  },
);

onMounted(async () => {
  const saved = await tauriBridge.pluginStorageGet<AiConfig>('com.stellar.ai-copilot', 'config');
  if (saved) aiConfig.value = { ...DEFAULT_AI_CONFIG, ...saved };
});
</script>

<template>
  <Transition name="sw-drawer">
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
        🗂 智能整理 ({{ inboxItems.length }})
      </button>
      <button type="button" class="skill-chip" @click="sendPrompt('添加多窗口分屏')">
        🪟 加分屏组件
      </button>
      <button type="button" class="skill-chip" @click="sendPrompt('切换极光青主题')">
        🎨 极光主题
      </button>
      <button type="button" class="skill-chip" @click="sendPrompt('切换原生桌面图标')">
        👁 桌面图标
      </button>
      <button type="button" class="skill-chip" @click="sendPrompt('查看剪贴板')">
        📋 查剪贴板
      </button>
      <button type="button" class="skill-chip" @click="sendPrompt('查看最近文件')">
        🕒 最近文件
      </button>
    </div>

    <div ref="listRef" class="ai-messages">
      <div v-if="messages.length === 0" class="ai-welcome">
        支持<strong>离线指令操控</strong>与<strong>在线 AI 副驾</strong>：<br />
        试试「打开 微信」「新建分类盒 常用」「把文档移到 办公」「添加 番茄钟」「一键整理桌面」。
      </div>
      <div
        v-for="(m, idx) in messages"
        :key="idx"
        class="msg-bubble"
        :class="m.role"
      >
        <div>{{ m.content }}</div>
        <div v-if="m.executedSummaries?.length" class="exec-badges">
          <span v-for="(s, sIdx) in m.executedSummaries" :key="sIdx" class="exec-badge">
            ✓ {{ s }}
          </span>
        </div>
        <div v-if="m.suggestPins?.length" class="exec-badges">
          <button
            v-for="pin in m.suggestPins"
            :key="pin.pluginId"
            type="button"
            class="skill-chip"
            @click="pinSuggestedWidget(pin.pluginId, pin.title)"
          >
            ＋ 将「{{ pin.title }}」固定到桌面
          </button>
        </div>
      </div>
      <div v-if="pendingConfirmActions.length > 0" class="confirm-card">
        <div class="confirm-title">以下操作将修改桌面布局，请确认：</div>
        <ul class="confirm-list">
          <li v-for="(act, aIdx) in pendingConfirmActions" :key="aIdx">{{ act.summary }}</li>
        </ul>
        <div class="confirm-actions">
          <button type="button" class="apply-plan-btn" @click="confirmPendingActions">
            ✓ 确认执行（支持 Ctrl+Z 撤销）
          </button>
          <button type="button" class="cancel-plan-btn" @click="pendingConfirmActions = []">
            取消
          </button>
        </div>
      </div>
      <div v-if="pendingPlan && pendingPlan.length > 0" class="confirm-card">
        <div class="confirm-title">AI 归类方案预览（共 {{ pendingPlan.reduce((s, p) => s + p.itemPaths.length, 0) }} 项）：</div>
        <ul class="confirm-list">
          <li v-for="step in pendingPlan" :key="step.boxId">
            <strong>{{ allBoxes.find((b) => b.id === step.boxId)?.label ?? step.boxId }}</strong>：
            {{ step.itemPaths.length }} 项
          </li>
        </ul>
        <div class="confirm-actions">
          <button
            type="button"
            class="apply-plan-btn"
            @click="emit('applyCategorize', pendingPlan); pendingPlan = null"
          >
            ✦ 一键应用 AI 归类方案
          </button>
          <button type="button" class="cancel-plan-btn" @click="pendingPlan = null">
            取消
          </button>
        </div>
      </div>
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
  </Transition>
</template>

<style scoped>
.ai-drawer {
  position: fixed;
  top: 16px;
  right: 16px;
  bottom: 16px;
  width: 376px;
  z-index: 80;
  display: flex;
  flex-direction: column;
  background: var(--sw-card-sheen), var(--sw-surface-elevated);
  backdrop-filter: blur(22px);
  border: 1px solid var(--sw-border-strong);
  border-radius: var(--sw-radius);
  box-shadow: var(--sw-shadow-elevated), var(--sw-specular);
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
  background: var(--sw-panel-inset);
}

.ai-config-panel input,
.ai-config-panel select {
  padding: 6px 8px;
  font-size: 12px;
  border-radius: 7px;
  border: 1px solid var(--sw-border);
  background: var(--sw-input-bg);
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
  background: var(--sw-panel-inset);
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
  background: var(--sw-panel-inset);
  outline: none;
}

.send-btn {
  padding: 7px 14px;
  border-radius: 8px;
  border: 1px solid var(--sw-accent);
  background: var(--sw-accent-soft);
  cursor: pointer;
}

.exec-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 6px;
}

.exec-badge {
  font-size: 11.5px;
  padding: 6px 10px;
  border-radius: 8px;
  background: rgba(65, 195, 125, 0.16);
  border: 1px solid rgba(65, 195, 125, 0.35);
  color: #b8f7d4;
  white-space: pre-wrap;
  line-height: 1.45;
  width: 100%;
  box-sizing: border-box;
}

.confirm-card {
  padding: 10px 12px;
  border-radius: 10px;
  background: rgba(246, 173, 85, 0.12);
  border: 1px solid rgba(246, 173, 85, 0.4);
  display: flex;
  flex-direction: column;
  gap: 8px;
  font-size: 12px;
}

.confirm-title {
  font-weight: 600;
}

.confirm-list {
  margin: 0;
  padding-left: 18px;
}

.confirm-actions {
  display: flex;
  gap: 8px;
}

.cancel-plan-btn {
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.08);
  cursor: pointer;
  font-size: 12px;
}
</style>
