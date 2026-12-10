import { pluginActionBus } from './actionBus.ts';
import { tauriBridge } from '../tauri-bridge.ts';

interface TodoItem {
  id: string;
  text: string;
  done: boolean;
}

interface NotesState {
  mode?: 'note' | 'todo';
  noteText?: string;
  todos?: TodoItem[];
}

interface CalendarEvent {
  id: string;
  date: string;
  title: string;
}

function resolveDateStr(raw?: unknown): string {
  const s = typeof raw === 'string' ? raw.trim() : '';
  const base = new Date();
  if (!s || s === '今天' || s === 'today') {
    return base.toISOString().slice(0, 10);
  }
  if (s === '明天' || s === 'tomorrow') {
    base.setDate(base.getDate() + 1);
    return base.toISOString().slice(0, 10);
  }
  if (s === '后天') {
    base.setDate(base.getDate() + 2);
    return base.toISOString().slice(0, 10);
  }
  if (/^\d{4}-\d{2}-\d{2}$/.test(s)) {
    return s;
  }
  return base.toISOString().slice(0, 10);
}

export function registerBuiltinPluginTools(
  getActiveWidgetIdByPlugin: (pluginId: string) => string | null,
): void {
  const getNotesStorageId = (): string => {
    const wid = getActiveWidgetIdByPlugin('com.stellar.sticky-notes');
    return `notes_${wid || 'default'}`;
  };

  pluginActionBus.register({
    toolId: 'notes.add_todo',
    pluginId: 'com.stellar.sticky-notes',
    pluginName: '便签与待办',
    description: '向便签待办列表添加一条待办事项',
    risk: 'safe',
    paramsHint: '{"text": "待办内容"}',
    execute: async (args) => {
      const text = String(args.text ?? '').trim();
      if (!text) return '待办内容不能为空';
      const storageId = getNotesStorageId();
      const saved = (await tauriBridge.pluginStorageGet<NotesState>(storageId, 'state')) ?? {};
      const todos = Array.isArray(saved.todos) ? [...saved.todos] : [];
      todos.unshift({ id: String(Date.now()), text, done: false });
      await tauriBridge.pluginStorageSet(storageId, 'state', {
        mode: saved.mode ?? 'todo',
        noteText: saved.noteText ?? '',
        todos,
      });
      pluginActionBus.emitPluginDataChanged('com.stellar.sticky-notes');
      return `已添加待办：「${text}」`;
    },
  });

  pluginActionBus.register({
    toolId: 'notes.complete_todo',
    pluginId: 'com.stellar.sticky-notes',
    pluginName: '便签与待办',
    description: '将匹配关键词的待办事项标记为已完成',
    risk: 'safe',
    paramsHint: '{"keyword": "关键词"}',
    execute: async (args) => {
      const kw = String(args.keyword ?? '').trim().toLowerCase();
      if (!kw) return '请提供要完成的待办关键词';
      const storageId = getNotesStorageId();
      const saved = (await tauriBridge.pluginStorageGet<NotesState>(storageId, 'state')) ?? {};
      const todos = Array.isArray(saved.todos) ? [...saved.todos] : [];
      const target = todos.find((t) => !t.done && t.text.toLowerCase().includes(kw));
      if (!target) return `未找到包含「${kw}」的未完成待办`;
      target.done = true;
      await tauriBridge.pluginStorageSet(storageId, 'state', {
        mode: saved.mode ?? 'todo',
        noteText: saved.noteText ?? '',
        todos,
      });
      pluginActionBus.emitPluginDataChanged('com.stellar.sticky-notes');
      return `已完成待办：「${target.text}」`;
    },
  });

  pluginActionBus.register({
    toolId: 'notes.clear_done',
    pluginId: 'com.stellar.sticky-notes',
    pluginName: '便签与待办',
    description: '清空所有已完成的待办事项',
    risk: 'confirm',
    paramsHint: '{}',
    execute: async () => {
      const storageId = getNotesStorageId();
      const saved = (await tauriBridge.pluginStorageGet<NotesState>(storageId, 'state')) ?? {};
      const todos = Array.isArray(saved.todos) ? saved.todos : [];
      const remaining = todos.filter((t) => !t.done);
      const removedCount = todos.length - remaining.length;
      await tauriBridge.pluginStorageSet(storageId, 'state', {
        mode: saved.mode ?? 'todo',
        noteText: saved.noteText ?? '',
        todos: remaining,
      });
      pluginActionBus.emitPluginDataChanged('com.stellar.sticky-notes');
      return `已清理 ${removedCount} 条已完成待办`;
    },
  });

  pluginActionBus.register({
    toolId: 'calendar.add_event',
    pluginId: 'com.stellar.calendar',
    pluginName: '月历日程 & 倒数日',
    description: '添加日程或倒数日到指定日期（支持 今天/明天/后天/YYYY-MM-DD）',
    risk: 'safe',
    paramsHint: '{"title": "日程标题", "date": "YYYY-MM-DD"}',
    execute: async (args) => {
      const title = String(args.title ?? '').trim();
      if (!title) return '日程标题不能为空';
      const date = resolveDateStr(args.date);
      const saved =
        (await tauriBridge.pluginStorageGet<CalendarEvent[]>('com.stellar.calendar', 'events')) ??
        [];
      const next = [...saved, { id: String(Date.now()), date, title }];
      await tauriBridge.pluginStorageSet('com.stellar.calendar', 'events', next);
      pluginActionBus.emitPluginDataChanged('com.stellar.calendar');
      return `已添加 ${date} 日程：「${title}」`;
    },
  });

  pluginActionBus.register({
    toolId: 'calendar.list_events',
    pluginId: 'com.stellar.calendar',
    pluginName: '月历日程 & 倒数日',
    description: '查看当前已记录的日程与倒数日列表',
    risk: 'safe',
    paramsHint: '{}',
    execute: async () => {
      const saved =
        (await tauriBridge.pluginStorageGet<CalendarEvent[]>('com.stellar.calendar', 'events')) ??
        [];
      if (saved.length === 0) return '当前月历暂无日程记录';
      const lines = saved.slice(-8).map((e) => `${e.date}：${e.title}`);
      return `近期日程：\n${lines.join('\n')}`;
    },
  });

  pluginActionBus.register({
    toolId: 'pomodoro.start',
    pluginId: 'com.stellar.pomodoro',
    pluginName: '番茄专注钟',
    description: '开启指定分钟数的番茄专注计时（默认 25 分钟）',
    risk: 'safe',
    paramsHint: '{"minutes": 25}',
    execute: async (args) => {
      const minsRaw = Number(args.minutes ?? 25);
      const minutes = Number.isFinite(minsRaw) && minsRaw > 0 ? Math.min(120, Math.round(minsRaw)) : 25;
      pluginActionBus.emitPluginDataChanged('com.stellar.pomodoro', { action: 'start', minutes });
      return `已开启 ${minutes} 分钟番茄专注`;
    },
  });

  pluginActionBus.register({
    toolId: 'pomodoro.pause',
    pluginId: 'com.stellar.pomodoro',
    pluginName: '番茄专注钟',
    description: '暂停当前番茄专注计时',
    risk: 'safe',
    paramsHint: '{}',
    execute: async () => {
      pluginActionBus.emitPluginDataChanged('com.stellar.pomodoro', { action: 'pause' });
      return '已暂停番茄专注计时';
    },
  });

  pluginActionBus.register({
    toolId: 'window.control',
    pluginId: 'com.stellar.window-ctrl',
    pluginName: '多窗口分屏与置顶',
    description: '控制外部窗口置顶、左/右半屏分屏或最大化',
    risk: 'safe',
    paramsHint: '{"keyword": "窗口名", "action": "toggle_topmost|snap_left|snap_right|maximize|focus_only"}',
    execute: async (args) => {
      const keyword = String(args.keyword ?? '').trim().toLowerCase();
      const action = String(args.action ?? 'focus_only');
      const windows = await tauriBridge.listExternalWindows();
      const win = windows.find((w) => w.title.toLowerCase().includes(keyword));
      if (!win) {
        return keyword ? `未找到标题包含「${keyword}」的运行中窗口` : '未找到目标窗口';
      }
      await tauriBridge.controlExternalWindow(win.hwnd, action);
      const labelMap: Record<string, string> = {
        toggle_topmost: '切换置顶',
        snap_left: '左半屏分屏',
        snap_right: '右半屏分屏',
        maximize: '最大化',
        focus_only: '聚焦前置',
      };
      return `已对「${win.title}」执行：${labelMap[action] ?? action}`;
    },
  });

  pluginActionBus.register({
    toolId: 'port.query',
    pluginId: 'com.stellar.port-process',
    pluginName: '端口与串口透视',
    description: '查询指定 TCP 端口或当前监听端口占用进程',
    risk: 'safe',
    paramsHint: '{"port": 8080}',
    execute: async (args) => {
      const targetPort = args.port !== undefined && args.port !== null ? Number(args.port) : null;
      const ports = await tauriBridge.listTcpPorts();
      const matched =
        targetPort && Number.isFinite(targetPort)
          ? ports.filter((p) => p.port === targetPort)
          : ports.slice(0, 8);
      if (matched.length === 0) {
        return targetPort ? `当前未检测到 ${targetPort} 端口占用` : '当前无监听中的 TCP 端口';
      }
      const lines = matched.map((p) => `端口 ${p.port} → ${p.processName} (PID ${p.pid}, ${p.state})`);
      return lines.join('\n');
    },
  });

  pluginActionBus.register({
    toolId: 'port.kill',
    pluginId: 'com.stellar.port-process',
    pluginName: '端口与串口透视',
    description: '结束占用指定端口或指定 PID 的进程',
    risk: 'confirm',
    paramsHint: '{"port": 3000}',
    execute: async (args) => {
      let pid = args.pid !== undefined ? Number(args.pid) : 0;
      const port = args.port !== undefined ? Number(args.port) : 0;
      if (!pid && port) {
        const ports = await tauriBridge.listTcpPorts();
        const found = ports.find((p) => p.port === port);
        if (!found) return `未找到占用 ${port} 端口的进程`;
        pid = found.pid;
      }
      if (!pid) return '请提供有效的端口号或 PID';
      await tauriBridge.killProcessByPid(pid);
      return `已结束进程 PID ${pid}${port ? `（端口 ${port}）` : ''}`;
    },
  });

  pluginActionBus.register({
    toolId: 'clipboard.search',
    pluginId: 'com.stellar.clipboard',
    pluginName: '剪贴板历史',
    description: '搜索剪贴板历史记录（可指定关键词，不传则返回最近 6 条）',
    risk: 'safe',
    paramsHint: '{"keyword": "关键词"}',
    execute: async (args) => {
      const kw = String(args.keyword ?? '').trim().toLowerCase();
      const history =
        (await tauriBridge.pluginStorageGet<Array<{ id: string; text: string; pinned: boolean }>>(
          'com.stellar.clipboard',
          'history',
        )) ?? [];
      const matched = (kw ? history.filter((e) => e.text.toLowerCase().includes(kw)) : history).slice(
        0,
        6,
      );
      if (matched.length === 0) {
        return kw ? `剪贴板历史中未找到包含「${kw}」的记录` : '当前剪贴板历史为空';
      }
      return matched
        .map((e, idx) => {
          const singleLine = e.text.replace(/\s+/g, ' ').trim();
          const preview = singleLine.length > 80 ? `${singleLine.slice(0, 80)}…` : singleLine;
          return `${idx + 1}. ${e.pinned ? '📌 ' : ''}${preview}`;
        })
        .join('\n');
    },
  });

  pluginActionBus.register({
    toolId: 'script.run',
    pluginId: 'com.stellar.script-deck',
    pluginName: '一键指令 & 脚本面板',
    description: '按名称匹配并运行脚本面板中的预设命令',
    risk: 'confirm',
    paramsHint: '{"name": "刷新 DNS"}',
    execute: async (args) => {
      const targetName = String(args.name ?? '').trim().toLowerCase();
      if (!targetName) return '请指定要运行的脚本名称';
      const wid = getActiveWidgetIdByPlugin('com.stellar.script-deck');
      const saved =
        (await tauriBridge.pluginStorageGet<
          Array<{ id: string; name: string; command: string; cwd: string; detach: boolean }>
        >(`scripts_${wid || 'default'}`, 'list')) ?? [];
      const defaults = [
        { id: 's1', name: '刷新 DNS', command: 'ipconfig /flushdns', cwd: '', detach: false },
        { id: 's2', name: '本机局域网 IP', command: 'ipconfig | findstr IPv4', cwd: '', detach: false },
        {
          id: 's3',
          name: '在线串口设备',
          command: 'Get-CimInstance Win32_SerialPort | Select DeviceID,Description',
          cwd: '',
          detach: false,
        },
      ];
      const pool = saved.length > 0 ? saved : defaults;
      const item = pool.find((s) => s.name.toLowerCase().includes(targetName));
      if (!item) return `未在脚本面板中找到名称包含「${targetName}」的脚本`;
      const res = await tauriBridge.runCustomScript(item.command, item.cwd || null, item.detach);
      const out = (res.stdout || res.stderr || '').trim();
      return `[${item.name}] exit=${res.exitCode} (${res.durationMs}ms)${out ? `\n${out}` : ''}`;
    },
  });

  pluginActionBus.register({
    toolId: 'recent.search',
    pluginId: 'com.stellar.recent-radar',
    pluginName: '最近文件雷达',
    description: '检索最近修改或访问的文件（可按关键词与今日/文档/压缩包过滤）',
    risk: 'safe',
    paramsHint: '{"keyword": "周报", "filter": "today|doc|archive"}',
    execute: async (args) => {
      const kw = String(args.keyword ?? '').trim().toLowerCase();
      const filter = String(args.filter ?? 'all');
      const files = await tauriBridge.getRecentFiles(25);
      const startOfDay = new Date().setHours(0, 0, 0, 0);
      const matched = files
        .filter((f) => {
          if (filter === 'today' && f.modifiedMs < startOfDay) return false;
          if (filter === 'doc' && f.category !== 'doc') return false;
          if (
            filter === 'archive' &&
            !['zip', 'rar', '7z', 'tar', 'gz'].includes(f.extension.toLowerCase())
          ) {
            return false;
          }
          if (kw && !f.name.toLowerCase().includes(kw) && !f.path.toLowerCase().includes(kw)) {
            return false;
          }
          return true;
        })
        .slice(0, 8);
      if (matched.length === 0) {
        return kw ? `最近文件中未找到包含「${kw}」的项目` : '暂无符合条件的最近文件';
      }
      return matched.map((f, idx) => `${idx + 1}. ${f.name} (${f.path})`).join('\n');
    },
  });
}
