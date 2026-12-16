import { ref } from 'vue';
import { isTauriRuntime } from '@/core/tauri-bridge';

const rawVisible = ref(true);
const quietMode = ref(false);
const workbenchVisible = ref(true);

function syncVisible(): void {
  workbenchVisible.value = rawVisible.value && !quietMode.value;
}

export function useWorkbenchVisible() {
  return workbenchVisible;
}

export async function initWorkbenchVisibilityListener(): Promise<() => void> {
  const cleanups: Array<() => void> = [];

  if (typeof document !== 'undefined') {
    const onDocVisibility = () => {
      rawVisible.value = !document.hidden;
      syncVisible();
    };
    document.addEventListener('visibilitychange', onDocVisibility);
    cleanups.push(() => document.removeEventListener('visibilitychange', onDocVisibility));
  }

  if (isTauriRuntime()) {
    try {
      const { listen } = await import('@tauri-apps/api/event');
      const unlisten = await listen<boolean>('stellar://visibility-changed', (ev) => {
        rawVisible.value = Boolean(ev.payload);
        syncVisible();
      });
      cleanups.push(unlisten);
      const unlistenQuiet = await listen<boolean>('stellar://quiet-mode-changed', (ev) => {
        quietMode.value = Boolean(ev.payload);
        syncVisible();
      });
      cleanups.push(unlistenQuiet);
    } catch {
      // Ignore outside Tauri event context
    }
  }

  return () => {
    for (const fn of cleanups) {
      fn();
    }
  };
}
