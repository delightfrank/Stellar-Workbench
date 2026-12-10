import type {
  DesktopItem,
  PluginAgentToolSpec,
  PluginPermission,
  StellarSDK,
} from './types.ts';
import { pluginActionBus } from './actionBus.ts';
import { tauriBridge } from '../tauri-bridge.ts';

function assertPermission(permissions: PluginPermission[], required: PluginPermission, pluginId: string): void {
  if (!permissions.includes(required)) {
    throw new Error(`Plugin "${pluginId}" lacks required permission "${required}"`);
  }
}

export function createStellarSDK(
  pluginId: string,
  permissions: PluginPermission[],
  deps?: {
    getDesktopItems?: () => Promise<DesktopItem[]>;
    launchItem?: (path: string, asAdmin?: boolean) => Promise<void>;
    revealInExplorer?: (path: string) => Promise<void>;
    storageGet?: <T = unknown>(pluginId: string, key: string) => Promise<T | null>;
    storageSet?: <T = unknown>(pluginId: string, key: string, value: T) => Promise<void>;
    pluginName?: string;
    agentTools?: PluginAgentToolSpec[];
  },
): StellarSDK {
  const getItemsFn = deps?.getDesktopItems ?? (() => tauriBridge.scanDesktopItems());
  const launchFn = deps?.launchItem ?? ((p: string, a?: boolean) => tauriBridge.launchItem(p, a));
  const revealFn = deps?.revealInExplorer ?? ((p: string) => tauriBridge.revealInExplorer(p));
  const storageGetFn =
    deps?.storageGet ?? (<T = unknown>(id: string, key: string) => tauriBridge.pluginStorageGet<T>(id, key));
  const storageSetFn =
    deps?.storageSet ??
    (<T = unknown>(id: string, key: string, val: T) => tauriBridge.pluginStorageSet(id, key, val));

  return {
    sdkVersion: '1.0',
    pluginId,
    async getDesktopItems() {
      assertPermission(permissions, 'desktop:read', pluginId);
      return getItemsFn();
    },
    async launchItem(path: string, asAdmin = false) {
      assertPermission(permissions, 'shell:open', pluginId);
      return launchFn(path, asAdmin);
    },
    async revealInExplorer(path: string) {
      assertPermission(permissions, 'shell:open', pluginId);
      return revealFn(path);
    },
    storage: {
      async get<T = unknown>(key: string): Promise<T | null> {
        assertPermission(permissions, 'storage:local', pluginId);
        return storageGetFn<T>(pluginId, key);
      },
      async set<T = unknown>(key: string, value: T): Promise<void> {
        assertPermission(permissions, 'storage:local', pluginId);
        return storageSetFn<T>(pluginId, key, value);
      },
    },
    registerAgentTool(name, handler) {
      const spec = deps?.agentTools?.find((t) => t.name === name);
      pluginActionBus.register({
        toolId: `${pluginId}.${name}`,
        pluginId,
        pluginName: deps?.pluginName || pluginId,
        description: spec?.description || `外部插件能力 ${name}`,
        risk: spec?.risk === 'safe' ? 'safe' : 'confirm',
        paramsHint: spec?.paramsHint,
        execute: async (args) => String(await handler(args)),
      });
    },
  };
}
