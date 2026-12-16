import type { GridWidgetPlacement } from '../plugin-host/types.ts';

function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, Math.round(value)));
}

function effectiveHeight(widget: GridWidgetPlacement): number {
  return widget.collapsed ? 1 : widget.h;
}

function overlaps(a: GridWidgetPlacement, b: GridWidgetPlacement): boolean {
  const horiz = a.col < b.col + b.w && a.col + a.w > b.col;
  if (!horiz) return false;
  return a.row < b.row + effectiveHeight(b) && a.row + effectiveHeight(a) > b.row;
}

/**
 * Clamps a widget's grid coordinates and span within [1..maxCols] and [1..99].
 */
export function clampWidgetBounds(
  widget: GridWidgetPlacement,
  maxCols = 12,
): GridWidgetPlacement {
  const w = clamp(widget.w, 2, maxCols);
  const h = clamp(widget.h, 2, 16);
  const col = clamp(widget.col, 1, maxCols - w + 1);
  const row = clamp(widget.row, 1, 99);
  return { ...widget, col, row, w, h };
}

/**
 * Resolves grid overlaps by pushing colliding widgets downward, keeping `anchorId` fixed.
 */
export function resolveCollisions(
  widgets: GridWidgetPlacement[],
  anchorId?: string,
  maxCols = 12,
): GridWidgetPlacement[] {
  const placed: GridWidgetPlacement[] = [];
  const next = widgets.map((w) => clampWidgetBounds(w, maxCols));

  const anchor = anchorId ? next.find((w) => w.id === anchorId) : undefined;
  if (anchor) {
    placed.push({ ...anchor });
  }

  const rest = next
    .filter((w) => w.id !== anchorId)
    .sort((a, b) => a.row - b.row || a.col - b.col);

  for (const item of rest) {
    const candidate = { ...item };
    let changed = true;
    while (changed) {
      changed = false;
      for (const blocker of placed) {
        if (overlaps(candidate, blocker)) {
          candidate.row = blocker.row + effectiveHeight(blocker);
          changed = true;
        }
      }
    }
    placed.push(candidate);
  }

  const byId = new Map(placed.map((w) => [w.id, w]));
  return next.map((w) => byId.get(w.id) ?? w);
}

/**
 * Finds the first non-overlapping (col, row) slot for a new widget of size (w, h).
 */
export function findNextOpenSlot(
  widgets: GridWidgetPlacement[],
  w: number,
  h: number,
  maxCols = 12,
): { col: number; row: number } {
  const spanW = clamp(w, 2, maxCols);
  const spanH = clamp(h, 2, 16);
  for (let row = 1; row <= 99; row += 1) {
    for (let col = 1; col <= maxCols - spanW + 1; col += 1) {
      const probe: GridWidgetPlacement = {
        id: '__probe__',
        pluginId: '',
        title: '',
        col,
        row,
        w: spanW,
        h: spanH,
        itemPaths: [],
      };
      if (!widgets.some((existing) => overlaps(probe, existing))) {
        return { col, row };
      }
    }
  }
  const maxRow = widgets.reduce((m, item) => Math.max(m, item.row + effectiveHeight(item)), 1);
  return { col: 1, row: maxRow };
}

/**
 * Moves a widget to a target (col, row) cell and pushes colliding widgets downward.
 */
export function moveWidgetToCell(
  widgets: GridWidgetPlacement[],
  widgetId: string,
  col: number,
  row: number,
  maxCols = 12,
): GridWidgetPlacement[] {
  const moved = widgets.map((widget) => {
    if (widget.id !== widgetId) return widget;
    return clampWidgetBounds({ ...widget, col, row }, maxCols);
  });
  return resolveCollisions(moved, widgetId, maxCols);
}

/**
 * Resizes a widget to (w, h) grid cells and pushes colliding widgets downward.
 */
export function resizeWidgetSpan(
  widgets: GridWidgetPlacement[],
  widgetId: string,
  w: number,
  h: number,
  maxCols = 12,
): GridWidgetPlacement[] {
  const resized = widgets.map((widget) => {
    if (widget.id !== widgetId) return widget;
    return clampWidgetBounds({ ...widget, w, h }, maxCols);
  });
  return resolveCollisions(resized, widgetId, maxCols);
}


export type LayoutPresetId = 'hero-left' | 'three-col' | 'compact-grid';

export function applyLayoutPreset(
  widgets: GridWidgetPlacement[],
  preset: LayoutPresetId,
): GridWidgetPlacement[] {
  if (widgets.length === 0) return [];

  if (preset === 'hero-left') {
    return widgets.map((w, idx) => {
      if (idx === 0) {
        return clampWidgetBounds({ ...w, col: 1, row: 1, w: 6, h: 8, collapsed: false });
      }
      const rightIdx = idx - 1;
      const col = rightIdx % 2 === 0 ? 7 : 10;
      const row = 1 + Math.floor(rightIdx / 2) * 4;
      return clampWidgetBounds({ ...w, col, row, w: 3, h: 4, collapsed: false });
    });
  }

  if (preset === 'three-col') {
    return widgets.map((w, idx) => {
      const col = 1 + (idx % 3) * 4;
      const row = 1 + Math.floor(idx / 3) * 4;
      return clampWidgetBounds({ ...w, col, row, w: 4, h: 4, collapsed: false });
    });
  }

  // compact-grid
  return widgets.map((w, idx) => {
    const col = 1 + (idx % 4) * 3;
    const row = 1 + Math.floor(idx / 4) * 4;
    return clampWidgetBounds({ ...w, col, row, w: 3, h: 4, collapsed: false });
  });
}

/**
 * Compacts widgets upward/leftward while preserving their visual (row, col) order and eliminating gaps.
 */
export function compactLayoutWidgets(
  widgets: GridWidgetPlacement[],
  maxCols = 12,
): GridWidgetPlacement[] {
  const ordered = widgets
    .map((w) => clampWidgetBounds(w, maxCols))
    .sort((a, b) => a.row - b.row || a.col - b.col);
  const placed: GridWidgetPlacement[] = [];

  for (const item of ordered) {
    const slot = findNextOpenSlot(placed, item.w, effectiveHeight(item), maxCols);
    placed.push({ ...item, col: slot.col, row: slot.row });
  }

  const byId = new Map(placed.map((w) => [w.id, w]));
  return widgets.map((w) => byId.get(w.id) ?? w);
}
