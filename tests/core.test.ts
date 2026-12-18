import test from 'node:test';
import assert from 'node:assert/strict';
import { extractSearchInitials } from '../src/core/search/pinyin.ts';
import { filterDesktopItems } from '../src/core/search/fuzzySearch.ts';
import {
  applyAutoRouteToInbox,
  computeDockItems,
  deleteWidgetSafely,
  deleteWorkspaceSafely,
  hideItemsInWorkbench,
  matchAutoRouteRule,
  mergeDesktopAndExternal,
  moveItemsToBox,
  moveWorkspacePage,
  reconcileWorkspaceState,
  renameWorkspacePage,
  reorderItemInBox,
  sortItemsInBox,
  unhideItemInWorkbench,
} from '../src/core/workspace/reconciler.ts';
import { UndoStack } from '../src/core/workspace/undoHistory.ts';
import { cleanDisplayName } from '../src/core/workspace/nameCleaner.ts';
import {
  clampWidgetBounds,
  findNextOpenSlot,
  moveWidgetToCell,
  resizeWidgetSpan,
} from '../src/core/canvas/layoutMath.ts';
import { computeThemeCssVars } from '../src/core/theme/themes.ts';
import { createStellarSDK } from '../src/core/plugin-host/sdk.ts';
import { BUILTIN_WIDGET_CATALOG } from '../src/core/plugin-host/registry.ts';
import {
  evaluateMathOrBase,
  matchSystemCommands,
  parseWebSearchQuery,
} from '../src/core/search/superCommand.ts';
import { parseAiCategorizePlan } from '../src/core/ai/aiClient.ts';
import type {
  AutoRouteRule,
  DesktopItem,
  WorkbenchConfig,
  WorkspacesData,
} from '../src/core/plugin-host/types.ts';

function makeItem(overrides: Partial<DesktopItem> & { path: string; name: string }): DesktopItem {
  return {
    extension: '',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1000,
    ...overrides,
  };
}

function makeWorkspaces(): WorkspacesData {
  return {
    schemaVersion: 1,
    activeWorkspaceId: 'ws-main',
    itemAliases: {},
    externalEntries: [],
    seenPaths: [],
    workspaces: [
      {
        id: 'ws-main',
        name: '主星域',
        widgets: [
          {
            id: 'box-inbox',
            pluginId: 'com.stellar.icon-box',
            title: '星尘收件箱',
            col: 1,
            row: 1,
            w: 4,
            h: 6,
            isInbox: true,
            itemPaths: [],
          },
          {
            id: 'box-apps',
            pluginId: 'com.stellar.icon-box',
            title: '常用软件',
            col: 5,
            row: 1,
            w: 4,
            h: 6,
            isInbox: false,
            itemPaths: [],
          },
          {
            id: 'box-docs',
            pluginId: 'com.stellar.icon-box',
            title: '文档资料',
            col: 9,
            row: 1,
            w: 4,
            h: 6,
            isInbox: false,
            itemPaths: [],
          },
        ],
      },
    ],
  };
}

function makeConfig(autoRouteEnabled = true): WorkbenchConfig {
  return {
    schemaVersion: 1,
    hotkeyEnabled: true,
    hotkey: 'Alt+Space',
    floatingBallEnabled: true,
    autoStart: false,
    restoreNativeIconsOnExit: true,
    autoRouteEnabled,
    autoRouteRules: [
      {
        id: 'r-docs',
        name: '文档',
        enabled: true,
        extensions: ['md', 'pdf'],
        targetBoxId: 'box-docs',
      },
      {
        id: 'r-dir',
        name: '目录',
        enabled: true,
        onlyDir: true,
        targetBoxId: 'box-docs',
      },
    ],
  };
}

test('extractSearchInitials handles Chinese, English, and mixed text', () => {
  assert.equal(extractSearchInitials('项目规划.md'), 'xmgh');
  assert.equal(extractSearchInitials('星空工作台'), 'xkgzt');
  assert.equal(extractSearchInitials('Visual Studio Code'), 'vsc');
  assert.equal(extractSearchInitials('微信WeChat'), 'wxwc');
});

test('filterDesktopItems matches pinyin initials and prioritizes alias/exact match', () => {
  const items: DesktopItem[] = [
    makeItem({ path: 'C:\\Desktop\\项目规划.md', name: '项目规划.md', extension: 'md' }),
    makeItem({ path: 'C:\\Desktop\\Visual Studio Code.lnk', name: 'Visual Studio Code', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\微信.lnk', name: '微信', extension: 'lnk', alias: '工作微信' }),
  ];

  const xmgh = filterDesktopItems(items, 'xmgh');
  assert.equal(xmgh.length, 1);
  assert.equal(xmgh[0].name, '项目规划.md');

  const vsc = filterDesktopItems(items, 'vsc');
  assert.equal(vsc.length, 1);
  assert.equal(vsc[0].name, 'Visual Studio Code');

  const gzwx = filterDesktopItems(items, 'gzwx');
  assert.equal(gzwx.length, 1);
  assert.equal(gzwx[0].name, '微信');
});

test('matchAutoRouteRule evaluates extensions, keyword, onlyDir, and validBoxIds', () => {
  const valid = new Set(['box-apps', 'box-docs']);
  const rules: AutoRouteRule[] = [
    { id: 'r1', name: 'disabled', enabled: false, extensions: ['lnk'], targetBoxId: 'box-apps' },
    { id: 'r2', name: 'missing-box', enabled: true, extensions: ['lnk'], targetBoxId: 'box-missing' },
    { id: 'r3', name: 'docs', enabled: true, extensions: ['md', 'pdf'], targetBoxId: 'box-docs' },
    { id: 'r4', name: 'dirs', enabled: true, onlyDir: true, targetBoxId: 'box-docs' },
    { id: 'r5', name: 'kw', enabled: true, keyword: 'code', targetBoxId: 'box-apps' },
  ];

  assert.equal(
    matchAutoRouteRule(makeItem({ path: 'a.md', name: 'a.md', extension: 'md' }), rules, valid),
    'box-docs',
  );
  assert.equal(
    matchAutoRouteRule(makeItem({ path: 'dir', name: '项目文件夹', isDir: true }), rules, valid),
    'box-docs',
  );
  assert.equal(
    matchAutoRouteRule(makeItem({ path: 'vsc.lnk', name: 'VS Code', extension: 'lnk' }), rules, valid),
    'box-apps',
  );
  assert.equal(
    matchAutoRouteRule(makeItem({ path: 'other.lnk', name: 'Other', extension: 'lnk' }), rules, valid),
    null,
  );
});

test('reconcileWorkspaceState prunes deleted items, auto-routes new ones, and keeps external refs', () => {
  const ws = makeWorkspaces();
  ws.workspaces[0].widgets[1].itemPaths = ['C:\\Desktop\\DeletedApp.lnk', 'https://github.com'];
  ws.externalEntries = [
    makeItem({ path: 'https://github.com', name: 'GitHub', extension: 'url', source: 'external_ref' }),
  ];

  const scanned = [
    makeItem({ path: 'C:\\Desktop\\Notes.md', name: 'Notes.md', extension: 'md' }),
    makeItem({ path: 'C:\\Desktop\\App.lnk', name: 'App', extension: 'lnk' }),
  ];

  const merged = mergeDesktopAndExternal(scanned, ws.externalEntries, ws.itemAliases);
  const res = reconcileWorkspaceState(ws, merged, makeConfig(true));

  assert.equal(res.prunedCount, 1);
  assert.equal(res.autoRoutedCount, 1);
  assert.deepEqual(res.newInboxPaths, ['C:\\Desktop\\App.lnk']);
  assert.deepEqual(res.data.workspaces[0].widgets[1].itemPaths, ['https://github.com']);
  assert.deepEqual(res.data.workspaces[0].widgets[2].itemPaths, ['C:\\Desktop\\Notes.md']);
});

test('applyAutoRouteToInbox and deleteWidgetSafely preserve inbox safety', () => {
  const ws = makeWorkspaces();
  const items = [
    makeItem({ path: 'C:\\Desktop\\Spec.pdf', name: 'Spec.pdf', extension: 'pdf' }),
    makeItem({ path: 'C:\\Desktop\\Folder', name: 'Folder', isDir: true }),
  ];

  const organized = applyAutoRouteToInbox(ws, items, makeConfig(true).autoRouteRules);
  assert.equal(organized.movedCount, 2);
  assert.equal(organized.data.workspaces[0].widgets[2].itemPaths.length, 2);

  // Deleting inbox is refused
  const afterInboxDel = deleteWidgetSafely(organized.data, 'ws-main', 'box-inbox');
  assert.equal(afterInboxDel.workspaces[0].widgets.length, 3);

  // Deleting category box removes only the box, returning items to inbox naturally
  const afterBoxDel = deleteWidgetSafely(organized.data, 'ws-main', 'box-docs');
  assert.equal(afterBoxDel.workspaces[0].widgets.length, 2);
});

test('layoutMath clamps bounds, moves, and resizes widgets within 12 columns', () => {
  const ws = makeWorkspaces();
  const widgets = ws.workspaces[0].widgets;

  const clamped = clampWidgetBounds({
    id: 'box-test',
    pluginId: 'com.stellar.icon-box',
    title: 'Test',
    col: 11,
    row: 0,
    w: 4,
    h: 1,
    itemPaths: [],
  });
  assert.equal(clamped.w, 4);
  assert.equal(clamped.h, 2);
  assert.equal(clamped.col, 9);
  assert.equal(clamped.row, 1);

  const moved = moveWidgetToCell(widgets, 'box-apps', 12, 3);
  const movedApps = moved.find((w) => w.id === 'box-apps')!;
  assert.equal(movedApps.col, 9);
  assert.equal(movedApps.row, 3);

  const resized = resizeWidgetSpan(widgets, 'box-inbox', 8, 8);
  const resizedInbox = resized.find((w) => w.id === 'box-inbox')!;
  assert.equal(resizedInbox.w, 8);
  assert.equal(resizedInbox.h, 8);
});

function wrapDeepProxy<T extends object>(obj: T): T {
  return new Proxy(obj, {
    get(target, prop, receiver) {
      const val = Reflect.get(target, prop, receiver);
      if (val && typeof val === 'object') {
        return wrapDeepProxy(val);
      }
      return val;
    },
  });
}

test('reconciler works safely on Vue-style Proxy objects and multi-keyword OR rules', () => {
  const wsProxy = wrapDeepProxy(makeWorkspaces());
  const cfg = makeConfig(true);
  cfg.autoRouteRules.unshift({
    id: 'r-games',
    name: '游戏',
    enabled: true,
    keyword: 'steam|epic|wegame',
    targetBoxId: 'box-apps',
  });

  const items = [
    makeItem({ path: 'C:\\Desktop\\Steam.lnk', name: 'Steam', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\Notes.md', name: 'Notes.md', extension: 'md' }),
  ];

  // Must NOT throw DataCloneError on Proxy objects
  const rec = reconcileWorkspaceState(wsProxy, items, cfg);
  assert.equal(rec.autoRoutedCount, 2);
  assert.deepEqual(rec.data.workspaces[0].widgets[1].itemPaths, ['C:\\Desktop\\Steam.lnk']);
  assert.deepEqual(rec.data.workspaces[0].widgets[2].itemPaths, ['C:\\Desktop\\Notes.md']);

  const organized = applyAutoRouteToInbox(wrapDeepProxy(makeWorkspaces()), items, cfg.autoRouteRules);
  assert.equal(organized.movedCount, 2);

  const deleted = deleteWidgetSafely(wrapDeepProxy(organized.data), 'ws-main', 'box-apps');
  assert.equal(deleted.workspaces[0].widgets.length, 2);
});

test('cleanDisplayName, moveItemsToBox, reorderItemInBox, and computeDockItems work cleanly', () => {
  assert.equal(cleanDisplayName('Plain Craft Launcher 2.exe - 快捷方式.lnk'), 'Plain Craft Launcher 2');
  assert.equal(cleanDisplayName('AutoCAD 2020 - 简体中文 (Simplified Chinese).lnk'), 'AutoCAD 2020');

  const ws = wrapDeepProxy(makeWorkspaces());
  const moved = moveItemsToBox(ws, ['a.lnk', 'b.lnk', 'c.lnk'], 'box-apps');
  assert.deepEqual(moved.workspaces[0].widgets[1].itemPaths, ['a.lnk', 'b.lnk', 'c.lnk']);

  const reordered = reorderItemInBox(moved, 'box-apps', 'c.lnk', 'a.lnk');
  assert.deepEqual(reordered.workspaces[0].widgets[1].itemPaths, ['c.lnk', 'a.lnk', 'b.lnk']);

  const items = [
    makeItem({ path: 'p1', name: 'App1' }),
    makeItem({ path: 'p2', name: 'Steam' }),
    makeItem({ path: 'p3', name: '微信' }),
  ];
  const dock = computeDockItems(items, ['p1'], { p2: 5 }, 3);
  assert.deepEqual(
    dock.map((i) => i.path),
    ['p1', 'p2', 'p3'],
  );
});

test('hide/unhide items and workspace rename/move/safe-delete work cleanly', () => {
  const ws = wrapDeepProxy(makeWorkspaces());
  ws.workspaces.push({ id: 'ws-home', name: '星穹首页', widgets: [] });
  ws.workspaces.push({ id: 'ws-extra', name: '临时星域', widgets: [] });

  // Hide and unhide
  const hidden = hideItemsInWorkbench(ws, ['a.lnk']);
  assert.deepEqual(hidden.hiddenPaths, ['a.lnk']);
  const filtered = mergeDesktopAndExternal(
    [makeItem({ path: 'a.lnk', name: 'A' }), makeItem({ path: 'b.lnk', name: 'B' })],
    [],
    {},
    hidden.hiddenPaths,
  );
  assert.deepEqual(
    filtered.map((i) => i.path),
    ['b.lnk'],
  );
  const unhidden = unhideItemInWorkbench(hidden, 'a.lnk');
  assert.deepEqual(unhidden.hiddenPaths, []);

  // Rename and move workspace
  const renamed = renameWorkspacePage(unhidden, 'ws-extra', '自定义星域');
  assert.equal(renamed.workspaces.find((w) => w.id === 'ws-extra')?.name, '自定义星域');
  const moved = moveWorkspacePage(renamed, 'ws-extra', -1);
  assert.equal(moved.workspaces[1].id, 'ws-extra');

  // Protect ws-home from deletion, allow deleting ws-extra
  const homeProtected = deleteWorkspaceSafely(moved, 'ws-home');
  assert.equal(homeProtected.workspaces.length, 3);
  const afterDel = deleteWorkspaceSafely(moved, 'ws-extra');
  assert.equal(afterDel.workspaces.length, 2);
});

test('layoutMath resolves collisions by pushing overlapping widgets downward and finds open slots', () => {
  const ws = makeWorkspaces();
  const widgets = ws.workspaces[0].widgets;

  // Move box-inbox (1,1,4,6) on top of box-apps (5,1,4,6)
  const moved = moveWidgetToCell(widgets, 'box-inbox', 5, 1);
  const movedInbox = moved.find((w) => w.id === 'box-inbox')!;
  const pushedApps = moved.find((w) => w.id === 'box-apps')!;
  assert.equal(movedInbox.col, 5);
  assert.equal(movedInbox.row, 1);
  assert.equal(pushedApps.row, 7);

  // First open slot when row 1 cols 1..12 are occupied should be row 7
  const slot = findNextOpenSlot(widgets, 4, 4);
  assert.equal(slot.col, 1);
  assert.equal(slot.row, 7);
});

test('computeThemeCssVars and StellarSDK permission gating work properly', async () => {
  const vars = computeThemeCssVars({
    themeId: 'aurora-cyan',
    glassOpacity: 60,
    glassBlur: 24,
    iconSize: 'large',
  });
  assert.equal(vars['--sw-blur'], '24px');
  assert.equal(vars['--sw-icon-px'], '60px');
  assert.ok(vars['--sw-surface'].includes('0.60'));
  assert.ok(BUILTIN_WIDGET_CATALOG.length >= 5);

  const sdk = createStellarSDK('com.example.test', ['storage:local'], {
    storageGet: async () => ({ ok: true }),
    storageSet: async () => {},
  });
  const stored = await sdk.storage.get<{ ok: boolean }>('k');
  assert.equal(stored?.ok, true);
  await assert.rejects(() => sdk.launchItem('C:\\Windows\\notepad.exe'), /lacks required permission/);
});

test('superCommand evaluates math/radix safely, parses web search, and parses AI JSON plan', () => {
  const math = evaluateMathOrBase('128 * 2 + (16 / 4)');
  assert.equal(math?.value, 260);
  assert.equal(math?.hex, '0x104');

  const hex = evaluateMathOrBase('0xFF');
  assert.equal(hex?.value, 255);
  assert.equal(hex?.bin, '0b11111111');

  assert.equal(evaluateMathOrBase('not math'), null);

  const web = parseWebSearchQuery('gh tauri');
  assert.equal(web?.engine, 'GitHub 搜索');
  assert.ok(web?.url.includes('tauri'));

  const cmds = matchSystemCommands('>锁屏');
  assert.equal(cmds.length, 1);
  assert.equal(cmds[0].id, 'lock_screen');

  const plan = parseAiCategorizePlan('```json\n[{"boxId":"box-coding","itemPaths":["a.lnk"]}]\n```');
  assert.equal(plan.length, 1);
  assert.equal(plan[0].boxId, 'box-coding');
});

test('UndoStack and sortItemsInBox work reliably', () => {
  const ws = makeWorkspaces();
  const stack = new UndoStack(5);
  stack.push('移动图标', ws);
  assert.equal(stack.canUndo(), true);

  const items = [
    makeItem({ path: 'a.lnk', name: 'Alpha', modifiedMs: 100 }),
    makeItem({ path: 'b.lnk', name: 'Beta', modifiedMs: 300 }),
  ];
  const lookup = new Map(items.map((i) => [i.path, i]));
  const withItems = moveItemsToBox(ws, ['a.lnk', 'b.lnk'], 'box-apps');
  const sortedByFreq = sortItemsInBox(withItems, 'box-apps', 'freq', lookup, { 'b.lnk': 9, 'a.lnk': 1 });
  assert.deepEqual(sortedByFreq.workspaces[0].widgets[1].itemPaths, ['b.lnk', 'a.lnk']);

  const undone = stack.pop();
  assert.equal(undone?.label, '移动图标');
  assert.equal(undone?.snapshot.workspaces[0].widgets[1].itemPaths.length, 0);
});


import {
  buildAgentSystemPrompt,
  parseAgentResponse,
  parseLocalWorkbenchCommand,
  type WorkbenchAgentContext,
} from '../src/core/ai/workbenchAgent.ts';

function makeAgentCtx(): WorkbenchAgentContext {
  return {
    activeWorkspaceId: 'ws-main',
    workspaces: [
      { id: 'ws-main', name: '主星域' },
      { id: 'ws-dev', name: '开发星域' },
    ],
    boxes: [
      { id: 'box-inbox', title: '星尘收件箱' },
      { id: 'box-apps', title: '常用软件' },
      { id: 'box-docs', title: '文档资料' },
    ],
    items: [
      { path: 'C:\\Desktop\\WeChat.lnk', name: '微信', category: 'app' },
      { path: 'C:\\Desktop\\Notes.md', name: 'Notes.md', category: 'doc' },
    ],
    workflows: [{ id: 'wf-work', name: '办公模式' }],
    widgets: [
      { pluginId: 'com.stellar.pomodoro', name: '番茄钟', defaultW: 3, defaultH: 3 },
      { pluginId: 'com.stellar.window-ctrl', name: '多窗口分屏与置顶', defaultW: 5, defaultH: 4 },
    ],
    themes: [
      { id: 'starlight-mist', name: '星雾深空' },
      { id: 'aurora-cyan', name: '极光青' },
    ],
  };
}

test('parseLocalWorkbenchCommand parses offline safe and confirm actions', () => {
  const ctx = makeAgentCtx();

  const openRes = parseLocalWorkbenchCommand('打开 微信', ctx);
  assert.ok(openRes);
  assert.equal(openRes.actions[0].type, 'launch_items');
  assert.equal(openRes.actions[0].risk, 'safe');

  const addRes = parseLocalWorkbenchCommand('添加番茄钟', ctx);
  assert.ok(addRes);
  assert.equal(addRes.actions[0].type, 'add_widget');
  assert.equal(addRes.actions[0].risk, 'safe');

  const moveRes = parseLocalWorkbenchCommand('把文档移到 文档资料', ctx);
  assert.ok(moveRes);
  assert.equal(moveRes.actions[0].type, 'move_items');
  assert.equal(moveRes.actions[0].risk, 'confirm');

  const orgRes = parseLocalWorkbenchCommand('一键整理桌面', ctx);
  assert.ok(orgRes);
  assert.equal(orgRes.actions[0].type, 'smart_organize');
  assert.equal(orgRes.actions[0].risk, 'confirm');
});

test('parseAgentResponse extracts stellar-actions JSON and enforces risk levels', () => {
  const ctx = makeAgentCtx();
  const prompt = buildAgentSystemPrompt(ctx);
  assert.ok(prompt.includes('stellar-actions'));

  const raw =
    '好的，已为你切换主题并准备整理桌面。\n```stellar-actions\n[{"type":"set_theme","themeId":"aurora-cyan"},{"type":"smart_organize"}]\n```';
  const parsed = parseAgentResponse(raw, ctx);
  assert.equal(parsed.text, '好的，已为你切换主题并准备整理桌面。');
  assert.equal(parsed.actions.length, 2);
  assert.equal(parsed.actions[0].risk, 'safe');
  assert.equal(parsed.actions[1].risk, 'confirm');
});


import { pluginActionBus } from '../src/core/plugin-host/actionBus.ts';

test('pluginActionBus registers, invokes, and unregisters plugin tools', async () => {
  const unsub = pluginActionBus.register({
    toolId: 'com.test.demo.ping',
    pluginId: 'com.test.demo',
    pluginName: 'Demo Plugin',
    description: 'Ping test',
    risk: 'safe',
    execute: async (args) => `pong:${String(args.msg ?? '')}`,
  });

  assert.ok(pluginActionBus.getTool('com.test.demo.ping'));
  const res = await pluginActionBus.invoke('com.test.demo.ping', { msg: 'hello' });
  assert.equal(res, 'pong:hello');

  unsub();
  assert.equal(pluginActionBus.getTool('com.test.demo.ping'), undefined);
});

test('parseLocalWorkbenchCommand and parseAgentResponse support 5 built-in plugins & external risk', () => {
  const ctx = makeAgentCtx();
  ctx.pluginTools = [
    {
      toolId: 'notes.add_todo',
      pluginId: 'com.stellar.sticky-notes',
      pluginName: '便签与待办',
      description: '添加待办',
      risk: 'safe',
    },
    {
      toolId: 'port.kill',
      pluginId: 'com.stellar.port-process',
      pluginName: '端口与串口透视',
      description: '结束端口进程',
      risk: 'confirm',
    },
  ];

  const todoRes = parseLocalWorkbenchCommand('记一条待办：明天交周报', ctx);
  assert.ok(todoRes);
  assert.equal(todoRes.actions[0].type, 'invoke_plugin_tool');
  assert.equal(todoRes.actions[0].risk, 'safe');

  const calRes = parseLocalWorkbenchCommand('明天加一个日程：项目评审', ctx);
  assert.ok(calRes);
  assert.equal(calRes.actions[0].type, 'invoke_plugin_tool');

  const pomoRes = parseLocalWorkbenchCommand('开启25分钟番茄钟', ctx);
  assert.ok(pomoRes);
  assert.equal(pomoRes.actions[0].type, 'invoke_plugin_tool');

  const winRes = parseLocalWorkbenchCommand('把微信置顶', ctx);
  assert.ok(winRes);
  assert.equal(winRes.actions[0].type, 'invoke_plugin_tool');

  const portKillRes = parseLocalWorkbenchCommand('杀掉占用3000端口的进程', ctx);
  assert.ok(portKillRes);
  assert.equal(portKillRes.actions[0].risk, 'confirm');

  const extParsed = parseAgentResponse(
    '执行外部插件：\n```stellar-actions\n[{"type":"invoke_plugin_tool","toolId":"com.ext.unknown.do","args":{}}]\n```',
    ctx,
  );
  assert.equal(extParsed.actions.length, 1);
  assert.equal(extParsed.actions[0].risk, 'confirm');
});


test('parseLocalWorkbenchCommand supports clipboard, script, recent files, focus mode, and chaining', () => {
  const ctx = makeAgentCtx();

  const clipRes = parseLocalWorkbenchCommand('搜索剪贴板 token', ctx);
  assert.ok(clipRes);
  assert.equal(clipRes.actions[0].type, 'invoke_plugin_tool');
  assert.equal((clipRes.actions[0] as { toolId: string }).toolId, 'clipboard.search');
  assert.equal(clipRes.actions[0].risk, 'safe');

  const scriptRes = parseLocalWorkbenchCommand('运行脚本 刷新 DNS', ctx);
  assert.ok(scriptRes);
  assert.equal((scriptRes.actions[0] as { toolId: string }).toolId, 'script.run');
  assert.equal(scriptRes.actions[0].risk, 'confirm');

  const recentRes = parseLocalWorkbenchCommand('今天改了什么文件', ctx);
  assert.ok(recentRes);
  assert.equal((recentRes.actions[0] as { toolId: string }).toolId, 'recent.search');

  const focusRes = parseLocalWorkbenchCommand('进入专注模式', ctx);
  assert.ok(focusRes);
  assert.equal(focusRes.actions.length, 2);

  const chainRes = parseLocalWorkbenchCommand(
    '切换到开发星域，然后开启25分钟番茄钟，同时隐藏桌面图标',
    ctx,
  );
  assert.ok(chainRes);
  assert.equal(chainRes.actions.length, 3);
  assert.equal(chainRes.actions[0].type, 'switch_workspace');
  assert.equal(chainRes.actions[1].type, 'invoke_plugin_tool');
  assert.equal(chainRes.actions[2].type, 'toggle_native_icons');
});


import { applyLayoutPreset } from '../src/core/canvas/layoutMath.ts';
import { WORKSPACE_GRADIENTS } from '../src/core/theme/themes.ts';

test('applyLayoutPreset arranges widgets cleanly for hero-left, three-col, and compact-grid', () => {
  const ws = makeWorkspaces().workspaces[0].widgets;
  assert.equal(WORKSPACE_GRADIENTS.length, 9);

  const hero = applyLayoutPreset(ws, 'hero-left');
  assert.equal(hero[0].col, 1);
  assert.equal(hero[0].w, 6);
  assert.equal(hero[1].col, 7);

  const three = applyLayoutPreset(ws, 'three-col');
  assert.equal(three[0].col, 1);
  assert.equal(three[1].col, 5);
  assert.equal(three[2].col, 9);

  const compact = applyLayoutPreset(ws, 'compact-grid');
  assert.equal(compact[0].w, 3);
  assert.equal(compact[1].col, 4);
});


import { buildPresetState, IDENTITY_PRESETS } from '../src/core/workspace/presets.ts';

test('buildPresetState categorizes Chinese & international apps across all 4 identity presets', () => {
  assert.equal(IDENTITY_PRESETS.length, 4);
  const items = [
    makeItem({ path: 'C:\\Desktop\\微信.lnk', name: '微信', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\WPS Office.lnk', name: 'WPS Office', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\VS Code.lnk', name: 'VS Code', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\Photoshop.lnk', name: 'Photoshop', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\剪映专业版.lnk', name: '剪映专业版', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\Steam.lnk', name: 'Steam', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\原神.lnk', name: '原神', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\项目资料', name: '项目资料', extension: '', isDir: true }),
    makeItem({ path: 'C:\\Desktop\\未知小工具.lnk', name: '未知小工具', extension: 'lnk' }),
    makeItem({ path: 'C:\\Desktop\\某个安装包.exe', name: '某个安装包.exe', extension: 'exe' }),
    makeItem({ path: 'C:\\Desktop\\参考图.png', name: '参考图.png', extension: 'png' }),
    makeItem({ path: 'C:\\Desktop\\归档.zip', name: '归档.zip', extension: 'zip' }),
  ];

  const office = buildPresetState('office', items, makeWorkspaces(), makeConfig(true));
  assert.ok(office.organizedCount >= 3);
  assert.ok(office.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-comm')?.itemPaths.includes('C:\\Desktop\\微信.lnk'));
  const inbox = office.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-inbox');
  assert.ok(!inbox?.itemPaths.includes('C:\\Desktop\\Steam.lnk'));
  assert.ok(!inbox?.itemPaths.includes('C:\\Desktop\\微信.lnk'));

  const dev = buildPresetState('developer', items, makeWorkspaces(), makeConfig(true));
  assert.ok(dev.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-coding')?.itemPaths.includes('C:\\Desktop\\VS Code.lnk'));

  const creator = buildPresetState('creator', items, makeWorkspaces(), makeConfig(true));
  assert.ok(creator.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-media')?.itemPaths.includes('C:\\Desktop\\Photoshop.lnk'));
  assert.ok(creator.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-media')?.itemPaths.includes('C:\\Desktop\\剪映专业版.lnk'));

  const gamer = buildPresetState('gamer', items, makeWorkspaces(), makeConfig(true));
  const gamesBox = gamer.workspacesData.workspaces[0].widgets.find((w) => w.id === 'box-games');
  assert.ok(gamesBox?.itemPaths.includes('C:\\Desktop\\Steam.lnk'));
  assert.ok(gamesBox?.itemPaths.includes('C:\\Desktop\\原神.lnk'));
});


import { moveWidgetToWorkspace } from '../src/core/workspace/reconciler.ts';

test('moveWidgetToWorkspace migrates regular box with all items and refuses inbox or same-ws', () => {
  const data = makeWorkspaces();
  data.workspaces.push({ id: 'ws-second', name: '第二星域', widgets: [] });
  data.workspaces[0].widgets[1].itemPaths = ['C:\\Desktop\\A.lnk', 'C:\\Desktop\\B.lnk'];

  const sameRes = moveWidgetToWorkspace(data, 'ws-main', 'box-apps', 'ws-main');
  assert.equal(sameRes.moved, false);

  const inboxRes = moveWidgetToWorkspace(data, 'ws-main', 'box-inbox', 'ws-second');
  assert.equal(inboxRes.moved, false);

  const okRes = moveWidgetToWorkspace(data, 'ws-main', 'box-apps', 'ws-second');
  assert.equal(okRes.moved, true);
  assert.equal(okRes.data.workspaces[0].widgets.some((w) => w.id === 'box-apps'), false);
  const movedBox = okRes.data.workspaces[1].widgets.find((w) => w.id === 'box-apps');
  assert.ok(movedBox);
  assert.deepEqual(movedBox.itemPaths, ['C:\\Desktop\\A.lnk', 'C:\\Desktop\\B.lnk']);
});

import {
  enrichAutoRouteRulesWithBuiltins,
  SHARED_CROSS_DOMAIN_RULES,
} from '../src/core/workspace/presets.ts';

test('matchAutoRouteRule matches .url protocol and .lnk targetPath', () => {
  const validBoxes = new Set(['box-games', 'box-coding', 'box-media']);
  const steamGame: DesktopItem = {
    path: 'C:\\Desktop\\Hollow Knight.url',
    name: 'Hollow Knight',
    extension: 'url',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1,
    targetPath: 'steam://rungameid/367520',
  };
  assert.equal(matchAutoRouteRule(steamGame, SHARED_CROSS_DOMAIN_RULES, validBoxes), 'box-games');

  const jetbrainsLauncher: DesktopItem = {
    path: 'C:\\Desktop\\Launcher.lnk',
    name: 'Launcher',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1,
    targetPath: 'C:\\Program Files\\JetBrains\\Toolbox\\bin\\jetbrains-toolbox.exe',
  };
  assert.equal(
    matchAutoRouteRule(jetbrainsLauncher, SHARED_CROSS_DOMAIN_RULES, validBoxes),
    'box-coding',
  );
});

test('enrichAutoRouteRulesWithBuiltins merges new keywords without losing custom ones', () => {
  const legacyRules = [
    {
      id: 'rule-games',
      name: '游戏',
      enabled: true,
      keyword: 'steam|my_custom_game',
      targetBoxId: 'box-games',
    },
  ];
  const enriched = enrichAutoRouteRulesWithBuiltins(legacyRules);
  assert.equal(enriched[0].targetBoxId, 'box-games');
  assert.ok(enriched[0].keyword?.includes('my_custom_game'));
  assert.ok(enriched[0].keyword?.includes('steam://'));
  assert.ok(enriched[0].keyword?.includes('hoyoverse'));
});

import { compareSemver } from '../src/core/update/versionCheck.ts';

test('compareSemver compares versions accurately across prefixes and prerelease tags', () => {
  assert.equal(compareSemver('1.1.4', 'v1.2.0'), -1);
  assert.equal(compareSemver('1.2.0', '1.2.0'), 0);
  assert.equal(compareSemver('v1.2.1', 'v1.2.0'), 1);
  assert.equal(compareSemver('1.2.0-beta.1', 'v1.2.0'), 0);
});

test('computeThemeCssVars outputs transparent zero shadow when cardShadow/dockShadow is 0', () => {
  const zero = computeThemeCssVars({
    themeId: 'midnight-obsidian',
    glassOpacity: 48,
    glassBlur: 18,
    iconSize: 'standard',
    wallpaperDim: 0,
    cardRadius: 18,
    cardShadow: 0,
    dockShadow: 0,
    fontScale: 'standard',
  });
  assert.equal(zero['--sw-shadow'], '0 0 0 transparent');
  assert.equal(zero['--sw-dock-shadow'], '0 0 0 transparent');

  const mid = computeThemeCssVars({
    themeId: 'midnight-obsidian',
    glassOpacity: 48,
    glassBlur: 18,
    iconSize: 'standard',
    wallpaperDim: 0,
    cardRadius: 18,
    cardShadow: 50,
    dockShadow: 60,
    fontScale: 'standard',
  });
  assert.ok(mid['--sw-shadow'] && mid['--sw-shadow'] !== '0 0 0 transparent');
  assert.ok(mid['--sw-dock-shadow'] && mid['--sw-dock-shadow'] !== '0 0 0 transparent');
  assert.equal(mid['--sw-input-bg'], 'rgba(8, 12, 24, 0.55)');

  const light = computeThemeCssVars({
    themeId: 'frost-light',
    glassOpacity: 48,
    glassBlur: 18,
    iconSize: 'standard',
    wallpaperDim: 0,
    cardRadius: 18,
    fontScale: 'standard',
  });
  assert.equal(light['--sw-input-bg'], 'rgba(255, 255, 255, 0.72)');
  assert.equal(light['--sw-panel-inset'], 'rgba(15, 23, 42, 0.055)');
  assert.equal(light['--sw-menu-bg'], 'rgba(255, 255, 255, 0.98)');
  assert.equal(light['--sw-menu-text'], '#0f172a');
  assert.equal(light['--sw-danger'], '#dc2626');
  assert.equal(light['--sw-label-shadow'], 'none');
  assert.equal(light['--sw-modal-bg'], '#f6f7f9');
  assert.equal(light['--sw-modal-text'], '#1e2430');
  assert.equal(mid['--sw-modal-bg'], '#1c1e24');
  assert.equal(mid['--sw-modal-text'], '#e6e8ee');
});

test('computeDockItems excludes dockExcludedPaths across pinned, frequent, and starter tiers', () => {
  const items: DesktopItem[] = [
    { path: 'C:\\a\\wechat.lnk', name: '微信', extension: 'lnk', source: 'user_desktop', isDir: false },
    { path: 'C:\\a\\chrome.lnk', name: 'Chrome', extension: 'lnk', source: 'user_desktop', isDir: false },
    { path: 'C:\\a\\vscode.lnk', name: 'VS Code', extension: 'lnk', source: 'user_desktop', isDir: false },
  ];
  const counts = {
    'C:\\a\\chrome.lnk': 12,
    'C:\\a\\vscode.lnk': 5,
  };
  const dock = computeDockItems(
    items,
    ['C:\\a\\wechat.lnk'],
    counts,
    10,
    ['C:\\a\\wechat.lnk', 'C:\\a\\chrome.lnk'],
  );
  assert.deepEqual(
    dock.map((d) => d.path),
    ['C:\\a\\vscode.lnk'],
  );
});

test('parseAiCategorizePlan resolves itemIndices, slash-mangled paths, names, and box labels', () => {
  const inbox = [
    { path: 'C:\\Users\\Demo\\Desktop\\微信.lnk', name: '微信' },
    { path: 'C:\\Users\\Demo\\Desktop\\Steam.url', name: 'Steam' },
    { path: 'C:\\Users\\Demo\\Desktop\\项目文档.docx', name: '项目文档.docx', alias: '项目文档' },
  ];
  const boxes = [
    { id: 'box-chat', label: '社交沟通' },
    { id: 'box-games', label: '游戏娱乐' },
    { id: 'box-docs', label: '办公文档' },
  ];
  const raw = JSON.stringify([
    { boxId: 'box-chat', itemIndices: [0] },
    { boxName: '游戏娱乐', itemPaths: ['c:/users/demo/desktop/steam.url'] },
    { box: '办公文档', items: ['项目文档'] },
  ]);
  const plan = parseAiCategorizePlan(raw, inbox, boxes);
  assert.deepEqual(plan, [
    { boxId: 'box-chat', itemPaths: ['C:\\Users\\Demo\\Desktop\\微信.lnk'] },
    { boxId: 'box-games', itemPaths: ['C:\\Users\\Demo\\Desktop\\Steam.url'] },
    { boxId: 'box-docs', itemPaths: ['C:\\Users\\Demo\\Desktop\\项目文档.docx'] },
  ]);
});

test('extractReleaseAssets matches NSIS setup exe and portable zip', async () => {
  const { extractReleaseAssets } = await import('../src/core/update/versionCheck.ts');
  const assets = extractReleaseAssets([
    { name: 'Stellar Workbench_1.6.0_x64-setup.exe', browser_download_url: 'https://gitee.com/struggle2025/Stellar-Workbench/releases/download/v1.6.0/setup.exe' },
    { name: 'Stellar-Workbench-1.6.0-portable-x64.zip', browser_download_url: 'https://gitee.com/struggle2025/Stellar-Workbench/releases/download/v1.6.0/portable.zip' },
  ]);
  assert.ok(assets.installerUrl?.endsWith('setup.exe'));
  assert.ok(assets.portableUrl?.endsWith('portable.zip'));
});

test('topologyLayout builds stable keys and saves/restores per-topology widget bounds', async () => {
  const {
    buildTopologyKey,
    capturePageTopologySnapshot,
    applyPageTopologySnapshot,
  } = await import('../src/core/workspace/topologyLayout.ts');

  const keySingle = buildTopologyKey([{ width: 1920, height: 1080, isPrimary: true }]);
  assert.equal(keySingle, '1:1920x1080*');

  const keyDualA = buildTopologyKey([
    { width: 1920, height: 1080, isPrimary: false },
    { width: 2560, height: 1440, isPrimary: true },
  ]);
  const keyDualB = buildTopologyKey([
    { width: 2560, height: 1440, isPrimary: true },
    { width: 1920, height: 1080, isPrimary: false },
  ]);
  assert.equal(keyDualA, '2:2560x1440*+1920x1080');
  assert.equal(keyDualA, keyDualB);

  const page = makeWorkspaces().workspaces[0];
  capturePageTopologySnapshot(page, keySingle);
  page.widgets[0].col = 9;
  page.widgets[0].row = 5;
  capturePageTopologySnapshot(page, keyDualA);

  assert.equal(applyPageTopologySnapshot(page, keySingle), true);
  assert.equal(page.widgets[0].col, 1);
  assert.equal(page.widgets[0].row, 1);

  assert.equal(applyPageTopologySnapshot(page, '1:3840x2160*'), false);
});

test('compactLayoutWidgets eliminates vertical gaps while preserving order', async () => {
  const { compactLayoutWidgets } = await import('../src/core/canvas/layoutMath.ts');
  const widgets = [
    { id: 'a', pluginId: 'com.stellar.icon-box', title: 'A', col: 1, row: 1, w: 6, h: 3, itemPaths: [] },
    { id: 'b', pluginId: 'com.stellar.icon-box', title: 'B', col: 1, row: 7, w: 6, h: 3, itemPaths: [] },
  ];
  const compacted = compactLayoutWidgets(widgets, 12);
  assert.equal(compacted[0].row, 1);
  assert.equal(compacted[1].row, 1);
  assert.equal(compacted[1].col, 7);
});

test('reconcileWorkspaceState recovers items accidentally stored in mapped folder boxes', () => {
  const ws = makeWorkspaces();
  ws.workspaces[0].widgets[1].mappedFolderPath = 'D:\\Downloads';
  ws.workspaces[0].widgets[1].itemPaths = ['C:\\Users\\Demo\\Desktop\\微信.lnk'];
  const items: DesktopItem[] = [
    { path: 'C:\\Users\\Demo\\Desktop\\微信.lnk', name: '微信', extension: 'lnk', source: 'user_desktop', isDir: false, modifiedMs: 1 },
  ];
  const cfg = makeConfig();
  const res = reconcileWorkspaceState(ws, items, cfg);
  assert.equal(res.data.workspaces[0].widgets[1].itemPaths.length, 0);
  const recovered = res.data.workspaces
    .flatMap((page) => page.widgets)
    .some((w) => !w.mappedFolderPath && w.itemPaths.includes('C:\\Users\\Demo\\Desktop\\微信.lnk'));
  assert.ok(recovered);
});

test('parseNetscapeBookmarksHtml parses nested folders, icons, and filters invalid protocols', async () => {
  const { parseNetscapeBookmarksHtml } = await import('../src/core/workspace/bookmarkImporter.ts');
  const html = `
    <DL><p>
      <DT><H3>常用工具</H3>
      <DL><p>
        <DT><A HREF="https://github.com" ICON="data:image/png;base64,AAA">GitHub &amp; Code</A>
        <DT><A HREF="https://github.com/">GitHub Duplicate</A>
        <DT><A HREF="chrome://settings">Chrome Settings</A>
      </DL><p>
    </DL><p>
  `;
  const parsed = parseNetscapeBookmarksHtml(html);
  assert.equal(parsed.length, 1);
  assert.equal(parsed[0].title, 'GitHub & Code');
  assert.equal(parsed[0].folder, '常用工具');
  assert.equal(parsed[0].iconDataUrl, 'data:image/png;base64,AAA');
});

test('computeRuleReorgPlan previews moves and skips locked or mapped boxes', async () => {
  const { computeRuleReorgPlan } = await import('../src/core/workspace/reconciler.ts');
  const ws = makeWorkspaces();
  ws.workspaces[0].widgets[0].itemPaths = ['C:\\Users\\Demo\\Desktop\\Code.lnk'];
  ws.workspaces[0].widgets[1].locked = true;
  ws.workspaces[0].widgets[1].itemPaths = ['C:\\Users\\Demo\\Desktop\\Locked.lnk'];
  const items: DesktopItem[] = [
    { path: 'C:\\Users\\Demo\\Desktop\\Code.lnk', name: 'Code', extension: 'lnk', source: 'user_desktop', isDir: false, modifiedMs: 1 },
    { path: 'C:\\Users\\Demo\\Desktop\\Locked.lnk', name: 'Locked', extension: 'lnk', source: 'user_desktop', isDir: false, modifiedMs: 1 },
  ];
  const cfg = makeConfig();
  cfg.autoRouteRules = [
    { id: 'r-apps', name: 'Apps', enabled: true, extensions: ['lnk'], targetBoxId: 'box-apps' },
  ];
  const plan = computeRuleReorgPlan(ws, items, cfg, 'all');
  assert.equal(plan.length, 1);
  assert.equal(plan[0].toBoxId, 'box-apps');
  assert.equal(plan[0].name, 'Code');
});

test('matchAutoRouteRule uses ASCII word boundaries and ignores parent directory noise', () => {
  const valid = new Set(['box-coding', 'box-embedded', 'box-media', 'box-sys']);
  const rules = [
    { id: 'r-emb', name: 'Embedded', enabled: true, keyword: 'isp|eda', targetBoxId: 'box-embedded' },
    { id: 'r-code', name: 'Coding', enabled: true, keyword: 'git|vs code', targetBoxId: 'box-coding' },
    { id: 'r-media', name: 'Media', enabled: true, keyword: 'obs studio|obs', targetBoxId: 'box-media' },
  ];
  const logitech: DesktopItem = {
    path: 'C:\\Users\\Demo\\Desktop\\Logitech G HUB.lnk',
    name: 'Logitech G HUB',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1,
    targetPath: 'C:\\Program Files\\LGHUB\\lghub.exe',
  };
  const display: DesktopItem = {
    path: 'C:\\Users\\Demo\\Desktop\\DisplayCAL.lnk',
    name: 'DisplayCAL',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1,
  };
  const obs: DesktopItem = {
    path: 'C:\\Users\\Demo\\Desktop\\OBS Studio.lnk',
    name: 'OBS Studio',
    extension: 'lnk',
    source: 'user_desktop',
    isDir: false,
    modifiedMs: 1,
  };
  assert.equal(matchAutoRouteRule(logitech, rules, valid), null);
  assert.equal(matchAutoRouteRule(display, rules, valid), null);
  assert.equal(matchAutoRouteRule(obs, rules, valid), 'box-media');
});

test('parseReleaseSha256Map extracts installer and portable SHA-256 hashes', async () => {
  const { parseReleaseSha256Map } = await import('../src/core/update/versionCheck.ts');
  const body = [
    '### SHA256 校验',
    '- `Stellar Workbench_1.17.0_x64-setup.exe`: `2E08971B88FC1B95F69427D618B5E13850E9C09B0C8D5D725E1722DF7CDC6F97`',
    '- `EA041EBAD3FF5A9A94E283D2A8007651919278D470BA2ED69C840D85BBB3CB49`  Stellar-Workbench-1.17.0-portable-x64.zip',
  ].join('\n');
  const parsed = parseReleaseSha256Map(body);
  assert.equal(parsed.installerSha256, '2e08971b88fc1b95f69427d618b5e13850e9c09b0c8d5d725e1722df7cdc6f97');
  assert.equal(parsed.portableSha256, 'ea041ebad3ff5a9a94e283d2a8007651919278d470ba2ed69c840d85bbb3cb49');
  const empty = parseReleaseSha256Map('no hashes here');
  assert.equal(empty.installerSha256, undefined);
  assert.equal(empty.portableSha256, undefined);
});

test('reconcileWorkspaceState emits autoRoutedEvents only on live refresh', () => {
  const cfg = {
    schemaVersion: 2,
    hotkeyEnabled: true,
    hotkey: 'Alt+Space',
    floatingBallEnabled: true,
    autoStart: false,
    restoreNativeIconsOnExit: true,
    autoRouteEnabled: true,
    autoRouteRules: [
      { id: 'r1', name: '文档', enabled: true, extensions: ['pdf'], targetBoxId: 'box-docs' },
    ],
  };
  cfg.autoRouteEnabled = true;
  cfg.autoRouteRules = [
    { id: 'r1', name: '文档', enabled: true, extensions: ['pdf'], targetBoxId: 'box-docs' },
  ];
  const data = {
    schemaVersion: 2,
    activeWorkspaceId: 'ws-1',
    workspaces: [
      {
        id: 'ws-1',
        name: '主星域',
        widgets: [
          { id: 'inbox', pluginId: 'icon-box', title: '收件箱', col: 0, row: 0, w: 4, h: 4, isInbox: true, itemPaths: [] },
          { id: 'box-docs', pluginId: 'icon-box', title: '文档盒', col: 4, row: 0, w: 4, h: 4, itemPaths: [] },
        ],
      },
    ],
    seenPaths: [],
    externalEntries: [],
    hiddenPaths: [],
    pinnedPaths: [],
    itemAliases: {},
  };
  const items: DesktopItem[] = [
    { path: 'C:\\Users\\Demo\\Desktop\\spec.pdf', name: 'spec.pdf', extension: 'pdf', source: 'user_desktop', isDir: false, modifiedMs: 1 },
  ];
  const cold = reconcileWorkspaceState(data, items, cfg);
  assert.equal(cold.autoRoutedCount, 1);
  assert.equal(cold.autoRoutedEvents.length, 0);

  const live = reconcileWorkspaceState(data, items, cfg, { isLiveRefresh: true });
  assert.equal(live.autoRoutedCount, 1);
  assert.equal(live.autoRoutedEvents.length, 1);
  assert.equal(live.autoRoutedEvents[0].targetBoxTitle, '文档盒');
});

test('getMoonPhaseInfo computes accurate new moon and full moon phases', async () => {
  const { getMoonPhaseInfo } = await import('../src/core/ui/moonPhase.ts');
  const newMoon = getMoonPhaseInfo(new Date(Date.UTC(2000, 0, 6, 18, 14, 0)));
  assert.equal(newMoon.name, '新月');
  assert.equal(newMoon.illumination, 0);

  const fullMoon = getMoonPhaseInfo(new Date(Date.UTC(2000, 0, 21, 4, 40, 0)));
  assert.equal(fullMoon.name, '满月');
  assert.ok(fullMoon.illumination >= 98);
});
