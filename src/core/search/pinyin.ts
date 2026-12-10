const PINYIN_LETTERS = 'abcdefghjklmnopqrstwxyz';
const PINYIN_BOUNDARIES = [
  '啊', '芭', '擦', '搭', '蛾', '发', '噶', '哈',
  '讥', '喀', '垃', '妈', '拿', '哦', '啪', '期',
  '然', '撒', '塌', '挖', '昔', '压', '匝',
] as const;

const zhCollator = new Intl.Collator('zh-CN-u-co-pinyin');

function isHanChar(ch: string): boolean {
  const code = ch.charCodeAt(0);
  return code >= 0x4e00 && code <= 0x9fff;
}

/**
 * Extracts the lowercase pinyin initial (a-z) for a single CJK ideograph
 * using the built-in offline ICU zh-CN pinyin collator.
 */
export function getChineseInitial(char: string): string {
  if (!char || !isHanChar(char)) return '';
  if (zhCollator.compare(char, PINYIN_BOUNDARIES[0]) < 0) {
    return '';
  }
  for (let i = PINYIN_BOUNDARIES.length - 1; i >= 0; i -= 1) {
    if (zhCollator.compare(char, PINYIN_BOUNDARIES[i]) >= 0) {
      return PINYIN_LETTERS[i] ?? '';
    }
  }
  return '';
}

/**
 * Extracts compact search initials from mixed Chinese/English/numeric text.
 * Examples:
 * - "项目规划.md" -> "xmgh"
 * - "星空工作台" -> "xkgzt"
 * - "Visual Studio Code" -> "vsc"
 * - "微信WeChat" -> "wxwc"
 */
export function extractSearchInitials(text: string): string {
  if (!text) return '';
  // Strip common file extension when it's at the end so ".md" doesn't pollute initials
  const stripped = text.replace(/\.[a-z0-9]{1,6}$/i, '');
  const out: string[] = [];
  let prevWasAsciiWord = false;
  let prevWasUpper = false;

  for (const ch of stripped) {
    if (isHanChar(ch)) {
      const py = getChineseInitial(ch);
      if (py) out.push(py);
      prevWasAsciiWord = false;
      prevWasUpper = false;
      continue;
    }

    if (/[a-zA-Z0-9]/.test(ch)) {
      const isUpper = ch >= 'A' && ch <= 'Z';
      if (!prevWasAsciiWord || (isUpper && !prevWasUpper)) {
        out.push(ch.toLowerCase());
      }
      prevWasAsciiWord = true;
      prevWasUpper = isUpper;
      continue;
    }

    prevWasAsciiWord = false;
    prevWasUpper = false;
  }

  return out.join('');
}
