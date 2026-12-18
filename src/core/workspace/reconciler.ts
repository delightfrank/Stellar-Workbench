import type {
  AutoRouteRule,
  DesktopItem,
  WorkbenchConfig,
  WorkspacesData,
} from '../plugin-host/types.ts';
import { findNextOpenSlot } from '../canvas/layoutMath.ts';

function clonePlain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export interface AutoRoutedEvent {
  path: string;
  name: string;
  targetBoxId: string;
  targetBoxTitle: string;
}

export interface ReconcileResult {
  data: WorkspacesData;
  newInboxPaths: string[];
  autoRoutedCount: number;
  prunedCount: number;
  autoRoutedEvents: AutoRoutedEvent[];
}

/**
 * Merges read-only desktop items with manually added external entries,
 * deduplicates by canonical path, and overlays virtual display aliases.
 */
export function mergeDesktopAndExternal(
  scanned: DesktopItem[],
  external: DesktopItem[],
  aliases: Record<string, string> = {},
  hiddenPaths: string[] = [],
): DesktopItem[] {
  const hiddenSet = new Set(hiddenPaths);
  const map = new Map<string, DesktopItem>();

  for (const item of scanned) {
    if (hiddenSet.has(item.path)) continue;
    map.set(item.path, {
      ...item,
      alias: aliases[item.path] || item.alias,
    });
  }

  for (const ext of external) {
    if (hiddenSet.has(ext.path)) continue;
    if (!map.has(ext.path)) {
      map.set(ext.path, {
        ...ext,
        source: 'external_ref',
        alias: aliases[ext.path] || ext.alias,
      });
    }
  }

  return Array.from(map.values()).sort((a, b) =>
    (a.alias || a.name).toLowerCase().localeCompare((b.alias || b.name).toLowerCase()),
  );
}

/**
 * Evaluates enabled auto-route rules in order and returns the matching targetBoxId,
 * or null if no enabled rule matches or the target box does not exist.
 */
function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function matchesKeywordPrecisely(haystack: string, keyword: string): boolean {
  const kw = keyword.trim().toLowerCase();
  if (!kw) return false;
  if (/^[a-z0-9\s._+-]+$/.test(kw)) {
    const re = new RegExp(`(?<![a-z0-9])${escapeRegExp(kw)}(?![a-z0-9])`, 'i');
    return re.test(haystack);
  }
  return haystack.includes(kw);
}

function buildMatchHaystack(item: DesktopItem): string {
  const parts: string[] = [];
  if (item.alias) parts.push(item.alias);
  if (item.name) parts.push(item.name);
  if (item.targetPath) {
    const tp = item.targetPath.trim();
    if (/^[a-z]+:\/\//i.test(tp)) {
      parts.push(tp);
    } else {
      const base = tp.split(/[\\/]/).pop();
      if (base) parts.push(base);
    }
  }
  return parts.join(' ').toLowerCase();
}

export function matchAutoRouteRule(
  item: DesktopItem,
  rules: AutoRouteRule[],
  validBoxIds: Set<string>,
): string | null {
  for (const rule of rules) {
    if (!rule.enabled) continue;
    if (!validBoxIds.has(rule.targetBoxId)) continue;

    const hasDirCriterion = rule.onlyDir === true;
    const hasExtCriterion = Boolean(rule.extensions && rule.extensions.length > 0);
    const hasKeywordCriterion = Boolean(rule.keyword && rule.keyword.trim().length > 0);

    if (!hasDirCriterion && !hasExtCriterion && !hasKeywordCriterion) {
      continue;
    }

    if (hasDirCriterion && !item.isDir) {
      continue;
    }

    if (hasExtCriterion) {
      const ext = item.extension.toLowerCase();
      const allowed = rule.extensions!.map((e) => e.trim().toLowerCase().replace(/^\./, ''));
      if (!ext || !allowed.includes(ext)) {
        continue;
      }
    }

    if (hasKeywordCriterion) {
      const keywords = rule.keyword!
        .split(/[|,，]/)
        .map((k) => k.trim().toLowerCase())
        .filter(Boolean);
      const haystack = buildMatchHaystack(item);
      if (keywords.length === 0 || !keywords.some((kw) => matchesKeywordPrecisely(haystack, kw))) {
        continue;
      }
    }

    return rule.targetBoxId;
  }

  return null;
}

function collectBoxInfo(data: WorkspacesData): {
  validBoxIds: Set<string>;
  assignedPaths: Set<string>;
} {
  const validBoxIds = new Set<string>();
  const assignedPaths = new Set<string>();
  for (const ws of data.workspaces) {
    for (const w of ws.widgets) {
      if (!w.isInbox) {
        validBoxIds.add(w.id);
        for (const p of w.itemPaths) {
          assignedPaths.add(p);
        }
      }
    }
  }
  return { validBoxIds, assignedPaths };
}

/**
 * Reconciles persisted workspace mappings against the latest merged desktop items:
 * - Prunes deleted desktop paths from category boxes while preserving existing external entries.
 * - Detects newly discovered desktop paths (not in seenPaths and not already assigned).
 * - Optionally auto-routes newly discovered items when config.autoRouteEnabled is true.
 */
export function reconcileWorkspaceState(
  data: WorkspacesData,
  mergedItems: DesktopItem[],
  config: WorkbenchConfig,
  options?: { isLiveRefresh?: boolean },
): ReconcileResult {
  const next: WorkspacesData = clonePlain(data);
  const availablePaths = new Set(mergedItems.map((i) => i.path));
  const itemLookup = new Map(mergedItems.map((i) => [i.path, i]));

  // Recover any items accidentally dropped into mapped folder boxes back to inbox.
  const recoveredFromMapped: string[] = [];
  for (const ws of next.workspaces) {
    for (const w of ws.widgets) {
      if (w.mappedFolderPath && w.itemPaths.length > 0) {
        recoveredFromMapped.push(...w.itemPaths);
        w.itemPaths = [];
      }
    }
  }
  if (recoveredFromMapped.length > 0) {
    const inbox = next.workspaces.flatMap((ws) => ws.widgets).find((w) => w.isInbox);
    if (inbox) {
      for (const p of recoveredFromMapped) {
        if (!inbox.itemPaths.includes(p)) {
          inbox.itemPaths.push(p);
        }
      }
    }
  }

  let prunedCount = 0;
  for (const ws of next.workspaces) {
    for (const w of ws.widgets) {
      if (w.isInbox) continue;
      const before = w.itemPaths.length;
      w.itemPaths = w.itemPaths.filter((p) => availablePaths.has(p));
      prunedCount += before - w.itemPaths.length;
    }
  }

  const { validBoxIds, assignedPaths } = collectBoxInfo(next);
  const seenSet = new Set(next.seenPaths ?? []);
  const newInboxPaths: string[] = [];
  const autoRoutedEvents: AutoRoutedEvent[] = [];
  let autoRoutedCount = 0;

  for (const item of mergedItems) {
    if (assignedPaths.has(item.path)) {
      seenSet.add(item.path);
      continue;
    }

    const isNewlyDiscovered = !seenSet.has(item.path);
    if (isNewlyDiscovered && config.autoRouteEnabled) {
      const targetId = matchAutoRouteRule(item, config.autoRouteRules, validBoxIds);
      if (targetId) {
        const targetWidget = next.workspaces
          .flatMap((ws) => ws.widgets)
          .find((w) => w.id === targetId && !w.isInbox);
        if (targetWidget) {
          targetWidget.itemPaths.push(item.path);
          assignedPaths.add(item.path);
          seenSet.add(item.path);
          autoRoutedCount += 1;
          if (options?.isLiveRefresh) {
            autoRoutedEvents.push({
              path: item.path,
              name: item.name,
              targetBoxId: targetWidget.id,
              targetBoxTitle: targetWidget.title,
            });
          }
          continue;
        }
      }
    }

    if (isNewlyDiscovered) {
      newInboxPaths.push(item.path);
    }
    seenSet.add(item.path);
  }

  // Prune deleted paths from seenPaths so re-creating a file later treats it cleanly
  next.seenPaths = Array.from(seenSet).filter((p) => itemLookup.has(p));

  return {
    data: next,
    newInboxPaths,
    autoRoutedCount,
    prunedCount,
    autoRoutedEvents,
  };
}

/**
 * One-click smart organize: applies enabled auto-route rules to all currently
 * unassigned items sitting in the Stardust Inbox.
 */
export function applyAutoRouteToInbox(
  data: WorkspacesData,
  mergedItems: DesktopItem[],
  rules: AutoRouteRule[],
): { data: WorkspacesData; movedCount: number } {
  const next: WorkspacesData = clonePlain(data);
  const { validBoxIds, assignedPaths } = collectBoxInfo(next);
  let movedCount = 0;

  for (const item of mergedItems) {
    if (assignedPaths.has(item.path)) continue;
    const targetId = matchAutoRouteRule(item, rules, validBoxIds);
    if (!targetId) continue;

    const targetWidget = next.workspaces
      .flatMap((ws) => ws.widgets)
      .find((w) => w.id === targetId && !w.isInbox);
    if (targetWidget) {
      targetWidget.itemPaths.push(item.path);
      assignedPaths.add(item.path);
      movedCount += 1;
    }
  }

  return { data: next, movedCount };
}

/**
 * Safely deletes a regular category box without touching real desktop files;
 * any items assigned to it automatically return to Stardust Inbox.
 * Refuses to delete an inbox widget.
 */
export function deleteWidgetSafely(
  data: WorkspacesData,
  workspaceId: string,
  widgetId: string,
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  const ws = next.workspaces.find((item) => item.id === workspaceId);
  if (!ws) return next;

  const target = ws.widgets.find((w) => w.id === widgetId);
  if (!target || target.isInbox) {
    return next;
  }

  ws.widgets = ws.widgets.filter((w) => w.id !== widgetId);
  return next;
}

/**
 * Moves one or more items (supporting Ctrl multi-select batch move) into targetWidgetId.
 * If targetWidgetId is an inbox widget, items are removed from regular boxes so they return to inbox.
 */
export function moveItemsToBox(
  data: WorkspacesData,
  itemPaths: string[],
  targetWidgetId: string,
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  const pathSet = new Set(itemPaths);
  if (pathSet.size === 0) return next;

  for (const ws of next.workspaces) {
    for (const widget of ws.widgets) {
      widget.itemPaths = widget.itemPaths.filter((p) => !pathSet.has(p));
      if (widget.id === targetWidgetId && !widget.isInbox) {
        for (const p of itemPaths) {
          if (!widget.itemPaths.includes(p)) {
            widget.itemPaths.push(p);
          }
        }
      }
    }
  }
  return next;
}

/**
 * Reorders an item inside a category box by placing draggedPath before targetPath.
 */
export function reorderItemInBox(
  data: WorkspacesData,
  widgetId: string,
  draggedPath: string,
  targetPath: string,
): WorkspacesData {
  if (draggedPath === targetPath) return data;
  const next: WorkspacesData = clonePlain(data);

  for (const ws of next.workspaces) {
    const widget = ws.widgets.find((w) => w.id === widgetId && !w.isInbox);
    if (!widget) continue;
    const fromIdx = widget.itemPaths.indexOf(draggedPath);
    const toIdx = widget.itemPaths.indexOf(targetPath);
    if (fromIdx === -1 || toIdx === -1) return next;

    widget.itemPaths.splice(fromIdx, 1);
    const insertIdx = widget.itemPaths.indexOf(targetPath);
    widget.itemPaths.splice(insertIdx === -1 ? widget.itemPaths.length : insertIdx, 0, draggedPath);
    return next;
  }
  return next;
}

const STARTER_DOCK_KEYWORDS = [
  '微信',
  'qq',
  'microsoft edge',
  'visual studio code',
  'antigravity',
  '豆包',
  'gemini',
  'steam',
];

/**
 * Computes items for the Home Starlight Dock:
 * 1) User-pinned paths in exact pinned order
 * 2) Highest launch-frequency items
 * 3) Recognizable daily starter apps if still under minStarter slots on fresh install
 */
export function computeDockItems(
  mergedItems: DesktopItem[],
  pinnedPaths: string[] = [],
  launchCounts: Record<string, number> = {},
  maxCount = 10,
  dockExcludedPaths: string[] = [],
): DesktopItem[] {
  const lookup = new Map(mergedItems.map((i) => [i.path, i]));
  const excluded = new Set(dockExcludedPaths);
  const result: DesktopItem[] = [];
  const used = new Set<string>();

  for (const p of pinnedPaths) {
    if (excluded.has(p)) continue;
    const item = lookup.get(p);
    if (item && !used.has(p)) {
      result.push(item);
      used.add(p);
      if (result.length >= maxCount) return result;
    }
  }

  const byFreq = mergedItems
    .filter((i) => !excluded.has(i.path) && !used.has(i.path) && (launchCounts[i.path] ?? 0) > 0)
    .sort((a, b) => (launchCounts[b.path] ?? 0) - (launchCounts[a.path] ?? 0));

  for (const item of byFreq) {
    result.push(item);
    used.add(item.path);
    if (result.length >= maxCount) return result;
  }

  const targetStarter = Math.min(8, maxCount, mergedItems.length);
  if (result.length < targetStarter) {
    for (const kw of STARTER_DOCK_KEYWORDS) {
      const match = mergedItems.find(
        (i) => !excluded.has(i.path) && !used.has(i.path) && (i.alias || i.name).toLowerCase().includes(kw),
      );
      if (match) {
        result.push(match);
        used.add(match.path);
        if (result.length >= targetStarter) break;
      }
    }
  }

  return result;
}

/**
 * Hides desktop items from the workbench without touching real files on disk.
 */
export function hideItemsInWorkbench(
  data: WorkspacesData,
  itemPaths: string[],
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  const hideSet = new Set(itemPaths);
  if (hideSet.size === 0) return next;

  const existing = new Set(next.hiddenPaths ?? []);
  for (const p of itemPaths) existing.add(p);
  next.hiddenPaths = Array.from(existing);

  for (const ws of next.workspaces) {
    for (const w of ws.widgets) {
      w.itemPaths = w.itemPaths.filter((p) => !hideSet.has(p));
    }
  }
  if (next.pinnedPaths) {
    next.pinnedPaths = next.pinnedPaths.filter((p) => !hideSet.has(p));
  }
  return next;
}

/**
 * Restores a previously hidden item back into the workbench (appears in Inbox or auto-routed).
 */
export function unhideItemInWorkbench(
  data: WorkspacesData,
  itemPath: string,
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  next.hiddenPaths = (next.hiddenPaths ?? []).filter((p) => p !== itemPath);
  return next;
}

/**
 * Renames a workspace page safely.
 */
export function renameWorkspacePage(
  data: WorkspacesData,
  workspaceId: string,
  newName: string,
): WorkspacesData {
  const trimmed = newName.trim();
  if (!trimmed) return data;
  const next: WorkspacesData = clonePlain(data);
  const ws = next.workspaces.find((w) => w.id === workspaceId);
  if (ws) ws.name = trimmed;
  return next;
}

/**
 * Moves a workspace tab left (-1) or right (+1).
 */
export function moveWorkspacePage(
  data: WorkspacesData,
  workspaceId: string,
  direction: -1 | 1,
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  const idx = next.workspaces.findIndex((w) => w.id === workspaceId);
  if (idx === -1) return next;
  const targetIdx = idx + direction;
  if (targetIdx < 0 || targetIdx >= next.workspaces.length) return next;

  const [moved] = next.workspaces.splice(idx, 1);
  next.workspaces.splice(targetIdx, 0, moved);
  return next;
}

/**
 * Deletes a workspace page safely: refuses to delete 'ws-home' or the last remaining page.
 * All desktop items assigned to its boxes naturally return to Stardust Inbox.
 */
export function deleteWorkspaceSafely(
  data: WorkspacesData,
  workspaceId: string,
): WorkspacesData {
  if (workspaceId === 'ws-home' || data.workspaces.length <= 1) {
    return data;
  }
  const next: WorkspacesData = clonePlain(data);
  next.workspaces = next.workspaces.filter((w) => w.id !== workspaceId);
  if (next.activeWorkspaceId === workspaceId && next.workspaces.length > 0) {
    next.activeWorkspaceId = next.workspaces[0].id;
  }
  return next;
}

export type BoxSortMode = 'name' | 'freq' | 'recent';

/**
 * Sorts itemPaths inside a regular category box by name, launch frequency, or modifiedMs.
 */
export function sortItemsInBox(
  data: WorkspacesData,
  widgetId: string,
  mode: BoxSortMode,
  itemLookup: Map<string, DesktopItem>,
  launchCounts: Record<string, number> = {},
): WorkspacesData {
  const next: WorkspacesData = clonePlain(data);
  for (const ws of next.workspaces) {
    const widget = ws.widgets.find((w) => w.id === widgetId && !w.isInbox);
    if (!widget) continue;

    widget.itemPaths.sort((pa, pb) => {
      const a = itemLookup.get(pa);
      const b = itemLookup.get(pb);
      const nameA = (a?.alias || a?.name || pa).toLowerCase();
      const nameB = (b?.alias || b?.name || pb).toLowerCase();

      if (mode === 'freq') {
        const diff = (launchCounts[pb] ?? 0) - (launchCounts[pa] ?? 0);
        if (diff !== 0) return diff;
      } else if (mode === 'recent') {
        const diff = (b?.modifiedMs ?? 0) - (a?.modifiedMs ?? 0);
        if (diff !== 0) return diff;
      }
      return nameA.localeCompare(nameB, 'zh-CN');
    });
    return next;
  }
  return next;
}


/**
 * Moves an entire regular category box (preserving all its items, colors, locks, and ID)
 * to another workspace page, placing it in the next non-overlapping open slot.
 */
export function moveWidgetToWorkspace(
  data: WorkspacesData,
  sourceWorkspaceId: string,
  widgetId: string,
  targetWorkspaceId: string,
): { data: WorkspacesData; moved: boolean } {
  if (!sourceWorkspaceId || !targetWorkspaceId || sourceWorkspaceId === targetWorkspaceId) {
    return { data, moved: false };
  }
  const next: WorkspacesData = clonePlain(data);
  const srcWs = next.workspaces.find((w) => w.id === sourceWorkspaceId);
  const dstWs = next.workspaces.find((w) => w.id === targetWorkspaceId);
  if (!srcWs || !dstWs) {
    return { data, moved: false };
  }
  const idx = srcWs.widgets.findIndex((w) => w.id === widgetId);
  if (idx < 0) {
    return { data, moved: false };
  }
  const widget = srcWs.widgets[idx];
  if (widget.isInbox) {
    return { data, moved: false };
  }

  srcWs.widgets.splice(idx, 1);
  const slot = findNextOpenSlot(dstWs.widgets, widget.w, widget.h);
  widget.col = slot.col;
  widget.row = slot.row;
  dstWs.widgets.push(widget);
  return { data: next, moved: true };
}

export interface RuleReorgSuggestion {
  path: string;
  name: string;
  fromBoxId: string;
  fromBoxTitle: string;
  toBoxId: string;
  toBoxTitle: string;
  ruleName: string;
}

export function computeRuleReorgPlan(
  data: WorkspacesData,
  mergedItems: DesktopItem[],
  config: WorkbenchConfig,
  scope: 'inbox' | 'all' = 'inbox',
): RuleReorgSuggestion[] {
  const validBoxes = new Map<string, string>();
  for (const ws of data.workspaces) {
    for (const w of ws.widgets) {
      if (!w.mappedFolderPath) {
        validBoxes.set(w.id, w.title);
      }
    }
  }
  const validBoxIds = new Set(validBoxes.keys());
  const itemLookup = new Map(mergedItems.map((i) => [i.path, i]));
  const suggestions: RuleReorgSuggestion[] = [];

  for (const ws of data.workspaces) {
    for (const w of ws.widgets) {
      if (w.mappedFolderPath || w.locked) continue;
      if (scope === 'inbox' && !w.isInbox) continue;
      for (const path of w.itemPaths) {
        const item = itemLookup.get(path);
        if (!item) continue;
        const targetBoxId = matchAutoRouteRule(item, config.autoRouteRules, validBoxIds);
        if (!targetBoxId || targetBoxId === w.id) continue;
        const matchedRule = config.autoRouteRules.find(
          (r) =>
            r.enabled &&
            r.targetBoxId === targetBoxId &&
            matchAutoRouteRule(item, [r], validBoxIds) === targetBoxId,
        );
        suggestions.push({
          path,
          name: item.alias || item.name,
          fromBoxId: w.id,
          fromBoxTitle: w.title,
          toBoxId: targetBoxId,
          toBoxTitle: validBoxes.get(targetBoxId) || targetBoxId,
          ruleName: matchedRule?.name || '分流规则',
        });
      }
    }
  }

  return suggestions;
}
