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
    previewColor: '#3b6ef5',
    surfaceRgb: '238, 241, 246',
    elevatedRgb: '248, 250, 253',
    hoverRgb: '214, 221, 232',
    accent: '#3b6ef5',
    accentSoft: 'rgba(59, 110, 245, 0.15)',
    text: '#161d2e',
    textMuted: 'rgba(42, 54, 78, 0.7)',
    starlight: '#0b1120',
    border: 'rgba(22, 29, 46, 0.12)',
    borderStrong: 'rgba(59, 110, 245, 0.4)',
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

export function computeThemeCssVars(
  config: Pick<
    WorkbenchConfig,
    'themeId' | 'glassOpacity' | 'glassBlur' | 'iconSize' | 'wallpaperDim' | 'cardRadius' | 'fontScale'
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

  return {
    '--sw-surface': `rgba(${preset.surfaceRgb}, ${opacity.toFixed(2)})`,
    '--sw-surface-elevated': `rgba(${preset.elevatedRgb}, ${elevatedOpacity.toFixed(2)})`,
    '--sw-surface-hover': `rgba(${preset.hoverRgb}, 0.44)`,
    '--sw-accent': accent,
    '--sw-accent-soft': preset.accentSoft,
    '--sw-text': preset.text,
    '--sw-text-muted': preset.textMuted,
    '--sw-starlight': preset.starlight,
    '--sw-border': preset.border,
    '--sw-border-strong': preset.borderStrong,
    '--sw-blur': `${blur}px`,
    '--sw-radius': `${radius}px`,
    '--sw-font-size': fontSize,
    '--sw-wallpaper-dim': `rgba(6, 10, 22, ${dim.toFixed(2)})`,
    '--sw-icon-px': iconPreset.px,
    '--sw-cell-min': iconPreset.cell,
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
