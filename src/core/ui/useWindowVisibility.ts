import { ref } from 'vue';
import { isTauriRuntime } from '@/core/tauri-bridge';

const workbenchVisible = ref(true);

export function useWorkbenchVisible() {
  return workbenchVisible;
}

export async function initWorkbenchVisibilityListener(): Promise<() => void> {
  const cleanups: Array<() => void> = [];

  if (typeof document !== 'undefined') {
    const onDocVisibility = () => {
      if (document.hidden) {
        workbenchVisible.value = false;
      } else {
        workbenchVisible.value = true;
      }
    };
    document.addEventListener('visibilitychange', onDocVisibility);
    cleanups.push(() => document.removeEventListener('visibilitychange', onDocVisibility));
  }

  if (isTauriRuntime()) {
    try {
      const { listen } = await import('@tauri-apps/api/event');
      const unlisten = await listen<boolean>('stellar://visibility-changed', (ev) => {
        workbenchVisible.value = Boolean(ev.payload);
      });
      cleanups.push(unlisten);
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
