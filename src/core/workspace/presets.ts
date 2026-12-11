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

const SHARED_CROSS_DOMAIN_RULES: AutoRouteRule[] = [
  {
    id: 'rule-folders',
    name: '桌面文件夹',
    enabled: true,
    onlyDir: true,
    targetBoxId: 'box-folders',
  },
  {
    id: 'rule-comm-ai',
    name: '沟通社交与 AI 助手',
    enabled: true,
    keyword:
      '微信|wechat|qq|tim|钉钉|dingtalk|飞书|feishu|lark|企业微信|wecom|腾讯会议|wemeet|zoom|teams|slack|telegram|discord|kook|yy|豆包|kimi|元宝|deepseek|chatgpt|claude|通义|文心|cherry studio|ollama|lm studio',
    targetBoxId: 'box-comm',
  },
  {
    id: 'rule-office-apps',
    name: '办公与效率文档',
    enabled: true,
    keyword:
      'wps|word|excel|powerpoint|outlook|onenote|office|acrobat|foxit|福昕|xmind|幕布|notion|obsidian|typora|印象笔记|有道|语雀|腾讯文档|金山文档|微信读书|calibre',
    targetBoxId: 'box-office',
  },
  {
    id: 'rule-browser-cloud',
    name: '浏览器与网盘下载',
    enabled: true,
    keyword:
      'chrome|edge|firefox|brave|夸克|quark|360浏览器|qq浏览器|arc|vivaldi|百度网盘|阿里云盘|123云盘|115|天翼云盘|onedrive|dropbox|迅雷|idm|motrix|qbittorrent|bitcomet',
    targetBoxId: 'box-daily',
  },
  {
    id: 'rule-dev-eng',
    name: '编程开发与硬件工程',
    enabled: true,
    keyword:
      'code|vscode|cursor|trae|windsurf|antigravity|pycharm|idea|webstorm|clion|goland|rider|android studio|visual studio|sublime|notepad++|git|github|sourcetree|fork|docker|postman|apifox|navicat|dbeaver|xshell|finalshell|mobaxterm|tabby|termius|winscp|filezilla|python|node|wireshark|fiddler|switchhosts|keil|ccs|altium|嘉立创|eda|proteus|multisim|arduino|stm32|matlab|solidworks|autocad|freecad|bambu|creality|串口|xcom|vofa',
    targetBoxId: 'box-coding',
  },
  {
    id: 'rule-creator-media',
    name: '设计与影音创作',
    enabled: true,
    keyword:
      'photoshop|illustrator|premiere|after effects|lightroom|indesign|audition|figma|sketch|canva|pixso|即时设计|mastergo|blender|cinema 4d|c4d|maya|3ds max|rhino|sketchup|davinci|剪映|capcut|必剪|obs|美图|醒图|eagle|格式工厂|bilibili|哔哩哔哩|网易云|qq音乐|酷狗|酷我|汽水音乐|spotify|potplayer|vlc|mpv|爱奇艺|腾讯视频|优酷|抖音|斗鱼|虎牙',
    targetBoxId: 'box-media',
  },
  {
    id: 'rule-games',
    name: '游戏与启动器',
    enabled: true,
    keyword:
      'steam|epic|wegame|battle.net|战网|gog|ea app|origin|ubisoft|xbox|uu|雷神|奇游|迅游|小黑盒|watt toolkit|pcl|hmcl|minecraft|原神|genshin|崩坏|星穹铁道|绝区零|鸣潮|明日方舟|英雄联盟|lol|无畏契约|valorant|cs2|5e|完美世界|绝地求生|pubg|永劫无间|黑神话|三角洲|apex|roblox',
    targetBoxId: 'box-games',
  },
  {
    id: 'rule-system-utils',
    name: '系统工具与远程',
    enabled: true,
    keyword:
      '火绒|360安全|电脑管家|everything|listary|snipaste|pixpin|sharex|bandizip|winrar|7-zip|压缩|向日葵|todesk|anydesk|teamviewer|rustdesk|clash|v2ray|flclash|mihomo|vmware|virtualbox|rufus|ventoy|cpu-z|gpu-z|aida64|图吧|geek|hibit|wiztree|spacesniffer|powertoys|wallpaper engine|驱动',
    targetBoxId: 'box-sys',
  },
  {
    id: 'rule-docs',
    name: '文档与表格',
    enabled: true,
    extensions: ['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'txt', 'md', 'csv'],
    targetBoxId: 'box-docs',
  },
  {
    id: 'rule-media-archive',
    name: '图片影音与压缩包',
    enabled: true,
    extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'mp4', 'mkv', 'mp3', 'wav', 'zip', 'rar', '7z', 'tar', 'gz'],
    targetBoxId: 'box-docs',
  },
];

function makeSecondaryPage(
  boxes: Array<[string, string]>,
): WorkspacePage {
  return {
    id: 'ws-more',
    name: '更多分类',
    widgets: boxes.map(([id, title], idx) =>
      makeBox(id, title, 1 + (idx % 3) * 4, 1 + Math.floor(idx / 3) * 4, 4, 4),
    ),
  };
}

export const IDENTITY_PRESETS: IdentityPresetSpec[] = [
  {
    id: 'office',
    title: '日常办公',
    subtitle: '微信 / WPS / AI / 网盘与文档高效归类',
    tags: ['沟通 AI', 'Office 办公', '浏览器网盘', '系统工具'],
    workspaces: [
      {
        id: 'ws-home',
        name: '办公首页',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-comm', '沟通与 AI 助手', 1, 1, 4, 4),
          makeBox('box-office', 'Office 与文档工具', 5, 1, 4, 4),
          makeBox('box-daily', '浏览器与网盘', 9, 1, 4, 4),
          makeBox('box-docs', '桌面文档资料', 1, 5, 4, 4),
          makeBox('box-folders', '文件夹直达', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      makeSecondaryPage([
        ['box-sys', '系统工具与远程'],
        ['box-coding', '编程开发与工程'],
        ['box-media', '设计与影音'],
        ['box-games', '游戏娱乐'],
      ]),
    ],
    rules: SHARED_CROSS_DOMAIN_RULES,
  },
  {
    id: 'developer',
    title: '程序员开发',
    subtitle: 'IDE / 终端 / EDA / 系统工具直达',
    tags: ['编程与 EDA', '系统远程', '浏览器网盘', '端口脚本'],
    workspaces: [
      {
        id: 'ws-home',
        name: '开发主域',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-coding', '编程开发与硬件工程', 1, 1, 4, 4),
          makeBox('box-sys', '系统工具与远程', 5, 1, 4, 4),
          makeBox('box-daily', '浏览器与网盘', 9, 1, 4, 4),
          makeBox('box-folders', '项目目录直达', 1, 5, 4, 4),
          makeBox('box-docs', '文档与资料', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      makeSecondaryPage([
        ['box-comm', '沟通与 AI 助手'],
        ['box-office', 'Office 与文档工具'],
        ['box-media', '设计与影音'],
        ['box-games', '游戏娱乐'],
      ]),
    ],
    rules: SHARED_CROSS_DOMAIN_RULES,
  },
  {
    id: 'creator',
    title: '设计创作',
    subtitle: 'PS / PR / 剪映 / Figma / 3D 渲染',
    tags: ['设计与影音', '素材文档', '浏览器网盘', '系统工具'],
    workspaces: [
      {
        id: 'ws-home',
        name: '创作空间',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-media', '设计与影音创作', 1, 1, 4, 4),
          makeBox('box-daily', '浏览器与网盘', 5, 1, 4, 4),
          makeBox('box-comm', '沟通与 AI 助手', 9, 1, 4, 4),
          makeBox('box-folders', '素材目录', 1, 5, 4, 4),
          makeBox('box-docs', '文稿与工程', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      makeSecondaryPage([
        ['box-office', 'Office 与文档工具'],
        ['box-sys', '系统工具与远程'],
        ['box-coding', '编程开发与工程'],
        ['box-games', '游戏娱乐'],
      ]),
    ],
    rules: SHARED_CROSS_DOMAIN_RULES,
  },
  {
    id: 'gamer',
    title: '游戏娱乐',
    subtitle: 'Steam / WeGame / 加速器 / 影音直播',
    tags: ['游戏平台', '影音直播', '语音社交', '系统工具'],
    workspaces: [
      {
        id: 'ws-home',
        name: '星际大厅',
        background: { mode: 'system' },
        widgets: [
          makeBox('box-games', '游戏与启动器', 1, 1, 4, 4),
          makeBox('box-media', '影音与创作', 5, 1, 4, 4),
          makeBox('box-comm', '沟通与语音社区', 9, 1, 4, 4),
          makeBox('box-folders', '文件夹直达', 1, 5, 4, 4),
          makeBox('box-docs', '文档与存档', 5, 5, 4, 4),
          makeBox('box-inbox', '星尘收件箱', 9, 5, 4, 4, true),
        ],
      },
      makeSecondaryPage([
        ['box-daily', '浏览器与网盘'],
        ['box-sys', '系统工具与远程'],
        ['box-office', 'Office 与文档工具'],
        ['box-coding', '编程开发与工程'],
      ]),
    ],
    rules: SHARED_CROSS_DOMAIN_RULES,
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
