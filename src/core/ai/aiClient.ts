export type AiProviderKind = 'openai' | 'gemini';

export interface AiConfig {
  provider: AiProviderKind;
  baseUrl: string;
  apiKey: string;
  model: string;
}

export interface AiChatMessage {
  role: 'user' | 'assistant' | 'system';
  content: string;
}

export interface AiCategorizeSuggestion {
  boxId: string;
  itemPaths: string[];
}

export const DEFAULT_AI_CONFIG: AiConfig = {
  provider: 'openai',
  baseUrl: 'https://api.deepseek.com/v1',
  apiKey: '',
  model: 'deepseek-chat',
};

export async function sendAiChat(
  config: AiConfig,
  messages: AiChatMessage[],
  signal?: AbortSignal,
): Promise<string> {
  if (!config.apiKey.trim()) {
    throw new Error('请先在右上角「API 设置」中填入 API Key');
  }

  const controller = new AbortController();
  let timedOut = false;
  const timeoutId = setTimeout(() => {
    timedOut = true;
    controller.abort();
  }, 30_000);
  const onExternalAbort = () => controller.abort();
  if (signal) {
    if (signal.aborted) controller.abort();
    else signal.addEventListener('abort', onExternalAbort, { once: true });
  }

  try {
    if (config.provider === 'gemini') {
    const base = config.baseUrl.replace(/\/+$/, '') || 'https://generativelanguage.googleapis.com/v1beta';
    const model = config.model.trim() || 'gemini-2.5-flash';
    const url = `${base}/models/${encodeURIComponent(model)}:generateContent?key=${encodeURIComponent(config.apiKey.trim())}`;

    const systemMsg = messages.find((m) => m.role === 'system')?.content;
    const contents = messages
      .filter((m) => m.role !== 'system')
      .map((m) => ({
        role: m.role === 'assistant' ? 'model' : 'user',
        parts: [{ text: m.content }],
      }));

    const body: Record<string, unknown> = { contents };
    if (systemMsg) {
      body.systemInstruction = { parts: [{ text: systemMsg }] };
    }

    const resp = await fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
      signal: controller.signal,
    });
    if (!resp.ok) {
      throw new Error(`Gemini API 请求失败 (${resp.status}): ${await resp.text()}`);
    }
    const json = (await resp.json()) as {
      candidates?: Array<{ content?: { parts?: Array<{ text?: string }> } }>;
    };
    return json.candidates?.[0]?.content?.parts?.[0]?.text ?? '（模型未返回内容）';
  }

  const base = config.baseUrl.replace(/\/+$/, '') || 'https://api.openai.com/v1';
  const url = `${base}/chat/completions`;
  const resp = await fetch(url, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${config.apiKey.trim()}`,
    },
    body: JSON.stringify({
      model: config.model.trim() || 'gpt-4o-mini',
      messages,
      temperature: 0.4,
    }),
    signal: controller.signal,
  });
  if (!resp.ok) {
    throw new Error(`API 请求失败 (${resp.status}): ${await resp.text()}`);
  }
  const json = (await resp.json()) as {
    choices?: Array<{ message?: { content?: string } }>;
  };
  return json.choices?.[0]?.message?.content ?? '（模型未返回内容）';
  } catch (err) {
    if (timedOut) {
      throw new Error('AI 请求超时（30 秒），请检查网络、代理或 API 服务状态');
    }
    throw err;
  } finally {
    clearTimeout(timeoutId);
    signal?.removeEventListener('abort', onExternalAbort);
  }
}

export function parseAiCategorizePlan(raw: string): AiCategorizeSuggestion[] {
  const jsonMatch = raw.match(/\[[\s\S]*\]/);
  if (!jsonMatch) return [];
  try {
    const parsed = JSON.parse(jsonMatch[0]) as Array<{
      boxId?: unknown;
      itemPaths?: unknown;
    }>;
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter((x) => typeof x.boxId === 'string' && Array.isArray(x.itemPaths))
      .map((x) => ({
        boxId: x.boxId as string,
        itemPaths: (x.itemPaths as unknown[]).filter((p): p is string => typeof p === 'string'),
      }))
      .filter((x) => x.itemPaths.length > 0);
  } catch {
    return [];
  }
}
