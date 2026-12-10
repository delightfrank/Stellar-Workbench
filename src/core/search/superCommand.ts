export interface MathEvalResult {
  value: number;
  display: string;
  hex?: string;
  bin?: string;
}

export interface SystemCommandItem {
  id: string;
  label: string;
  hint: string;
  keywords: string[];
}

export interface WebSearchCommand {
  engine: string;
  query: string;
  url: string;
}

export const SYSTEM_COMMANDS: SystemCommandItem[] = [
  { id: 'lock_screen', label: '锁定电脑', hint: 'Windows 锁屏', keywords: ['锁屏', 'suoping', 'lock'] },
  { id: 'open_recycle_bin', label: '打开回收站', hint: '浏览已删除文件', keywords: ['回收站', 'huishouzhan', 'recycle'] },
  { id: 'task_manager', label: '打开任务管理器', hint: '查看进程与性能', keywords: ['任务管理器', 'rwglq', 'taskmgr'] },
  { id: 'system_settings', label: '打开系统设置', hint: 'Windows 设置', keywords: ['设置', 'shezhi', 'settings'] },
  { id: 'control_panel', label: '打开控制面板', hint: '经典控制面板', keywords: ['控制面板', 'kzmb', 'control'] },
  { id: 'toggle_native_icons', label: '显示 / 隐藏原生桌面图标', hint: '一键切换桌面图标', keywords: ['桌面图标', 'zmtb', 'icons'] },
  { id: 'open_screen_pin', label: '屏幕贴图截屏', hint: '框选屏幕并置顶钉在桌面', keywords: ['贴图', '截屏', 'tietu', 'jieping', 'pin'] },
  { id: 'open_dev_toolbox', label: '打开工程师百宝箱', hint: '取色器 / 位运算 / CRC 校验', keywords: ['工具箱', '取色', 'gongjuxiang', 'quse', 'toolbox'] },
  { id: 'open_lan_drop', label: '打开局域网快传', hint: '手机扫码互传文件与文字', keywords: ['快传', 'kuaichuan', 'landrop'] },
];

export function matchSystemCommands(query: string): SystemCommandItem[] {
  const raw = query.trim();
  if (!raw) return [];
  const isPrefixed = raw.startsWith('>');
  const q = (isPrefixed ? raw.slice(1) : raw).trim().toLowerCase();
  if (!q) return isPrefixed ? SYSTEM_COMMANDS : [];

  return SYSTEM_COMMANDS.filter(
    (cmd) =>
      cmd.label.toLowerCase().includes(q) ||
      cmd.keywords.some((k) => k.includes(q)),
  );
}

export function parseWebSearchQuery(query: string): WebSearchCommand | null {
  const trimmed = query.trim();
  const m = trimmed.match(/^(g|bd|gh|bili)\s+(.+)$/i);
  if (!m) return null;
  const prefix = m[1].toLowerCase();
  const q = m[2].trim();
  if (!q) return null;

  const encoded = encodeURIComponent(q);
  if (prefix === 'g') return { engine: 'Google 搜索', query: q, url: `https://www.google.com/search?q=${encoded}` };
  if (prefix === 'bd') return { engine: '百度搜索', query: q, url: `https://www.baidu.com/s?wd=${encoded}` };
  if (prefix === 'gh') return { engine: 'GitHub 搜索', query: q, url: `https://github.com/search?q=${encoded}` };
  return { engine: 'Bilibili 搜索', query: q, url: `https://search.bilibili.com/all?keyword=${encoded}` };
}

/**
 * Safe recursive-descent math & radix evaluator (zero eval/Function).
 */
export function evaluateMathOrBase(input: string): MathEvalResult | null {
  const raw = input.trim();
  if (!raw) return null;

  // Radix literal: 0xFF or 0b1010
  if (/^0x[0-9a-f]+$/i.test(raw)) {
    const val = Number.parseInt(raw.slice(2), 16);
    if (!Number.isFinite(val)) return null;
    return {
      value: val,
      display: String(val),
      hex: `0x${val.toString(16).toUpperCase()}`,
      bin: `0b${val.toString(2)}`,
    };
  }
  if (/^0b[01]+$/i.test(raw)) {
    const val = Number.parseInt(raw.slice(2), 2);
    if (!Number.isFinite(val)) return null;
    return {
      value: val,
      display: String(val),
      hex: `0x${val.toString(16).toUpperCase()}`,
      bin: `0b${val.toString(2)}`,
    };
  }

  const decMatch = raw.match(/^dec\s+(\d+)$/i);
  if (decMatch) {
    const val = Number.parseInt(decMatch[1], 10);
    return {
      value: val,
      display: String(val),
      hex: `0x${val.toString(16).toUpperCase()}`,
      bin: `0b${val.toString(2)}`,
    };
  }

  // Must contain at least one operator to avoid treating plain numbers as math
  if (!/[+\-*/%^()]/.test(raw) || !/^[0-9+\-*/%^().\s]+$/.test(raw)) {
    return null;
  }

  const tokens = raw.replace(/\s+/g, '').match(/(\d+(?:\.\d+)?|[+\-*/%^()])/g);
  if (!tokens || tokens.join('') !== raw.replace(/\s+/g, '')) {
    return null;
  }

  let pos = 0;
  const peek = () => tokens[pos];
  const consume = () => tokens[pos++];

  function parseExpr(): number {
    let left = parseTerm();
    while (peek() === '+' || peek() === '-') {
      const op = consume();
      const right = parseTerm();
      left = op === '+' ? left + right : left - right;
    }
    return left;
  }

  function parseTerm(): number {
    let left = parsePower();
    while (peek() === '*' || peek() === '/' || peek() === '%') {
      const op = consume();
      const right = parsePower();
      if (op === '*') left *= right;
      else if (op === '/') {
        if (right === 0) throw new Error('Division by zero');
        left /= right;
      } else {
        left %= right;
      }
    }
    return left;
  }

  function parsePower(): number {
    let base = parseUnary();
    if (peek() === '^') {
      consume();
      const exp = parsePower();
      base = Math.pow(base, exp);
    }
    return base;
  }

  function parseUnary(): number {
    if (peek() === '-') {
      consume();
      return -parsePrimary();
    }
    if (peek() === '+') {
      consume();
      return parsePrimary();
    }
    return parsePrimary();
  }

  function parsePrimary(): number {
    const tok = peek();
    if (tok === '(') {
      consume();
      const val = parseExpr();
      if (consume() !== ')') throw new Error('Unmatched paren');
      return val;
    }
    if (tok && /^\d+(?:\.\d+)?$/.test(tok)) {
      consume();
      return Number.parseFloat(tok);
    }
    throw new Error('Unexpected token');
  }

  try {
    const val = parseExpr();
    if (pos !== tokens.length || !Number.isFinite(val)) return null;
    const rounded = Number.isInteger(val) ? val : Number(val.toFixed(6));
    const res: MathEvalResult = { value: rounded, display: String(rounded) };
    if (Number.isInteger(rounded) && rounded >= 0 && rounded <= 0xffff_ffff) {
      res.hex = `0x${rounded.toString(16).toUpperCase()}`;
      res.bin = `0b${rounded.toString(2)}`;
    }
    return res;
  } catch {
    return null;
  }
}
