import type { GridWidgetPlacement } from '../plugin-host/types.ts';

function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, Math.round(value)));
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
 * Moves a widget to a target (col, row) cell, clamping within grid bounds.
 */
export function moveWidgetToCell(
  widgets: GridWidgetPlacement[],
  widgetId: string,
  col: number,
  row: number,
  maxCols = 12,
): GridWidgetPlacement[] {
  return widgets.map((widget) => {
    if (widget.id !== widgetId) return widget;
    return clampWidgetBounds({ ...widget, col, row }, maxCols);
  });
}

/**
 * Resizes a widget to (w, h) grid cells, clamping within grid bounds.
 */
export function resizeWidgetSpan(
  widgets: GridWidgetPlacement[],
  widgetId: string,
  w: number,
  h: number,
  maxCols = 12,
): GridWidgetPlacement[] {
  return widgets.map((widget) => {
    if (widget.id !== widgetId) return widget;
    return clampWidgetBounds({ ...widget, w, h }, maxCols);
  });
}
