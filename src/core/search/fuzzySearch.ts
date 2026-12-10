import type { DesktopItem } from '@/core/plugin-host/types';

function extractAcronym(text: string): string {
  return text
    .split(/[\s._-]+/)
    .filter(Boolean)
    .map((part) => part[0]?.toLowerCase() ?? '')
    .join('');
}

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
 * Zero-dependency fuzzy matcher for Phase 0.
 * Matches display name, custom alias, filename, and English/word acronyms.
 * Phase 1 will extend this with a compact offline Chinese pinyin-initial lookup table.
 */
export function scoreDesktopItem(item: DesktopItem, rawQuery: string): number {
  const q = rawQuery.trim().toLowerCase();
  if (!q) return 1;

  const candidates = [item.alias ?? '', item.name, item.extension]
    .map((v) => v.toLowerCase())
    .filter(Boolean);

  let best = 0;
  for (const text of candidates) {
    if (text === q) return 100;
    if (text.startsWith(q)) best = Math.max(best, 85);
    else if (text.includes(q)) best = Math.max(best, 70);
    else if (extractAcronym(text).startsWith(q)) best = Math.max(best, 60);
    else if (isSubsequence(q, text)) best = Math.max(best, 35);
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
