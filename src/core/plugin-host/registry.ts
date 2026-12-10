export interface BuiltinWidgetDescriptor {
  pluginId: string;
  name: string;
  description: string;
  category: 'productivity' | 'system' | 'network';
  offlineCapable: boolean;
  defaultW: number;
  defaultH: number;
  badge: string;
}

export const BUILTIN_WIDGET_CATALOG: BuiltinWidgetDescriptor[] = [
  {
    pluginId: 'com.stellar.sticky-notes',
    name: '星笺便签 & 待办',
    description: '随手记录灵感便签，或切换为今日待办清单，纯本地离线持久化。',
    category: 'productivity',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 4,
    badge: '离线',
  },
  {
    pluginId: 'com.stellar.pomodoro',
    name: '星轨专注番茄钟',
    description: '25/5/45 分钟极简专注倒计时，SVG 环形星轨进度与今日统计。',
    category: 'productivity',
    offlineCapable: true,
    defaultW: 3,
    defaultH: 4,
    badge: '离线',
  },
  {
    pluginId: 'com.stellar.sys-monitor',
    name: '轻量系统仪表盘',
    description: '极低功耗查看 CPU、物理内存与磁盘空间状态（切走自动休眠）。',
    category: 'system',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 3,
    badge: '系统',
  },
  {
    pluginId: 'com.stellar.clipboard',
    name: '星尘剪贴板历史',
    description: '记录最近复制的文本片段，支持星标固定与单击一键回填剪贴板。',
    category: 'system',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 4,
    badge: '效率',
  },
  {
    pluginId: 'com.stellar.daily-pulse',
    name: '星象天气 & 每日一言',
    description: '内置 30 条离线精选格言；联网时自动刷新城市天气并本地缓存。',
    category: 'network',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 3,
    badge: '按需联网',
  },
  {
    pluginId: 'com.stellar.recent-radar',
    name: '最近文件雷达',
    description: '自动聚合桌面、文档与下载目录最近修改的文件，单击即开或定位目录。',
    category: 'productivity',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 4,
    badge: '效率',
  },
  {
    pluginId: 'com.stellar.calendar',
    name: '月历日程 & 倒数日',
    description: '紧凑月历视图，点击任意日期记录日程或重要截止倒数日，纯离线保存。',
    category: 'productivity',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 5,
    badge: '离线',
  },
  {
    pluginId: 'com.stellar.window-ctrl',
    name: '多窗口分屏与置顶',
    description: '一键置顶任意外部软件窗口、左右半屏分屏或最小化无关窗口专注当前工作。',
    category: 'system',
    offlineCapable: true,
    defaultW: 5,
    defaultH: 4,
    badge: '窗口',
  },
  {
    pluginId: 'com.stellar.drop-shelf',
    name: '文件中转暂存架',
    description: '跨文件夹搬运文件时的临时中转站，支持一键复制真实文件 (CF_HDROP) 到剪贴板。',
    category: 'productivity',
    offlineCapable: true,
    defaultW: 4,
    defaultH: 4,
    badge: '效率',
  },
  {
    pluginId: 'com.stellar.script-deck',
    name: '一键指令 & 脚本面板',
    description: '将常用开发命令、批处理或串口指令做成按钮，支持面板内看输出或独立终端启动。',
    category: 'system',
    offlineCapable: true,
    defaultW: 5,
    defaultH: 4,
    badge: '自动化',
  },
  {
    pluginId: 'com.stellar.port-process',
    name: '端口 & 串口 & 进程快刀',
    description: '秒查 TCP 端口占用与在线 COM 串口，一键释放卡死进程或被占用的开发端口。',
    category: 'system',
    offlineCapable: true,
    defaultW: 5,
    defaultH: 4,
    badge: '硬件/开发',
  },
];
