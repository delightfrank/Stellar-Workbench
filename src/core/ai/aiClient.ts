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

export function parseAiCategorizePlan(
  raw: string,
  inboxItems?: Array<{ path: string; name: string; alias?: string }>,
  allBoxes?: Array<{ id: string; label: string }>,
): AiCategorizeSuggestion[] {
  const jsonMatch = raw.match(/\[[\s\S]*\]/);
  if (!jsonMatch) return [];
  try {
    const parsed = JSON.parse(jsonMatch[0]) as Array<{
      boxId?: unknown;
      boxName?: unknown;
      box?: unknown;
      itemIndices?: unknown;
      itemPaths?: unknown;
      items?: unknown;
    }>;
    if (!Array.isArray(parsed)) return [];

    const resolveBoxId = (entry: (typeof parsed)[number]): string | null => {
      const rawId = typeof entry.boxId === 'string' ? entry.boxId.trim() : '';
      const rawName =
        typeof entry.boxName === 'string'
          ? entry.boxName.trim()
          : typeof entry.box === 'string'
            ? entry.box.trim()
            : '';

      if (!allBoxes || allBoxes.length === 0) {
        return rawId || null;
      }
      if (rawId && allBoxes.some((b) => b.id === rawId)) return rawId;
      const needle = (rawName || rawId).toLowerCase();
      if (!needle) return null;
      const exact = allBoxes.find((b) => b.label.trim().toLowerCase() === needle);
      if (exact) return exact.id;
      const partial = allBoxes.find((b) => b.label.trim().toLowerCase().includes(needle));
      return partial ? partial.id : null;
    };

    const norm = (p: string): string => p.trim().replace(/\//g, '\\').toLowerCase();
    const resolveItemPath = (token: string): string | null => {
      if (!inboxItems || inboxItems.length === 0) return token;
      const exact = inboxItems.find((i) => i.path === token);
      if (exact) return exact.path;
      const tNorm = norm(token);
      const byNorm = inboxItems.find((i) => norm(i.path) === tNorm);
      if (byNorm) return byNorm.path;
      const tLower = token.trim().toLowerCase();
      const byName = inboxItems.find(
        (i) => (i.alias || i.name).trim().toLowerCase() === tLower || i.name.trim().toLowerCase() === tLower,
      );
      return byName ? byName.path : null;
    };

    const merged = new Map<string, Set<string>>();
    for (const entry of parsed) {
      const boxId = resolveBoxId(entry);
      if (!boxId) continue;
      const bucket = merged.get(boxId) ?? new Set<string>();

      if (Array.isArray(entry.itemIndices) && inboxItems) {
        for (const idx of entry.itemIndices) {
          if (typeof idx === 'number' && Number.isInteger(idx) && idx >= 0 && idx < inboxItems.length) {
            bucket.add(inboxItems[idx].path);
          }
        }
      }

      const rawList = Array.isArray(entry.itemPaths)
        ? entry.itemPaths
        : Array.isArray(entry.items)
          ? entry.items
          : [];
      for (const p of rawList) {
        if (typeof p !== 'string' || !p.trim()) continue;
        const resolved = resolveItemPath(p);
        if (resolved) bucket.add(resolved);
      }

      if (bucket.size > 0) merged.set(boxId, bucket);
    }

    return Array.from(merged.entries()).map(([boxId, set]) => ({
      boxId,
      itemPaths: Array.from(set),
    }));
  } catch {
    return [];
  }
}
