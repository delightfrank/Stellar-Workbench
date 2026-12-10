import { reactive } from 'vue';
import type { DesktopItem } from '@/core/plugin-host/types';

export interface PointerDragState {
  active: boolean;
  x: number;
  y: number;
  paths: string[];
  primaryName: string;
  primaryIconUrl?: string;
  isDir: boolean;
  sourceWidgetId: string;
  hoveredBoxId: string | null;
  hoveredItemPath: string | null;
  hoveredDock: boolean;
  hoveredWorkspaceId: string | null;
}

export const pointerDragState = reactive<PointerDragState>({
  active: false,
  x: 0,
  y: 0,
  paths: [],
  primaryName: '',
  primaryIconUrl: undefined,
  isDir: false,
  sourceWidgetId: '',
  hoveredBoxId: null,
  hoveredItemPath: null,
  hoveredDock: false,
  hoveredWorkspaceId: null,
});

export interface PointerDragCallbacks {
  onMoveItems: (paths: string[], targetBoxId: string) => void;
  onReorderItem: (widgetId: string, draggedPath: string, targetPath: string) => void;
  onPinDock: (paths: string[]) => void;
  onSwitchWorkspace: (workspaceId: string) => void;
}

let dwellTimer: ReturnType<typeof setTimeout> | null = null;
let lastDwellWorkspace: string | null = null;
let lastPointerDragEndMs = 0;

export function wasRecentlyDragged(): boolean {
  return Date.now() - lastPointerDragEndMs < 160;
}

function clearDwell(): void {
  if (dwellTimer) {
    clearTimeout(dwellTimer);
    dwellTimer = null;
  }
  lastDwellWorkspace = null;
}

export function beginItemPointerDrag(
  downEvent: MouseEvent,
  paths: string[],
  primaryItem: DesktopItem,
  sourceWidgetId: string,
  callbacks: PointerDragCallbacks,
): void {
  if (downEvent.button !== 0 || paths.length === 0) return;

  const startX = downEvent.clientX;
  const startY = downEvent.clientY;
  let started = false;

  const updateTargets = (clientX: number, clientY: number) => {
    const els = document.elementsFromPoint(clientX, clientY);
    let boxId: string | null = null;
    let itemPath: string | null = null;
    let onDock = false;
    let wsId: string | null = null;

    for (const el of els) {
      const htmlEl = el as HTMLElement;
      if (!wsId && htmlEl.dataset?.dropWorkspace) {
        wsId = htmlEl.dataset.dropWorkspace;
      }
      if (!onDock && htmlEl.dataset?.dropDock) {
        onDock = true;
      }
      if (!itemPath && htmlEl.dataset?.dropItem) {
        itemPath = htmlEl.dataset.dropItem;
      }
      if (!boxId && htmlEl.dataset?.dropBox) {
        boxId = htmlEl.dataset.dropBox;
      }
    }

    pointerDragState.hoveredBoxId = boxId;
    pointerDragState.hoveredItemPath = itemPath;
    pointerDragState.hoveredDock = onDock;
    pointerDragState.hoveredWorkspaceId = wsId;

    if (wsId && wsId !== lastDwellWorkspace) {
      clearDwell();
      lastDwellWorkspace = wsId;
      const targetWs = wsId;
      dwellTimer = setTimeout(() => {
        callbacks.onSwitchWorkspace(targetWs);
      }, 400);
    } else if (!wsId) {
      clearDwell();
    }
  };

  const onMove = (moveEv: MouseEvent) => {
    const dist = Math.hypot(moveEv.clientX - startX, moveEv.clientY - startY);
    if (!started) {
      if (dist <= 6) return;
      started = true;
      pointerDragState.active = true;
      pointerDragState.paths = paths;
      pointerDragState.primaryName = primaryItem.alias || primaryItem.name;
      pointerDragState.primaryIconUrl = primaryItem.iconDataUrl;
      pointerDragState.isDir = primaryItem.isDir;
      pointerDragState.sourceWidgetId = sourceWidgetId;
    }

    pointerDragState.x = moveEv.clientX;
    pointerDragState.y = moveEv.clientY;
    updateTargets(moveEv.clientX, moveEv.clientY);
  };

  const reset = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
    window.removeEventListener('blur', reset);
    clearDwell();
    pointerDragState.active = false;
    pointerDragState.paths = [];
    pointerDragState.hoveredBoxId = null;
    pointerDragState.hoveredItemPath = null;
    pointerDragState.hoveredDock = false;
    pointerDragState.hoveredWorkspaceId = null;
  };

  const onUp = () => {
    if (started) {
      lastPointerDragEndMs = Date.now();
      if (pointerDragState.hoveredDock) {
        callbacks.onPinDock(pointerDragState.paths);
      } else if (
        pointerDragState.hoveredBoxId &&
        pointerDragState.hoveredBoxId === sourceWidgetId &&
        pointerDragState.hoveredItemPath &&
        pointerDragState.paths.length === 1 &&
        pointerDragState.hoveredItemPath !== pointerDragState.paths[0]
      ) {
        callbacks.onReorderItem(
          sourceWidgetId,
          pointerDragState.paths[0],
          pointerDragState.hoveredItemPath,
        );
      } else if (pointerDragState.hoveredBoxId) {
        callbacks.onMoveItems(pointerDragState.paths, pointerDragState.hoveredBoxId);
      }
    }
    reset();
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
  window.addEventListener('blur', reset);
}
