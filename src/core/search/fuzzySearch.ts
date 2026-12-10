import type { DesktopItem } from '../plugin-host/types.ts';
import { extractSearchInitials } from './pinyin.ts';

function isSubsequence(needle: string, haystack: string): boolean {
  let i = 0;
  for (let j = 0; j < haystack.length && i < needle.length; j += 1) {
    if (needle[i] === haystack[j]) {
      i += 1;
    }
  }
  return i === needle.length;
}

/**
 * Offline fuzzy matcher supporting display name, custom alias,
 * extension, and Chinese/English search initials.
 */
export function scoreDesktopItem(item: DesktopItem, rawQuery: string): number {
  const q = rawQuery.trim().toLowerCase();
  if (!q) return 1;

  // Give custom alias a slight tie-breaker boost over raw filename
  const weightedCandidates: Array<{ text: string; boost: number }> = [];
  if (item.alias) {
    weightedCandidates.push({ text: item.alias, boost: 2 });
  }
  weightedCandidates.push({ text: item.name, boost: 0 });
  if (item.extension) {
    weightedCandidates.push({ text: item.extension, boost: 0 });
  }

  let best = 0;
  for (const { text, boost } of weightedCandidates) {
    const lower = text.toLowerCase();
    if (lower === q) {
      best = Math.max(best, 100 + boost);
      continue;
    }
    if (lower.startsWith(q)) {
      best = Math.max(best, 85 + boost);
      continue;
    }
    if (lower.includes(q)) {
      best = Math.max(best, 70 + boost);
    }

    const initials = extractSearchInitials(text);
    if (initials) {
      if (initials.startsWith(q)) {
        best = Math.max(best, 65 + boost);
      } else if (initials.includes(q)) {
        best = Math.max(best, 55 + boost);
      }
    }

    if (best === 0 && isSubsequence(q, lower)) {
      best = Math.max(best, 35);
    }
  }

  return best;
}

export function filterDesktopItems(items: DesktopItem[], query: string): DesktopItem[] {
  const q = query.trim();
  if (!q) return items;
  return items
    .map((item) => ({ item, score: scoreDesktopItem(item, q) }))
    .filter((entry) => entry.score > 0)
    .sort((a, b) => b.score - a.score)
    .map((entry) => entry.item);
}
