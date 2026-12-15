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

export const SHARED_CROSS_DOMAIN_RULES: AutoRouteRule[] = [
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
      '微信|wechat|qq|tim|钉钉|dingtalk|飞书|feishu|lark|企业微信|wecom|腾讯会议|wemeet|zoom|teams|slack|telegram|discord|kook|oopz|yy|阿里旺旺|千牛|网易邮箱大师|foxmail|thunderbird|豆包|kimi|元宝|deepseek|chatgpt|claude|通义|文心|智谱清言|讯飞星火|秘塔|天工|coze|扣子|chatbox|anythingllm|dify|comfyui|stable diffusion|fooocus|cherry studio|ollama|lm studio',
    targetBoxId: 'box-comm',
  },
  {
    id: 'rule-office-apps',
    name: '办公与效率文档',
    enabled: true,
    keyword:
      'wps|microsoft office|word|excel|powerpoint|outlook|onenote|visio|project|libreoffice|永中|office|acrobat|foxit|福昕|pdf24|sumatrapdf|cajviewer|知网|zotero|endnote|mendeley|anki|marginnote|xmind|亿图|edraw|draw.io|flowus|幕布|语雀|石墨|notion|obsidian|typora|印象笔记|有道|滴答清单|ticktick|flomo|logseq|heptabase|腾讯文档|金山文档|欧路词典|deepl|沉浸式翻译|pot|微信读书|calibre',
    targetBoxId: 'box-office',
  },
  {
    id: 'rule-browser-cloud',
    name: '浏览器与网盘下载',
    enabled: true,
    keyword:
      'chrome|edge|firefox|brave|夸克|quark|360浏览器|qq浏览器|arc|vivaldi|opera|tor|zen browser|floorp|cent|百分浏览器|uc|猎豹|傲游|百度网盘|阿里云盘|夸克网盘|123云盘|115|天翼云盘|移动云盘|联通云盘|微云|坚果云|蓝奏云|pikpak|mega|onedrive|dropbox|google drive|icloud|syncthing|微力同步|迅雷|idm|fdm|ndm|motrix|aria2|qbittorrent|bitcomet|utorrent|transmission|emule',
    targetBoxId: 'box-daily',
  },
  {
    id: 'rule-dev-eng',
    name: '编程开发与硬件工程',
    enabled: true,
    keyword:
      'code|vscode|cursor|trae|windsurf|antigravity|opencode|cc switch|jetbrains|pycharm|idea|intellij|webstorm|clion|goland|rider|datagrip|phpstorm|rubymine|fleet|zed|neovim|hbuilderx|微信开发者工具|deveco|android studio|visual studio|unity|unreal|godot|cocos|qt creator|eclipse|dev-c++|code::blocks|sublime|notepad++|source insight|beyond compare|winmerge|git|github|gitkraken|tortoisegit|tortoisesvn|sourcetree|fork|windows terminal|powershell|wsl|warp|wezterm|alacritty|cmder|docker|orbstack|lens|postman|apifox|insomnia|bruno|navicat|dbeaver|mysql workbench|heidisql|tableplus|pgadmin|redis|mongodb|xshell|finalshell|mobaxterm|tabby|termius|securecrt|putty|electerm|windterm|winscp|filezilla|python|anaconda|miniconda|jupyter|node|rstudio|spss|origin|graphpad|chemdraw|latex|texstudio|wireshark|fiddler|charles|reqable|burp suite|switchhosts|keil|ccs|iar|stm32|esp-idf|rt-thread|j-link|st-link|altium|嘉立创|立创|eda|kicad|orcad|cadence|allegro|pads|proteus|multisim|arduino|quartus|vivado|labview|matlab|simulink|ansys|abaqus|comsol|solidworks|autocad|creo|proe|catia|inventor|fusion 360|freecad|keyshot|cura|prusaslicer|orcaslicer|bambu|creality|chitubox|串口|xcom|vofa|示波器|saleae',
    targetBoxId: 'box-coding',
  },
  {
    id: 'rule-creator-media',
    name: '设计与影音创作',
    enabled: true,
    keyword:
      'adobe|photoshop|illustrator|premiere|after effects|lightroom|indesign|audition|animate|creative cloud|coreldraw|affinity|gimp|inkscape|krita|painttool sai|clip studio|live2d|spine|figma|sketch|canva|pixso|即时设计|mastergo|blender|cinema 4d|c4d|maya|3ds max|zbrush|houdini|substance|rhino|sketchup|草图大师|天正|浩辰cad|中望cad|v-ray|enscape|lumion|d5渲染器|酷家乐|davinci|剪映|jianying|capcut|必剪|万兴喵影|filmora|爱剪辑|快剪辑|会声会影|edius|vegas|handbrake|ffmpeg|小丸工具箱|obs|直播伴侣|直播姬|vtube studio|audacity|fl studio|ableton|cubase|studio one|reaper|musicbee|foobar2000|aimp|listen1|洛雪音乐|lx music|salt player|美图|醒图|eagle|honeyview|bandiview|irfanview|faststone|xnview|picgo|upscayl|topaz|格式工厂|bilibili|哔哩哔哩|网易云|qq音乐|酷狗|酷我|汽水音乐|apple music|itunes|spotify|potplayer|vlc|mpv|kmplayer|恒星播放器|弹弹play|plex|jellyfin|emby|kodi|爱奇艺|腾讯视频|优酷|芒果tv|抖音|快手|小红书|斗鱼|虎牙',
    targetBoxId: 'box-media',
  },
  {
    id: 'rule-games',
    name: '游戏与启动器',
    enabled: true,
    keyword:
      'steam://|com.epicgames.launcher://|uplay://|battlenet://|riotclient://|wegame://|steamapps|steamlibrary|epic games|riot games|mihoyo|hoyoverse|kurogame|hypergryph|steam|epic|wegame|battle.net|战网|gog|ea app|origin|ubisoft|uplay|rockstar|riot|拳头|xbox|yuzu|ryujinx|cemu|dolphin|rpcs3|ppsspp|retroarch|雷电模拟器|mumu|夜神|蓝叠|bluestacks|逍遥模拟器|腾讯手游助手|uu加速器|雷神加速器|奇游|迅游|biubiu|ak加速器|小黑盒|watt toolkit|steam++|pcl|hmcl|bakaxl|curseforge|modrinth|prism launcher|minecraft|我的世界|原神|genshin|崩坏|星穹铁道|绝区零|鸣潮|明日方舟|碧蓝档案|蔚蓝档案|碧蓝航线|少女前线|重返未来|恋与深空|无限暖暖|尘白禁区|英雄联盟|lol|云顶之弈|无畏契约|valorant|csgo|cs2|dota|5e|完美世界|b5|绝地求生|pubg|永劫无间|naraka|黑神话|悟空|三角洲|delta force|apex|overwatch|守望先锋|魔兽世界|炉石传说|暗黑破坏神|星际争霸|穿越火线|dnf|地下城与勇士|逆水寒|剑网3|天涯明月刀|梦幻西游|阴阳师|蛋仔派对|第五人格|和平精英|王者荣耀|金铲铲|roblox|gta|cyberpunk|赛博朋克|elden ring|艾尔登法环|博德之门|palworld|幻兽帕鲁|星露谷|stardew|泰拉瑞亚|terraria|饥荒|civilization|群星|stellaris|双人成行|鹅鸭杀|猛兽派对|糖豆人|logitech|罗技|razer|雷蛇|steelseries|赛睿|icue|afterburner|armoury crate|奥创|vgn|atk|wooting|ds4windows|sunshine|moonlight|parsec|geforce experience|nvidia app|amd software',
    targetBoxId: 'box-games',
  },
  {
    id: 'rule-system-utils',
    name: '系统工具与远程',
    enabled: true,
    keyword:
      '火绒|360安全|360杀毒|电脑管家|金山毒霸|卡巴斯基|eset|ccleaner|dism++|everything|listary|utools|flow launcher|snipaste|pixpin|sharex|faststone capture|bandicam|screentogif|bandizip|winrar|7-zip|nanazip|360压缩|好压|peazip|压缩|向日葵|todesk|anydesk|teamviewer|rustdesk|uu远程|clash|v2ray|flclash|mihomo|sing-box|nekoray|shadowsocks|tailscale|zerotier|wireguard|openvpn|easyconnect|forticlient|anyconnect|vmware|virtualbox|rufus|ventoy|balenaetcher|ultraiso|diskgenius|傲梅|crystaldisk|cpu-z|gpu-z|aida64|hwinfo|hwmonitor|图吧|鲁大师|驱动精灵|驱动人生|ddu|furmark|3dmark|cinebench|fancontrol|trafficmonitor|translucenttb|startallback|explorerpatcher|geek|hibit|bcuninstaller|revo|wiztree|spacesniffer|treesize|powertoys|quicklook|seer|ditto|copyq|ecopaste|wallpaper engine|lively|rainmeter|mydockfinder|bitdock|搜狗输入法|微信输入法|百度输入法|讯飞输入法|小狼毫|rime|手心输入法|eartrumpet|twinkle tray|f.lux|monitorian|autohotkey|quicker|mouseinc|wgestures|mactype|sandboxie|process hacker|process explorer|sysinternals|adb|scrcpy|爱思助手|搞机工具箱|驱动',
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

const LEGACY_RULE_SOURCE_MAP: Record<string, string[]> = {
  'rule-daily': ['rule-comm-ai', 'rule-office-apps', 'rule-browser-cloud'],
  'rule-coding': ['rule-dev-eng'],
  'rule-embedded': ['rule-dev-eng'],
  'rule-cad3d': ['rule-dev-eng'],
  'rule-media': ['rule-creator-media'],
  'rule-games': ['rule-games'],
  'rule-sys': ['rule-system-utils'],
};

/**
 * Merges newly added built-in keywords into an existing user's auto-route rules
 * without overwriting custom keywords, targetBoxId, or enabled state.
 */
export function enrichAutoRouteRulesWithBuiltins(rules: AutoRouteRule[]): AutoRouteRule[] {
  const builtinById = new Map(SHARED_CROSS_DOMAIN_RULES.map((r) => [r.id, r]));

  return rules.map((rule) => {
    const sourceIds = builtinById.has(rule.id)
      ? [rule.id]
      : LEGACY_RULE_SOURCE_MAP[rule.id];
    if (!sourceIds || sourceIds.length === 0) return rule;

    const existingParts = (rule.keyword ?? '')
      .split(/[|,，]/)
      .map((k) => k.trim())
      .filter(Boolean);
    const seen = new Set(existingParts.map((k) => k.toLowerCase()));
    const merged = [...existingParts];

    for (const sid of sourceIds) {
      const builtin = builtinById.get(sid);
      if (!builtin?.keyword) continue;
      for (const kw of builtin.keyword.split(/[|,，]/)) {
        const trimmed = kw.trim();
        if (!trimmed) continue;
        const lower = trimmed.toLowerCase();
        if (!seen.has(lower)) {
          seen.add(lower);
          merged.push(trimmed);
        }
      }
    }

    if (merged.length === existingParts.length) return rule;
    return {
      ...rule,
      keyword: merged.join('|'),
    };
  });
}
