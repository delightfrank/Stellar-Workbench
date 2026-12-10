import type { ThemeId } from '../plugin-host/types.ts';

export interface WorkbenchAgentContext {
  activeWorkspaceId: string;
  workspaces: Array<{ id: string; name: string }>;
  boxes: Array<{ id: string; title: string }>;
  items: Array<{ path: string; name: string; alias?: string; category: string }>;
  workflows: Array<{ id: string; name: string }>;
  widgets: Array<{ pluginId: string; name: string; defaultW: number; defaultH: number }>;
  themes: Array<{ id: ThemeId; name: string }>;
  activePluginIds?: string[];
  pluginTools?: Array<{
    toolId: string;
    pluginId: string;
    pluginName: string;
    description: string;
    risk: 'safe' | 'confirm';
    paramsHint?: string;
  }>;
}

export type WorkbenchAction =
  | { type: 'launch_items'; risk: 'safe'; summary: string; paths: string[]; names: string[] }
  | { type: 'run_workflow'; risk: 'safe'; summary: string; workflowId: string; workflowName: string }
  | { type: 'pin_dock'; risk: 'safe'; summary: string; paths: string[]; names: string[] }
  | { type: 'switch_workspace'; risk: 'safe'; summary: string; workspaceId: string; workspaceName: string }
  | { type: 'create_workspace'; risk: 'safe'; summary: string; name: string }
  | { type: 'create_box'; risk: 'safe'; summary: string; title: string }
  | { type: 'add_widget'; risk: 'safe'; summary: string; pluginId: string; title: string; w: number; h: number }
  | { type: 'set_theme'; risk: 'safe'; summary: string; themeId: ThemeId; themeName: string }
  | { type: 'toggle_native_icons'; risk: 'safe'; summary: string }
  | { type: 'hide_workbench'; risk: 'safe'; summary: string }
  | {
      type: 'move_items';
      risk: 'confirm';
      summary: string;
      paths: string[];
      names: string[];
      targetBoxId: string;
      targetBoxTitle: string;
    }
  | { type: 'smart_organize'; risk: 'confirm'; summary: string }
  | {
      type: 'invoke_plugin_tool';
      risk: 'safe' | 'confirm';
      summary: string;
      toolId: string;
      pluginId: string;
      pluginName: string;
      args: Record<string, unknown>;
    };

function normalize(s: string): string {
  return s.trim().toLowerCase();
}

function findMatchingItems(
  query: string,
  items: WorkbenchAgentContext['items'],
): WorkbenchAgentContext['items'] {
  const q = normalize(query);
  if (!q) return [];
  const exact = items.filter(
    (i) => normalize(i.name) === q || (i.alias && normalize(i.alias) === q),
  );
  if (exact.length > 0) return exact.slice(0, 3);
  return items
    .filter(
      (i) =>
        normalize(i.name).includes(q) ||
        (i.alias ? normalize(i.alias).includes(q) : false),
    )
    .slice(0, 5);
}

const WIDGET_ALIASES: Array<[string[], string]> = [
  [['番茄', '专注', 'pomodoro'], 'com.stellar.pomodoro'],
  [['便签', '待办', 'todo', '备忘'], 'com.stellar.sticky-notes'],
  [['日历', '月历', '倒数日', '日程'], 'com.stellar.calendar'],
  [['监控', 'cpu', '内存', '性能'], 'com.stellar.sys-monitor'],
  [['剪贴板', '剪切板', 'clipboard'], 'com.stellar.clipboard'],
  [['分屏', '窗口', '置顶'], 'com.stellar.window-ctrl'],
  [['暂存架', '中转', '暂存'], 'com.stellar.drop-shelf'],
  [['脚本', '命令', '指令'], 'com.stellar.script-deck'],
  [['端口', '串口', '进程'], 'com.stellar.port-process'],
  [['最近', '雷达'], 'com.stellar.recent-radar'],
  [['每日', '日报', '脉冲'], 'com.stellar.daily-pulse'],
];

function parseSingleLocalCommand(
  input: string,
  ctx: WorkbenchAgentContext,
): { reply: string; actions: WorkbenchAction[] } | null {
  const raw = input.trim();
  if (!raw) return null;
  const q = normalize(raw);

  // 0a. 组合场景：进入专注模式
  if (/^(?:进入|开启|打开)专注模式$/.test(q)) {
    return {
      reply: '已为你开启专注模式：启动 25 分钟番茄钟并切换原生桌面图标。',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: '开启 25 分钟番茄钟',
          toolId: 'pomodoro.start',
          pluginId: 'com.stellar.pomodoro',
          pluginName: '番茄专注钟',
          args: { minutes: 25 },
        },
        {
          type: 'toggle_native_icons',
          risk: 'safe',
          summary: '切换原生桌面图标显示',
        },
      ],
    };
  }

  // 0b. 剪贴板检索
  const clipMatch = raw.match(/^(?:搜(?:索)?|查(?:找)?|看)?剪贴板[：:\s]*(.*)$/);
  if (clipMatch) {
    const keyword = (clipMatch[1] ?? '').trim();
    return {
      reply: keyword ? `正在剪贴板历史中搜索「${keyword}」：` : '最近剪贴板记录：',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: keyword ? `搜索剪贴板「${keyword}」` : '查看剪贴板历史',
          toolId: 'clipboard.search',
          pluginId: 'com.stellar.clipboard',
          pluginName: '剪贴板历史',
          args: keyword ? { keyword } : {},
        },
      ],
    };
  }

  // 0c. 运行脚本（需确认）
  const scriptMatch = raw.match(/^(?:运行|执行)脚本[：:\s]*(.+)$/);
  if (scriptMatch?.[1]) {
    const name = scriptMatch[1].trim();
    return {
      reply: `已准备好运行脚本「${name}」，请确认是否执行。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'confirm',
          summary: `运行脚本「${name}」`,
          toolId: 'script.run',
          pluginId: 'com.stellar.script-deck',
          pluginName: '一键指令 & 脚本面板',
          args: { name },
        },
      ],
    };
  }

  // 0d. 最近文件检索
  const recentMatch = raw.match(
    /^(?:查看|找|搜)?(?:最近(?:文件|文档)|今天改了什么文件)[：:\s]*(.*)$/,
  );
  if (recentMatch) {
    const keyword = (recentMatch[1] ?? '').trim();
    const filter = raw.includes('今天') ? 'today' : raw.includes('文档') ? 'doc' : 'all';
    return {
      reply: keyword ? `正在最近文件中查找「${keyword}」：` : '近期修改的文件：',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: keyword ? `查找最近文件「${keyword}」` : '查看最近文件',
          toolId: 'recent.search',
          pluginId: 'com.stellar.recent-radar',
          pluginName: '最近文件雷达',
          args: { keyword, filter },
        },
      ],
    };
  }

  // 0. 插件能力本地直达（便签 / 月历 / 番茄钟 / 分屏置顶 / 端口透视）
  const addTodoMatch = raw.match(/^(?:记一条待办|加待办|添加待办|提醒我)[：:\s]*(.+)$/);
  if (addTodoMatch?.[1]) {
    const text = addTodoMatch[1].trim();
    return {
      reply: `正在记录待办：「${text}」。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: `添加待办「${text}」`,
          toolId: 'notes.add_todo',
          pluginId: 'com.stellar.sticky-notes',
          pluginName: '便签与待办',
          args: { text },
        },
      ],
    };
  }

  const doneTodoMatch = raw.match(/^(?:完成待办|勾掉待办|标记完成)[：:\s]*(.+)$/);
  if (doneTodoMatch?.[1]) {
    const keyword = doneTodoMatch[1].trim();
    return {
      reply: `正在将包含「${keyword}」的待办标记为完成。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: `完成待办「${keyword}」`,
          toolId: 'notes.complete_todo',
          pluginId: 'com.stellar.sticky-notes',
          pluginName: '便签与待办',
          args: { keyword },
        },
      ],
    };
  }

  if (/^(?:清空|清理)已完成待办$/.test(q)) {
    return {
      reply: '已准备好清理所有已完成待办，请确认是否执行。',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'confirm',
          summary: '清空所有已完成待办',
          toolId: 'notes.clear_done',
          pluginId: 'com.stellar.sticky-notes',
          pluginName: '便签与待办',
          args: {},
        },
      ],
    };
  }

  const calAddMatch = raw.match(
    /^(今天|明天|后天|\d{4}-\d{2}-\d{2})?(?:加|添加|新建)(?:一个)?(?:日程|倒数日)[：:\s]*(.+)$/,
  );
  if (calAddMatch?.[2]) {
    const date = calAddMatch[1] || '今天';
    const title = calAddMatch[2].trim();
    return {
      reply: `正在添加 ${date} 日程：「${title}」。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: `添加 ${date} 日程「${title}」`,
          toolId: 'calendar.add_event',
          pluginId: 'com.stellar.calendar',
          pluginName: '月历日程 & 倒数日',
          args: { date, title },
        },
      ],
    };
  }

  if (/^(?:查看日程|有什么日程|近期日程)$/.test(q)) {
    return {
      reply: '正在查询月历日程：',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: '查询月历日程',
          toolId: 'calendar.list_events',
          pluginId: 'com.stellar.calendar',
          pluginName: '月历日程 & 倒数日',
          args: {},
        },
      ],
    };
  }

  const pomoStartMatch = raw.match(/^(?:开启|开始|启动)(?:(\d+)分钟?)?番茄钟$/);
  if (pomoStartMatch) {
    const minutes = pomoStartMatch[1] ? Number(pomoStartMatch[1]) : 25;
    return {
      reply: `正在开启 ${minutes} 分钟番茄专注钟。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: `开启 ${minutes} 分钟番茄钟`,
          toolId: 'pomodoro.start',
          pluginId: 'com.stellar.pomodoro',
          pluginName: '番茄专注钟',
          args: { minutes },
        },
      ],
    };
  }

  if (/^(?:暂停|停止)番茄钟$/.test(q)) {
    return {
      reply: '正在暂停番茄专注钟。',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: '暂停番茄钟',
          toolId: 'pomodoro.pause',
          pluginId: 'com.stellar.pomodoro',
          pluginName: '番茄专注钟',
          args: {},
        },
      ],
    };
  }

  const winCtrlMatch = raw.match(
    /^把(.+?)(置顶|取消置顶|分屏到左|左半屏|分屏到右|右半屏|最大化)$/,
  );
  if (winCtrlMatch?.[1] && winCtrlMatch?.[2]) {
    const keyword = winCtrlMatch[1].trim();
    const actWord = winCtrlMatch[2];
    const action =
      actWord.includes('置顶')
        ? 'toggle_topmost'
        : actWord.includes('左')
          ? 'snap_left'
          : actWord.includes('右')
            ? 'snap_right'
            : 'maximize';
    return {
      reply: `正在对「${keyword}」执行${actWord}。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: `窗口${actWord}：${keyword}`,
          toolId: 'window.control',
          pluginId: 'com.stellar.window-ctrl',
          pluginName: '多窗口分屏与置顶',
          args: { keyword, action },
        },
      ],
    };
  }

  const portQueryMatch = raw.match(/^(?:查(?:一下)?(\d+)端口|查看端口占用)$/);
  if (portQueryMatch) {
    const port = portQueryMatch[1] ? Number(portQueryMatch[1]) : undefined;
    return {
      reply: port ? `正在查询 ${port} 端口占用：` : '正在查询当前监听端口：',
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'safe',
          summary: port ? `查询 ${port} 端口` : '查询监听端口',
          toolId: 'port.query',
          pluginId: 'com.stellar.port-process',
          pluginName: '端口与串口透视',
          args: port ? { port } : {},
        },
      ],
    };
  }

  const portKillMatch = raw.match(/^(?:杀掉|结束|关闭)占用?(\d+)端口(?:的进程)?$/);
  if (portKillMatch?.[1]) {
    const port = Number(portKillMatch[1]);
    return {
      reply: `已准备好结束占用 ${port} 端口的进程，请确认是否执行。`,
      actions: [
        {
          type: 'invoke_plugin_tool',
          risk: 'confirm',
          summary: `结束占用 ${port} 端口的进程`,
          toolId: 'port.kill',
          pluginId: 'com.stellar.port-process',
          pluginName: '端口与串口透视',
          args: { port },
        },
      ],
    };
  }

  // 1. 一键智能整理
  if (/(一键|智能|自动)?整理(桌面|图标|收件箱)?$/.test(q) || q === '整理桌面' || q === '智能整理') {
    return {
      reply: '已为你准备好「一键智能整理」操作，确认后将按规则自动归类桌面图标（支持 Ctrl+Z 撤销）。',
      actions: [{ type: 'smart_organize', risk: 'confirm', summary: '一键智能整理桌面图标' }],
    };
  }

  // 2. 隐藏/显示原生桌面图标
  if (/(隐藏|显示|切换).*(原生|桌面)?图标/.test(q)) {
    return {
      reply: '已为你切换原生桌面图标的显示状态。',
      actions: [{ type: 'toggle_native_icons', risk: 'safe', summary: '切换原生桌面图标显示' }],
    };
  }

  // 3. 隐藏/收起工作台
  if (/^(隐藏|收起|最小化)工作台$/.test(q)) {
    return {
      reply: '正在收起星空工作台。',
      actions: [{ type: 'hide_workbench', risk: 'safe', summary: '隐藏工作台窗口' }],
    };
  }

  // 4. 切换主题
  if (/切换.*主题|换成.*主题|浅色主题|深色主题|极光|琥珀|星雾/.test(q)) {
    const matchedTheme = ctx.themes.find(
      (t) =>
        q.includes(normalize(t.name)) ||
        q.includes(normalize(t.id)) ||
        (q.includes('浅色') && t.id.includes('light')) ||
        (q.includes('极光') && t.id.includes('aurora')) ||
        (q.includes('琥珀') && t.id.includes('amber')) ||
        (q.includes('星雾') && t.id.includes('starlight')),
    );
    if (matchedTheme) {
      return {
        reply: `已将工作台主题切换为「${matchedTheme.name}」。`,
        actions: [
          {
            type: 'set_theme',
            risk: 'safe',
            summary: `切换主题为 ${matchedTheme.name}`,
            themeId: matchedTheme.id,
            themeName: matchedTheme.name,
          },
        ],
      };
    }
  }

  // 5. 新建星域
  const createWsMatch = raw.match(/^(?:新建|创建|添加)星域[：:\s]*(.+)$/);
  if (createWsMatch?.[1]) {
    const name = createWsMatch[1].trim();
    return {
      reply: `已为你创建并切换到新星域「${name}」。`,
      actions: [{ type: 'create_workspace', risk: 'safe', summary: `新建星域「${name}」`, name }],
    };
  }

  // 6. 切换星域
  const switchWsMatch = raw.match(/^(?:切换到?|打开)星域[：:\s]*(.+)$/) || raw.match(/^切换到(.+)$/);
  if (switchWsMatch?.[1]) {
    const targetName = normalize(switchWsMatch[1].replace(/星域$/, ''));
    const ws = ctx.workspaces.find((w) => normalize(w.name).includes(targetName));
    if (ws) {
      return {
        reply: `已切换到星域「${ws.name}」。`,
        actions: [
          {
            type: 'switch_workspace',
            risk: 'safe',
            summary: `切换到星域「${ws.name}」`,
            workspaceId: ws.id,
            workspaceName: ws.name,
          },
        ],
      };
    }
  }

  // 7. 新建分类盒
  const createBoxMatch = raw.match(/^(?:新建|创建|添加)(?:分类盒|盒子|收纳盒)[：:\s]*(.+)$/);
  if (createBoxMatch?.[1]) {
    const title = createBoxMatch[1].trim();
    return {
      reply: `已在当前星域新建分类盒「${title}」。`,
      actions: [{ type: 'create_box', risk: 'safe', summary: `新建分类盒「${title}」`, title }],
    };
  }

  // 8. 添加组件
  const addWidgetMatch = raw.match(/^(?:添加|加上|加一个|新增)(.+?)(?:组件|小组件|卡片)?$/);
  if (addWidgetMatch?.[1]) {
    const target = normalize(addWidgetMatch[1]);
    let widget = ctx.widgets.find((w) => normalize(w.name).includes(target));
    if (!widget) {
      for (const [keywords, pluginId] of WIDGET_ALIASES) {
        if (keywords.some((k) => target.includes(k))) {
          widget = ctx.widgets.find((w) => w.pluginId === pluginId);
          if (widget) break;
        }
      }
    }
    if (widget) {
      return {
        reply: `已将「${widget.name}」组装到当前星域。`,
        actions: [
          {
            type: 'add_widget',
            risk: 'safe',
            summary: `添加组件「${widget.name}」`,
            pluginId: widget.pluginId,
            title: widget.name,
            w: widget.defaultW,
            h: widget.defaultH,
          },
        ],
      };
    }
  }

  // 9. 移动项目到分类盒（高风险需确认）
  const moveMatch = raw.match(/^把(?:所有)?(.+?)(?:移到|移动到|放到|归类到)(.+)$/);
  if (moveMatch?.[1] && moveMatch?.[2]) {
    const itemQuery = moveMatch[1].trim();
    const boxQuery = normalize(moveMatch[2].replace(/(?:分类盒|盒子)$/, ''));
    const targetBox = ctx.boxes.find((b) => normalize(b.title).includes(boxQuery));
    if (targetBox) {
      let matchedItems: WorkbenchAgentContext['items'] = [];
      if (itemQuery === '文档') {
        matchedItems = ctx.items.filter((i) => i.category === 'doc');
      } else if (itemQuery === '软件' || itemQuery === '应用') {
        matchedItems = ctx.items.filter((i) => i.category === 'app');
      } else if (itemQuery === '文件夹') {
        matchedItems = ctx.items.filter((i) => i.category === 'folder');
      } else {
        matchedItems = findMatchingItems(itemQuery, ctx.items);
      }
      if (matchedItems.length > 0) {
        return {
          reply: `已找到 ${matchedItems.length} 个匹配项目，请确认是否移动到「${targetBox.title}」（支持 Ctrl+Z 撤销）。`,
          actions: [
            {
              type: 'move_items',
              risk: 'confirm',
              summary: `将 ${matchedItems.length} 个项目移动到「${targetBox.title}」`,
              paths: matchedItems.map((i) => i.path),
              names: matchedItems.map((i) => i.alias || i.name),
              targetBoxId: targetBox.id,
              targetBoxTitle: targetBox.title,
            },
          ],
        };
      }
    }
  }

  // 10. 固定到 Dock
  const pinMatch = raw.match(/^(?:把)?(.+?)(?:固定到\s*dock|固定到停靠栏|固定到快捷栏)$/i);
  if (pinMatch?.[1]) {
    const parts = pinMatch[1].split(/[和、,，]/).map((s) => s.trim()).filter(Boolean);
    const matched = parts.flatMap((p) => findMatchingItems(p, ctx.items).slice(0, 1));
    if (matched.length > 0) {
      const names = matched.map((m) => m.alias || m.name);
      return {
        reply: `已将 ${names.join('、')} 固定到星光 Dock 栏。`,
        actions: [
          {
            type: 'pin_dock',
            risk: 'safe',
            summary: `固定到 Dock：${names.join('、')}`,
            paths: matched.map((m) => m.path),
            names,
          },
        ],
      };
    }
  }

  // 11. 启动工作流或打开软件
  const openMatch = raw.match(/^(?:打开|启动|运行)(.+)$/);
  if (openMatch?.[1]) {
    const targetRaw = openMatch[1].trim();
    const wf = ctx.workflows.find((w) => normalize(w.name).includes(normalize(targetRaw)));
    if (wf) {
      return {
        reply: `正在为你启动工作流「${wf.name}」。`,
        actions: [
          {
            type: 'run_workflow',
            risk: 'safe',
            summary: `启动工作流「${wf.name}」`,
            workflowId: wf.id,
            workflowName: wf.name,
          },
        ],
      };
    }

    const parts = targetRaw.split(/[和、,，]/).map((s) => s.trim()).filter(Boolean);
    const matched = parts.flatMap((p) => findMatchingItems(p, ctx.items).slice(0, 1));
    if (matched.length > 0) {
      const names = matched.map((m) => m.alias || m.name);
      return {
        reply: `正在为你启动：${names.join('、')}。`,
        actions: [
          {
            type: 'launch_items',
            risk: 'safe',
            summary: `启动 ${names.join('、')}`,
            paths: matched.map((m) => m.path),
            names,
          },
        ],
      };
    }
  }

  return null;
}

export function parseLocalWorkbenchCommand(
  input: string,
  ctx: WorkbenchAgentContext,
): { reply: string; actions: WorkbenchAction[] } | null {
  const raw = input.trim();
  if (!raw) return null;

  const clauses = raw
    .split(/[，,]?\s*(?:然后|并且|同时|并|再)\s*|[;；]/)
    .map((s) => s.trim())
    .filter(Boolean);

  if (clauses.length > 1) {
    const combinedActions: WorkbenchAction[] = [];
    const replies: string[] = [];
    for (const clause of clauses) {
      const res = parseSingleLocalCommand(clause, ctx);
      if (res) {
        combinedActions.push(...res.actions);
        replies.push(res.reply);
      }
    }
    if (combinedActions.length > 0) {
      return {
        reply: replies.join('\n'),
        actions: combinedActions,
      };
    }
  }

  return parseSingleLocalCommand(raw, ctx);
}

export function buildAgentSystemPrompt(ctx: WorkbenchAgentContext): string {
  const wsList = ctx.workspaces.map((w) => `${w.name}(id:${w.id})`).join(', ');
  const boxList = ctx.boxes.map((b) => `${b.title}(id:${b.id})`).join(', ');
  const widgetList = ctx.widgets.map((w) => `${w.name}(id:${w.pluginId})`).join(', ');
  const wfList = ctx.workflows.map((w) => `${w.name}(id:${w.id})`).join(', ') || '无';
  const themeList = ctx.themes.map((t) => `${t.name}(id:${t.id})`).join(', ');
  const itemSample = ctx.items
    .slice(0, 40)
    .map((i) => `${i.alias || i.name}[${i.category}](${i.path})`)
    .join('; ');

  const pluginToolsList =
    (ctx.pluginTools ?? [])
      .map((t) => `- ${t.toolId} (${t.pluginName}, risk:${t.risk}): ${t.description} 参数:${t.paramsHint || '{}'}`)
      .join('\n') || '无';

  return [
    '你是星空工作台（Stellar Workbench）的智能操控副驾。除了回答问题，你还可以直接操作工作台与内置/外部插件。',
    `当前星域列表：${wsList}`,
    `当前分类盒：${boxList}`,
    `可用组件：${widgetList}`,
    `可用工作流：${wfList}`,
    `可用主题：${themeList}`,
    `桌面项目（部分）：${itemSample}`,
    `已注册插件能力：\n${pluginToolsList}`,
    '当用户要求执行工作台或插件操作时，先用简短中文回复，并在回复末尾附加一个 ```stellar-actions JSON 数组块，支持的 action type：',
    '- {"type":"launch_items","paths":["..."]}',
    '- {"type":"run_workflow","workflowId":"..."}',
    '- {"type":"pin_dock","paths":["..."]}',
    '- {"type":"switch_workspace","workspaceId":"..."}',
    '- {"type":"create_workspace","name":"..."}',
    '- {"type":"create_box","title":"..."}',
    '- {"type":"add_widget","pluginId":"..."}',
    '- {"type":"set_theme","themeId":"..."}',
    '- {"type":"toggle_native_icons"}',
    '- {"type":"hide_workbench"}',
    '- {"type":"move_items","paths":["..."],"targetBoxId":"..."}',
    '- {"type":"smart_organize"}',
    '- {"type":"invoke_plugin_tool","toolId":"...","args":{...}}',
    '如果只是普通聊天问答，不需要输出 stellar-actions 代码块。',
  ].join('\n');
}

export function parseAgentResponse(
  raw: string,
  ctx: WorkbenchAgentContext,
): { text: string; actions: WorkbenchAction[] } {
  const match = raw.match(/```stellar-actions\s*([\s\S]*?)```/i);
  const text = raw.replace(/```stellar-actions[\s\S]*?```/gi, '').trim();
  if (!match?.[1]) {
    return { text, actions: [] };
  }

  const actions: WorkbenchAction[] = [];
  try {
    const parsed = JSON.parse(match[1].trim()) as Array<Record<string, unknown>>;
    if (!Array.isArray(parsed)) return { text, actions };

    for (const item of parsed) {
      const type = String(item.type ?? '');
      if (type === 'smart_organize') {
        actions.push({ type: 'smart_organize', risk: 'confirm', summary: '一键智能整理桌面图标' });
      } else if (type === 'toggle_native_icons') {
        actions.push({ type: 'toggle_native_icons', risk: 'safe', summary: '切换原生桌面图标显示' });
      } else if (type === 'hide_workbench') {
        actions.push({ type: 'hide_workbench', risk: 'safe', summary: '隐藏工作台窗口' });
      } else if (type === 'create_workspace' && typeof item.name === 'string' && item.name.trim()) {
        const name = item.name.trim();
        actions.push({ type: 'create_workspace', risk: 'safe', summary: `新建星域「${name}」`, name });
      } else if (type === 'create_box' && typeof item.title === 'string' && item.title.trim()) {
        const title = item.title.trim();
        actions.push({ type: 'create_box', risk: 'safe', summary: `新建分类盒「${title}」`, title });
      } else if (type === 'switch_workspace') {
        const wsId = String(item.workspaceId ?? '');
        const ws = ctx.workspaces.find((w) => w.id === wsId || normalize(w.name) === normalize(wsId));
        if (ws) {
          actions.push({
            type: 'switch_workspace',
            risk: 'safe',
            summary: `切换到星域「${ws.name}」`,
            workspaceId: ws.id,
            workspaceName: ws.name,
          });
        }
      } else if (type === 'set_theme') {
        const tId = String(item.themeId ?? '');
        const theme = ctx.themes.find((t) => t.id === tId || normalize(t.name) === normalize(tId));
        if (theme) {
          actions.push({
            type: 'set_theme',
            risk: 'safe',
            summary: `切换主题为 ${theme.name}`,
            themeId: theme.id,
            themeName: theme.name,
          });
        }
      } else if (type === 'add_widget') {
        const pId = String(item.pluginId ?? '');
        const widget = ctx.widgets.find((w) => w.pluginId === pId || normalize(w.name) === normalize(pId));
        if (widget) {
          actions.push({
            type: 'add_widget',
            risk: 'safe',
            summary: `添加组件「${widget.name}」`,
            pluginId: widget.pluginId,
            title: widget.name,
            w: widget.defaultW,
            h: widget.defaultH,
          });
        }
      } else if (type === 'run_workflow') {
        const wfId = String(item.workflowId ?? '');
        const wf = ctx.workflows.find((w) => w.id === wfId || normalize(w.name) === normalize(wfId));
        if (wf) {
          actions.push({
            type: 'run_workflow',
            risk: 'safe',
            summary: `启动工作流「${wf.name}」`,
            workflowId: wf.id,
            workflowName: wf.name,
          });
        }
      } else if ((type === 'launch_items' || type === 'pin_dock') && Array.isArray(item.paths)) {
        const paths = item.paths.map(String).filter(Boolean);
        if (paths.length > 0) {
          const names = paths.map((p) => ctx.items.find((i) => i.path === p)?.name || p);
          actions.push({
            type,
            risk: 'safe',
            summary: `${type === 'launch_items' ? '启动' : '固定到 Dock'}：${names.join('、')}`,
            paths,
            names,
          });
        }
      } else if (type === 'move_items' && Array.isArray(item.paths)) {
        const paths = item.paths.map(String).filter(Boolean);
        const boxId = String(item.targetBoxId ?? '');
        const box = ctx.boxes.find((b) => b.id === boxId || normalize(b.title) === normalize(boxId));
        if (paths.length > 0 && box) {
          const names = paths.map((p) => ctx.items.find((i) => i.path === p)?.name || p);
          actions.push({
            type: 'move_items',
            risk: 'confirm',
            summary: `将 ${paths.length} 个项目移动到「${box.title}」`,
            paths,
            names,
            targetBoxId: box.id,
            targetBoxTitle: box.title,
          });
        }
      } else if (type === 'invoke_plugin_tool' && typeof item.toolId === 'string') {
        const toolId = item.toolId.trim();
        const spec = (ctx.pluginTools ?? []).find((t) => t.toolId === toolId);
        const args =
          item.args && typeof item.args === 'object' && !Array.isArray(item.args)
            ? (item.args as Record<string, unknown>)
            : {};
        actions.push({
          type: 'invoke_plugin_tool',
          risk: spec?.risk === 'safe' ? 'safe' : 'confirm',
          summary: spec?.description || `调用插件能力 ${toolId}`,
          toolId,
          pluginId: spec?.pluginId || toolId.split('.').slice(0, -1).join('.'),
          pluginName: spec?.pluginName || '插件组件',
          args,
        });
      }
    }
  } catch {
    // Ignore malformed JSON blocks from LLM
  }

  return { text, actions };
}
