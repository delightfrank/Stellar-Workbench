import type { FontScalePreset, IconSizePreset, ThemeId, WorkbenchConfig } from '../plugin-host/types.ts';

export interface ThemePreset {
  id: ThemeId;
  name: string;
  previewColor: string;
  surfaceRgb: string;
  elevatedRgb: string;
  hoverRgb: string;
  accent: string;
  accentSoft: string;
  text: string;
  textMuted: string;
  starlight: string;
  border: string;
  borderStrong: string;
  isLight?: boolean;
}

export const THEME_PRESETS: ThemePreset[] = [
  {
    id: 'starlight-mist',
    name: '星雾深空',
    previewColor: '#8ab4ff',
    surfaceRgb: '14, 20, 40',
    elevatedRgb: '18, 26, 52',
    hoverRgb: '54, 74, 132',
    accent: '#8ab4ff',
    accentSoft: 'rgba(138, 180, 255, 0.2)',
    text: '#f5f8ff',
    textMuted: 'rgba(218, 230, 255, 0.72)',
    starlight: '#eef4ff',
    border: 'rgba(188, 214, 255, 0.18)',
    borderStrong: 'rgba(188, 214, 255, 0.42)',
  },
  {
    id: 'aurora-cyan',
    name: '极光青',
    previewColor: '#4fd1c5',
    surfaceRgb: '10, 28, 36',
    elevatedRgb: '14, 38, 48',
    hoverRgb: '34, 92, 108',
    accent: '#4fd1c5',
    accentSoft: 'rgba(79, 209, 197, 0.2)',
    text: '#ecfeff',
    textMuted: 'rgba(207, 250, 254, 0.72)',
    starlight: '#e6fffa',
    border: 'rgba(129, 230, 217, 0.2)',
    borderStrong: 'rgba(129, 230, 217, 0.44)',
  },
  {
    id: 'warm-amber',
    name: '暖琥珀',
    previewColor: '#f6ad55',
    surfaceRgb: '28, 20, 14',
    elevatedRgb: '38, 28, 20',
    hoverRgb: '96, 68, 42',
    accent: '#f6ad55',
    accentSoft: 'rgba(246, 173, 85, 0.2)',
    text: '#fffaf0',
    textMuted: 'rgba(254, 235, 200, 0.72)',
    starlight: '#fffaf0',
    border: 'rgba(251, 211, 141, 0.2)',
    borderStrong: 'rgba(251, 211, 141, 0.44)',
  },
  {
    id: 'frost-light',
    name: '浅雾白',
    previewColor: '#e2e8f0',
    surfaceRgb: '240, 245, 255',
    elevatedRgb: '248, 250, 255',
    hoverRgb: '203, 213, 225',
    accent: '#3b82f6',
    accentSoft: 'rgba(59, 130, 246, 0.16)',
    text: '#0f172a',
    textMuted: 'rgba(30, 41, 59, 0.72)',
    starlight: '#0f172a',
    border: 'rgba(15, 23, 42, 0.14)',
    borderStrong: 'rgba(59, 130, 246, 0.45)',
    isLight: true,
  },
  {
    id: 'midnight-obsidian',
    name: '午夜曜石',
    previewColor: '#9bbcff',
    surfaceRgb: '10, 12, 18',
    elevatedRgb: '15, 18, 28',
    hoverRgb: '38, 46, 68',
    accent: '#9bbcff',
    accentSoft: 'rgba(155, 188, 255, 0.18)',
    text: '#f3f6ff',
    textMuted: 'rgba(210, 220, 242, 0.68)',
    starlight: '#ffffff',
    border: 'rgba(255, 255, 255, 0.1)',
    borderStrong: 'rgba(155, 188, 255, 0.38)',
  },
  {
    id: 'frosted-slate',
    name: '磨砂浅灰',
    previewColor: '#94a3b8',
    surfaceRgb: '198, 205, 216',
    elevatedRgb: '216, 222, 232',
    hoverRgb: '168, 178, 194',
    accent: '#334155',
    accentSoft: 'rgba(51, 65, 85, 0.16)',
    text: '#0f172a',
    textMuted: 'rgba(30, 41, 59, 0.74)',
    starlight: '#0b1120',
    border: 'rgba(15, 23, 42, 0.16)',
    borderStrong: 'rgba(51, 65, 85, 0.42)',
    isLight: true,
  },
];

export const BOX_ACCENT_COLORS = [
  { id: 'blue', label: '星蓝', color: '#8ab4ff' },
  { id: 'cyan', label: '极光青', color: '#5eead4' },
  { id: 'amber', label: '琥珀金', color: '#ffd479' },
  { id: 'purple', label: '星云紫', color: '#c084fc' },
  { id: 'rose', label: '珊瑚粉', color: '#fb7185' },
  { id: 'emerald', label: '翡翠绿', color: '#4ade80' },
];

export interface WorkspaceGradientPreset {
  id: string;
  name: string;
  preview: string;
  css: string;
}

export const WORKSPACE_GRADIENTS: WorkspaceGradientPreset[] = [
  {
    id: 'star-night',
    name: '深空星夜',
    preview: 'linear-gradient(135deg, #0b132b, #1c2541)',
    css: 'radial-gradient(circle at 20% 20%, rgba(72, 118, 220, 0.28), transparent 55%), linear-gradient(145deg, #090f20 0%, #131c36 55%, #0c1224 100%)',
  },
  {
    id: 'aurora-mist',
    name: '极光微雾',
    preview: 'linear-gradient(135deg, #0f2930, #1a474f)',
    css: 'radial-gradient(circle at 75% 22%, rgba(79, 209, 197, 0.26), transparent 50%), linear-gradient(145deg, #09181e 0%, #102a33 55%, #0a1b22 100%)',
  },
  {
    id: 'dusk-amber',
    name: '暮色暖金',
    preview: 'linear-gradient(135deg, #2b1b14, #4a2d1d)',
    css: 'radial-gradient(circle at 30% 25%, rgba(246, 173, 85, 0.24), transparent 55%), linear-gradient(145deg, #160e0a 0%, #2a1b13 55%, #18100c 100%)',
  },
  {
    id: 'obsidian-calm',
    name: '曜石静谧',
    preview: 'linear-gradient(135deg, #0d1017, #1c2230)',
    css: 'radial-gradient(circle at 50% 15%, rgba(155, 188, 255, 0.14), transparent 60%), linear-gradient(160deg, #080a0f 0%, #111520 60%, #090c12 100%)',
  },
  {
    id: 'frosted-morning',
    name: '晨曦柔灰',
    preview: 'linear-gradient(135deg, #cfd9e8, #e6ecf5)',
    css: 'radial-gradient(circle at 25% 20%, rgba(147, 197, 253, 0.35), transparent 55%), linear-gradient(145deg, #dce4f0 0%, #eef2f8 60%, #d5deec 100%)',
  },
  {
    id: 'pine-forest',
    name: '松林墨绿',
    preview: 'linear-gradient(135deg, #0e201a, #1b382e)',
    css: 'radial-gradient(circle at 80% 30%, rgba(74, 222, 128, 0.18), transparent 52%), linear-gradient(145deg, #091410 0%, #11261e 55%, #0a1712 100%)',
  },
  {
    id: 'orion-nebula',
    name: '猎户深空',
    preview: 'linear-gradient(135deg, #0b1026, #281e4d)',
    css: 'radial-gradient(ellipse at 22% 18%, rgba(108, 142, 255, 0.24), transparent 52%), radial-gradient(ellipse at 78% 76%, rgba(168, 85, 247, 0.16), transparent 48%), linear-gradient(155deg, #070a18 0%, #0f1530 52%, #090c1a 100%)',
  },
  {
    id: 'aurora-polar',
    name: '极夜极光',
    preview: 'linear-gradient(135deg, #061822, #123c4a)',
    css: 'radial-gradient(ellipse at 65% 15%, rgba(56, 189, 248, 0.22), transparent 48%), radial-gradient(ellipse at 25% 75%, rgba(45, 212, 191, 0.14), transparent 52%), linear-gradient(160deg, #040c14 0%, #091e2c 55%, #050f18 100%)',
  },
  {
    id: 'eclipse-indigo',
    name: '星蚀靛蓝',
    preview: 'linear-gradient(135deg, #080c1c, #182346)',
    css: 'radial-gradient(circle at 50% 35%, rgba(129, 140, 248, 0.2), transparent 54%), linear-gradient(165deg, #050711 0%, #0c1328 55%, #060914 100%)',
  },
];

export function computeThemeCssVars(
  config: Pick<
    WorkbenchConfig,
    'themeId' | 'glassOpacity' | 'glassBlur' | 'iconSize' | 'wallpaperDim' | 'cardRadius' | 'cardShadow' | 'dockShadow' | 'fontScale'
  >,
  workspaceAccentColor?: string,
): Record<string, string> {
  const preset = THEME_PRESETS.find((t) => t.id === config.themeId) ?? THEME_PRESETS[0];
  const opacity = Math.max(25, Math.min(90, config.glassOpacity ?? 48)) / 100;
  const elevatedOpacity = Math.min(0.96, opacity + 0.34);
  const blur = Math.max(4, Math.min(32, config.glassBlur ?? 18));
  const dim = Math.max(0, Math.min(65, config.wallpaperDim ?? 0)) / 100;
  const radius = Math.max(8, Math.min(28, config.cardRadius ?? 18));

  const iconMap: Record<IconSizePreset, { px: string; cell: string }> = {
    compact: { px: '36px', cell: '74px' },
    standard: { px: '48px', cell: '88px' },
    large: { px: '60px', cell: '104px' },
  };
  const iconPreset = iconMap[config.iconSize ?? 'standard'] ?? iconMap.standard;

  const fontMap: Record<FontScalePreset, string> = {
    small: '12px',
    standard: '13px',
    large: '14.5px',
  };
  const fontSize = fontMap[config.fontScale ?? 'standard'] ?? '13px';
  const accent = workspaceAccentColor || preset.accent;

  const isLight = Boolean(preset.isLight);
  const buildShadowCss = (rawPct: number | undefined): string => {
    const pct = Math.max(0, Math.min(100, rawPct ?? 35));
    if (pct === 0) return '0 0 0 transparent';
    const s = pct / 100;
    return isLight
      ? `0 ${Math.round(6 + 12 * s)}px ${Math.round(14 + 28 * s)}px rgba(15, 23, 42, ${(0.22 * s).toFixed(2)}), 0 2px ${Math.round(4 + 6 * s)}px rgba(15, 23, 42, ${(0.12 * s).toFixed(2)})`
      : `0 ${Math.round(6 + 14 * s)}px ${Math.round(14 + 34 * s)}px rgba(2, 4, 12, ${(0.55 * s).toFixed(2)}), 0 2px ${Math.round(4 + 8 * s)}px rgba(2, 4, 12, ${(0.32 * s).toFixed(2)})`;
  };
  const cardShadow = buildShadowCss(config.cardShadow);
  const dockShadow = buildShadowCss(config.dockShadow);

  return {
    '--sw-surface-rgb': preset.surfaceRgb,
    '--sw-surface': `rgba(${preset.surfaceRgb}, ${opacity.toFixed(2)})`,
    '--sw-surface-elevated': `rgba(${preset.elevatedRgb}, ${elevatedOpacity.toFixed(2)})`,
    '--sw-surface-hover': `rgba(${preset.hoverRgb}, 0.44)`,
    '--sw-accent': accent,
    '--sw-accent-contrast': isLight ? '#ffffff' : '#090d16',
    '--sw-accent-soft': preset.accentSoft,
    '--sw-text': preset.text,
    '--sw-text-muted': preset.textMuted,
    '--sw-muted': preset.textMuted,
    '--sw-input-bg': isLight ? 'rgba(255, 255, 255, 0.72)' : 'rgba(8, 12, 24, 0.55)',
    '--sw-panel-inset': isLight ? 'rgba(15, 23, 42, 0.055)' : 'rgba(8, 12, 24, 0.28)',
    '--sw-menu-bg': isLight ? 'rgba(255, 255, 255, 0.98)' : 'rgba(16, 20, 34, 0.97)',
    '--sw-menu-text': isLight ? '#0f172a' : '#eef2fc',
    '--sw-danger': isLight ? '#dc2626' : '#ff7b8a',
    '--sw-label-shadow': isLight ? 'none' : '0 1px 3px rgba(0, 0, 0, 0.72)',
    '--sw-starlight': preset.starlight,
    '--sw-border': preset.border,
    '--sw-border-strong': preset.borderStrong,
    '--sw-hairline': isLight ? 'rgba(15, 23, 42, 0.08)' : 'rgba(255, 255, 255, 0.06)',
    '--sw-specular': isLight
      ? 'inset 0 1px 0 rgba(255, 255, 255, 0.72), inset 0 0 0 1px rgba(255, 255, 255, 0.25)'
      : 'inset 0 1px 0 rgba(255, 255, 255, 0.14), inset 0 0 0 1px rgba(255, 255, 255, 0.03)',
    '--sw-card-sheen': isLight
      ? 'linear-gradient(165deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.04) 45%, transparent 75%)'
      : 'linear-gradient(165deg, rgba(255, 255, 255, 0.065) 0%, rgba(255, 255, 255, 0.015) 38%, transparent 70%)',
    '--sw-shadow-elevated': isLight
      ? '0 24px 60px rgba(15, 23, 42, 0.16), 0 4px 16px rgba(15, 23, 42, 0.08)'
      : '0 24px 64px rgba(2, 4, 12, 0.62), 0 4px 16px rgba(2, 4, 12, 0.36)',
    '--sw-blur': `${blur}px`,
    '--sw-radius': `${radius}px`,
    '--sw-shadow': cardShadow,
    '--sw-dock-shadow': dockShadow,
    '--sw-font-size': fontSize,
    '--sw-wallpaper-dim': `rgba(6, 10, 22, ${dim.toFixed(2)})`,
    '--sw-icon-px': iconPreset.px,
    '--sw-cell-min': iconPreset.cell,
    '--sw-modal-bg': isLight ? '#f6f7f9' : '#1c1e24',
    '--sw-modal-sidebar': isLight ? '#eef0f4' : '#16181d',
    '--sw-modal-card': isLight ? '#ffffff' : '#252830',
    '--sw-modal-card-hover': isLight ? '#f0f3f8' : '#2d313b',
    '--sw-modal-border': isLight ? 'rgba(15, 23, 42, 0.08)' : 'rgba(255, 255, 255, 0.075)',
    '--sw-modal-text': isLight ? '#1e2430' : '#e6e8ee',
    '--sw-modal-sub': isLight ? '#647084' : '#9aa1b2',
  };
}

export function applyThemeToRoot(config: WorkbenchConfig, workspaceAccentColor?: string): void {
  if (typeof document === 'undefined') return;
  const vars = computeThemeCssVars(config, workspaceAccentColor);
  const root = document.documentElement;
  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v);
  }
}
