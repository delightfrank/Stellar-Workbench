import type { WidgetBoundsSnapshot, WorkspacePage } from '../plugin-host/types.ts';

export interface TopologyMonitorLike {
  width: number;
  height: number;
  isPrimary?: boolean;
}

const MAX_TOPOLOGY_SNAPSHOTS = 8;

export function buildTopologyKey(monitors: TopologyMonitorLike[]): string {
  if (!monitors || monitors.length === 0) {
    return '1:default';
  }
  const normalized = [...monitors]
    .map((m) => ({
      width: Math.max(1, Math.round(m.width)),
      height: Math.max(1, Math.round(m.height)),
      isPrimary: Boolean(m.isPrimary),
    }))
    .sort((a, b) => {
      if (a.isPrimary !== b.isPrimary) return a.isPrimary ? -1 : 1;
      if (b.width !== a.width) return b.width - a.width;
      return b.height - a.height;
    });
  const desc = normalized
    .map((m) => `${m.width}x${m.height}${m.isPrimary ? '*' : ''}`)
    .join('+');
  return `${normalized.length}:${desc}`;
}

export function capturePageTopologySnapshot(page: WorkspacePage, topologyKey: string): void {
  if (!topologyKey) return;
  const map: Record<string, WidgetBoundsSnapshot> = {};
  for (const w of page.widgets) {
    map[w.id] = {
      col: Math.max(1, Math.round(w.col)),
      row: Math.max(1, Math.round(w.row)),
      w: Math.max(2, Math.round(w.w)),
      h: Math.max(2, Math.round(w.h)),
    };
  }
  const existing = { ...(page.topologyLayouts ?? {}) };
  delete existing[topologyKey];
  existing[topologyKey] = map;

  const keys = Object.keys(existing);
  if (keys.length > MAX_TOPOLOGY_SNAPSHOTS) {
    const excess = keys.length - MAX_TOPOLOGY_SNAPSHOTS;
    for (let i = 0; i < excess; i += 1) {
      delete existing[keys[i]];
    }
  }
  page.topologyLayouts = existing;
}

export function applyPageTopologySnapshot(page: WorkspacePage, topologyKey: string): boolean {
  const snapshot = page.topologyLayouts?.[topologyKey];
  if (!snapshot) return false;
  let applied = false;
  for (const w of page.widgets) {
    const saved = snapshot[w.id];
    if (!saved) continue;
    w.col = Math.max(1, Math.round(saved.col));
    w.row = Math.max(1, Math.round(saved.row));
    w.w = Math.max(2, Math.round(saved.w));
    w.h = Math.max(2, Math.round(saved.h));
    applied = true;
  }
  return applied;
}
