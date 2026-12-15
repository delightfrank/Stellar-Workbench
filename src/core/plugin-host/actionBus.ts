export interface PluginToolDefinition {
  toolId: string;
  pluginId: string;
  pluginName: string;
  description: string;
  risk: 'safe' | 'confirm';
  paramsHint?: string;
  execute: (args: Record<string, unknown>) => Promise<string>;
}

type DataChangeListener = (pluginId: string, payload?: unknown) => void;

class PluginActionBus {
  private tools = new Map<string, PluginToolDefinition>();
  private listeners = new Set<DataChangeListener>();

  register(tool: PluginToolDefinition): () => void {
    this.tools.set(tool.toolId, tool);
    return () => {
      if (this.tools.get(tool.toolId) === tool) {
        this.tools.delete(tool.toolId);
      }
    };
  }

  unregisterByPlugin(pluginId: string): void {
    for (const [id, tool] of this.tools.entries()) {
      if (tool.pluginId === pluginId) {
        this.tools.delete(id);
      }
    }
  }

  listTools(): PluginToolDefinition[] {
    return Array.from(this.tools.values());
  }

  getTool(toolId: string): PluginToolDefinition | undefined {
    return this.tools.get(toolId);
  }

  async invoke(toolId: string, args: Record<string, unknown> = {}): Promise<string> {
    const tool = this.tools.get(toolId);
    if (!tool) {
      throw new Error(`未找到已注册的插件能力：${toolId}`);
    }
    let timer: ReturnType<typeof setTimeout> | null = null;
    try {
      return await Promise.race([
        tool.execute(args),
        new Promise<string>((_, reject) => {
          timer = setTimeout(() => {
            reject(new Error(`插件能力「${toolId}」执行超时（15 秒）`));
          }, 15_000);
        }),
      ]);
    } finally {
      if (timer) clearTimeout(timer);
    }
  }

  emitPluginDataChanged(pluginId: string, payload?: unknown): void {
    for (const cb of this.listeners) {
      try {
        cb(pluginId, payload);
      } catch {
        // Ignore subscriber errors
      }
    }
  }

  onPluginDataChanged(cb: DataChangeListener): () => void {
    this.listeners.add(cb);
    return () => {
      this.listeners.delete(cb);
    };
  }
}

export const pluginActionBus = new PluginActionBus();
