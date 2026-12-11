import type {
  AutoRouteRule,
  DesktopItem,
  GridWidgetPlacement,
  WorkbenchConfig,
  WorkspacePage,
  WorkspacesData,
} from '../plugin-host/types.ts';
import { applyAutoRouteToInbox, reconcileWorkspaceState } from './reconciler.ts';

export type IdentityPresetId = 'office' | 'developer' | 'creator' | 'gamer';

export interface IdentityPresetSpec {
  id: IdentityPresetId;
  title: string;
  subtitle: string;
  tags: string[];
  workspaces: WorkspacePage[];
  rules: AutoRouteRule[];
}

function makeBox(
  id: string,
  title: string,
  col: number,
  row: number,
  w: number,
  h: number,
  isInbox = false,
): GridWidgetPlacement {
  return {
    id,
    pluginId: 'com.stellar.icon-box',
    title,
    col,
    row,
    w,
    h,
    isInbox,
    itemPaths: [],
  };
}

const COMMON_FOLDER_RULE: AutoRouteRule = {
  id: 'rule-folders',
  name: '桌面文件夹',
  enabled: true,
  onlyDir: true,
  targetBoxId: 'box-folders',
};

const COMMON_DOC_RULE: AutoRouteRule = {
  id: 'rule-docs',
  name: '文档与表格',
  enabled: true,
  extensions: ['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'md', 'csv'],
  targetBoxId: 'box-docs',
};

const COMMON_BROWSER_RULE: AutoRouteRule = {
  id: 'rule-browsers',
  name: '浏览器与常用入口',
  enabled: true,
  keyword: 'chrome|edge|firefox|brave|夸克|quark|360|qqbrowser|safari|arc|百度|bing|github|notion',
  targetBoxId: 'box-daily',
};

const COMMON_MEDIA_ARCHIVE_RULE: AutoRouteRule = {
  id: 'rule-media-archive',
  name: '图片影音与压缩包',
  enabled: true,
  extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'mp4', 'mkv', 'mp3', 'wav', 'zip', 'rar', '7z', 'tar', 'gz'],
  targetBoxId: 'box-docs',
};

const COMMON_ALL_APPS_FALLBACK_RULE: AutoRouteRule = {
  id: 'rule-all-apps-fallback',
  name: '其他软件与快捷方式',
  enabled: true,
  extensions: ['lnk', 'exe', 'url', 'bat', 'cmd', 'msi', 'appref-ms'],
  targetBoxId: 'box-daily',
};

export const IDENTITY_PRESETS: IdentityPresetSpec[] = [
  {
    id: 'office',
    title: '日常办公',
    subtitle: '微信 / WPS / 会议 / 文档高效归类',
    tags: ['沟通协作', 'Office 文档', '网盘浏览器', '便签日程'],
    workspaces: [
      {
        id: 'ws-home',
        name: '办公首页',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-comm', '沟通与会议', 1, 1, 4, 4),
          makeBox('box-office', 'Office 与文档工具', 5, 1, 4, 4),
          makeBox('box-daily', '浏览器与常用', 9, 1, 4, 4),
          makeBox('box-docs', '桌面文档资料', 1, 5, 4, 4),
          makeBox('box-folders', '文件夹直达', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      {
        id: 'ws-focus',
        name: '效率组件',
        widgets: [
          { id: 'w-notes', pluginId: 'com.stellar.sticky-notes', title: '便签与待办', col: 1, row: 1, w: 4, h: 4, itemPaths: [] },
          { id: 'w-cal', pluginId: 'com.stellar.calendar', title: '月历日程 & 倒数日', col: 5, row: 1, w: 4, h: 4, itemPaths: [] },
          { id: 'w-clip', pluginId: 'com.stellar.clipboard', title: '剪贴板历史', col: 9, row: 1, w: 4, h: 4, itemPaths: [] },
        ],
      },
    ],
    rules: [
      COMMON_FOLDER_RULE,
      {
        id: 'rule-comm',
        name: '沟通与会议',
        enabled: true,
        keyword: '微信|wechat|qq|tim|钉钉|dingtalk|飞书|feishu|lark|企业微信|wecom|腾讯会议|wemeet|zoom|teams|slack|telegram',
        targetBoxId: 'box-comm',
      },
      {
        id: 'rule-office-apps',
        name: '办公与效率软件',
        enabled: true,
        keyword: 'wps|word|excel|powerpoint|outlook|onenote|acrobat|foxit|福昕|xmind|notion|obsidian|typora|有道|百度网盘|阿里云盘|115|onedrive|向日葵|todesk',
        targetBoxId: 'box-office',
      },
      COMMON_BROWSER_RULE,
      COMMON_DOC_RULE,
      COMMON_MEDIA_ARCHIVE_RULE,
      COMMON_ALL_APPS_FALLBACK_RULE,
    ],
  },
  {
    id: 'developer',
    title: '程序员开发',
    subtitle: 'IDE / 终端 / EDA / 端口与脚本直达',
    tags: ['编程 IDE', '嵌入式 EDA', '系统工具', '端口与脚本'],
    workspaces: [
      {
        id: 'ws-home',
        name: '开发主域',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-coding', '编程与 AI 开发', 1, 1, 4, 4),
          makeBox('box-embedded', '嵌入式与硬件 EDA', 5, 1, 4, 4),
          makeBox('box-daily', '浏览器与常用', 9, 1, 4, 4),
          makeBox('box-folders', '项目目录直达', 1, 5, 4, 4),
          makeBox('box-docs', '文档与图纸', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      {
        id: 'ws-ops',
        name: '调试中枢',
        widgets: [
          { id: 'w-win', pluginId: 'com.stellar.window-ctrl', title: '多窗口分屏与置顶', col: 1, row: 1, w: 4, h: 4, itemPaths: [] },
          { id: 'w-port', pluginId: 'com.stellar.port-process', title: '端口与串口透视', col: 5, row: 1, w: 4, h: 4, itemPaths: [] },
          { id: 'w-script', pluginId: 'com.stellar.script-deck', title: '一键指令 & 脚本面板', col: 9, row: 1, w: 4, h: 4, itemPaths: [] },
        ],
      },
    ],
    rules: [
      COMMON_FOLDER_RULE,
      {
        id: 'rule-coding',
        name: '编程与 AI 开发',
        enabled: true,
        keyword: 'code|vscode|cursor|trae|windsurf|pycharm|idea|webstorm|clion|goland|rider|android studio|git|sourcetree|fork|docker|postman|apifox|navicat|dbeaver|xshell|mobaxterm|finalshell|python|node|switchhosts|wireshark',
        targetBoxId: 'box-coding',
      },
      {
        id: 'rule-embedded',
        name: '嵌入式与硬件',
        enabled: true,
        keyword: 'keil|ccs|altium|嘉立创|eda|proteus|multisim|arduino|aurix|memtool|isp|mcu|串口|xcom|vofa|serial|hmi|matlab|solidworks|autocad|freecad|bambu|creality|blender',
        targetBoxId: 'box-embedded',
      },
      COMMON_BROWSER_RULE,
      COMMON_DOC_RULE,
      COMMON_MEDIA_ARCHIVE_RULE,
      COMMON_ALL_APPS_FALLBACK_RULE,
    ],
  },
  {
    id: 'creator',
    title: '设计创作',
    subtitle: 'PS / PR / 剪映 / Figma / 3D 渲染',
    tags: ['平面设计', '视频剪辑', '3D 建模', '素材文档'],
    workspaces: [
      {
        id: 'ws-home',
        name: '创作空间',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-design', '平面与 UI 设计', 1, 1, 4, 4),
          makeBox('box-video', '剪辑与三维制作', 5, 1, 4, 4),
          makeBox('box-daily', '灵感与常用', 9, 1, 4, 4),
          makeBox('box-folders', '素材目录', 1, 5, 4, 4),
          makeBox('box-docs', '文稿与工程', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
    ],
    rules: [
      COMMON_FOLDER_RULE,
      {
        id: 'rule-design',
        name: '平面与 UI 设计',
        enabled: true,
        keyword: 'photoshop|illustrator|lightroom|indesign|figma|sketch|canva|coreldraw|美图|醒图|eagle|billfish|pixso|即时设计|mastergo',
        targetBoxId: 'box-design',
      },
      {
        id: 'rule-video',
        name: '剪辑与三维制作',
        enabled: true,
        keyword: 'premiere|after effects|davinci|剪映|capcut|obs|blender|cinema 4d|c4d|maya|3ds max|rhino|sketchup|unreal|unity|audition',
        targetBoxId: 'box-video',
      },
      COMMON_BROWSER_RULE,
      COMMON_DOC_RULE,
      COMMON_MEDIA_ARCHIVE_RULE,
      COMMON_ALL_APPS_FALLBACK_RULE,
    ],
  },
  {
    id: 'gamer',
    title: '游戏娱乐',
    subtitle: 'Steam / WeGame / 加速器 / 影音直播',
    tags: ['游戏平台', '热门游戏', '影音音乐', '语音社区'],
    workspaces: [
      {
        id: 'ws-home',
        name: '星际大厅',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-games', '游戏与启动器', 1, 1, 4, 4),
          makeBox('box-media', '影音与语音社区', 5, 1, 4, 4),
          makeBox('box-daily', '浏览器与常用', 9, 1, 4, 4),
          makeBox('box-folders', '文件夹直达', 1, 5, 4, 4),
          makeBox('box-docs', '文档与存档', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
    ],
    rules: [
      COMMON_FOLDER_RULE,
      {
        id: 'rule-games',
        name: '游戏与启动器',
        enabled: true,
        keyword: 'steam|epic|wegame|battle.net|战网|ea app|ubisoft|uu|雷神|nn|小黑盒|pcl|hmcl|minecraft|原神|genshin|崩坏|星穹铁道|绝区零|英雄联盟|lol|无畏契约|valorant|cs2|5e|完美世界|三角洲|黑神话',
        targetBoxId: 'box-games',
      },
      {
        id: 'rule-media',
        name: '影音与语音社区',
        enabled: true,
        keyword: 'bilibili|哔哩哔哩|网易云|qq音乐|酷狗|spotify|potplayer|vlc|爱奇艺|腾讯视频|优酷|抖音|kook|discord|yy|斗鱼|虎牙',
        targetBoxId: 'box-media',
      },
      COMMON_BROWSER_RULE,
      COMMON_DOC_RULE,
      COMMON_MEDIA_ARCHIVE_RULE,
      COMMON_ALL_APPS_FALLBACK_RULE,
    ],
  },
];

export function buildPresetState(
  presetId: IdentityPresetId,
  items: DesktopItem[],
  existingData: WorkspacesData,
  existingConfig: WorkbenchConfig,
): { workspacesData: WorkspacesData; config: WorkbenchConfig; organizedCount: number } {
  const preset = IDENTITY_PRESETS.find((p) => p.id === presetId) ?? IDENTITY_PRESETS[0];
  const clonedWorkspaces: WorkspacePage[] = JSON.parse(JSON.stringify(preset.workspaces));
  const clonedRules: AutoRouteRule[] = JSON.parse(JSON.stringify(preset.rules));

  const nextConfig: WorkbenchConfig = {
    ...existingConfig,
    autoRouteEnabled: true,
    autoRouteRules: clonedRules,
  };

  const baseData: WorkspacesData = {
    ...existingData,
    activeWorkspaceId: clonedWorkspaces[0]?.id ?? 'ws-home',
    workspaces: clonedWorkspaces,
  };

  const rec = reconcileWorkspaceState(baseData, items, nextConfig);
  const org = applyAutoRouteToInbox(rec.data, items, clonedRules);

  return {
    workspacesData: org.data,
    config: nextConfig,
    organizedCount: rec.autoRoutedCount + org.movedCount,
  };
}
