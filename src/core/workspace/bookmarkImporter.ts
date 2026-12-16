export interface ParsedBookmark {
  url: string;
  title: string;
  folder: string;
  iconDataUrl?: string;
}

function decodeHtmlEntities(raw: string): string {
  return raw
    .replace(/&amp;/gi, '&')
    .replace(/&lt;/gi, '<')
    .replace(/&gt;/gi, '>')
    .replace(/&quot;/gi, '"')
    .replace(/&#39;|&apos;/gi, "'")
    .trim();
}

export function parseNetscapeBookmarksHtml(html: string): ParsedBookmark[] {
  const results: ParsedBookmark[] = [];
  const seenUrls = new Set<string>();
  const folderStack: string[] = [];
  let pendingFolder: string | null = null;

  const tokenRegex = /<H3\b[^>]*>([\s\S]*?)<\/H3>|<DL\b[^>]*>|<\/DL>|<A\b([^>]*)>([\s\S]*?)<\/A>/gi;
  let match: RegExpExecArray | null;

  while ((match = tokenRegex.exec(html)) !== null) {
    const full = match[0];
    if (/^<H3\b/i.test(full)) {
      pendingFolder = decodeHtmlEntities(match[1].replace(/<[^>]+>/g, ''));
    } else if (/^<DL\b/i.test(full)) {
      if (pendingFolder) {
        folderStack.push(pendingFolder);
        pendingFolder = null;
      } else {
        folderStack.push('');
      }
    } else if (/^<\/DL>/i.test(full)) {
      folderStack.pop();
    } else if (/^<A\b/i.test(full)) {
      const attrs = match[2] ?? '';
      const rawTitle = match[3] ?? '';
      const hrefMatch = attrs.match(/\bHREF\s*=\s*"([^"]+)"|\bHREF\s*=\s*'([^']+)'/i);
      const url = decodeHtmlEntities((hrefMatch?.[1] ?? hrefMatch?.[2] ?? '').trim());
      if (!/^https?:\/\//i.test(url)) continue;

      const normUrl = url.replace(/\/+$/, '');
      if (seenUrls.has(normUrl)) continue;
      seenUrls.add(normUrl);

      const iconMatch = attrs.match(/\bICON\s*=\s*"(data:image\/[^"]+)"|\bICON\s*=\s*'(data:image\/[^']+)'/i);
      const iconDataUrl = iconMatch?.[1] ?? iconMatch?.[2];
      const title = decodeHtmlEntities(rawTitle.replace(/<[^>]+>/g, '')) || url;
      const folder = folderStack.filter(Boolean).join(' / ') || '根目录';

      results.push({
        url,
        title,
        folder,
        ...(iconDataUrl ? { iconDataUrl } : {}),
      });
    }
  }

  return results;
}
