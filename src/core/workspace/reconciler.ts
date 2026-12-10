import type {
  AutoRouteRule,
  DesktopItem,
  WorkbenchConfig,
  WorkspacesData,
} from '../plugin-host/types.ts';

function clonePlain<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export interface ReconcileResult {
  data: WorkspacesData;
  newInboxPaths: string[];
  autoRoutedCount: number;
  prunedCount: number;
}

/**
 * Merges read-only desktop items with manually added external entries,
 * deduplicates by canonical path, and overlays virtual display aliases.
 */
export function mergeDesktopAndExternal(
  scanned: DesktopItem[],
  external: DesktopItem[],
  aliases: Record<string, string> = {},
): DesktopItem[] {
  const map = new Map<string, DesktopItem>();

  for (const item of scanned) {
    map.set(item.path, {
      ...item,
      alias: aliases[item.path] || item.alias,
    });
  }

  for (const ext of external) {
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
      const label = (item.alias || item.name).toLowerCase();
      if (keywords.length === 0 || !keywords.some((kw) => label.includes(kw))) {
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
): ReconcileResult {
  const next: WorkspacesData = clonePlain(data);
  const availablePaths = new Set(mergedItems.map((i) => i.path));
  const itemLookup = new Map(mergedItems.map((i) => [i.path, i]));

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
