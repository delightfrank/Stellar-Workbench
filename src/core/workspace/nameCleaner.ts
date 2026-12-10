const REDUNDANT_SUFFIXES = [
  '.lnk',
  '.url',
  '.exe',
  ' - 快捷方式',
  ' - Shortcut',
  ' (Simplified Chinese)',
  ' - 简体中文',
  ' (64-bit)',
  ' (x64)',
];

/**
 * Non-destructively strips redundant shortcut suffixes from display names.
 */
export function cleanDisplayName(raw: string): string {
  let s = raw.trim();
  while (true) {
    let changed = false;
    const lower = s.toLowerCase();
    for (const suf of REDUNDANT_SUFFIXES) {
      const sufLower = suf.toLowerCase();
      if (lower.endsWith(sufLower) && s.length > suf.length) {
        s = s.slice(0, s.length - suf.length).trimEnd();
        changed = true;
        break;
      }
    }
    if (!changed) break;
  }
  return s || raw;
}
