export interface MoonPhaseInfo {
  phase: number;
  name: string;
  emoji: string;
  illumination: number;
}

const SYNODIC_MONTH_DAYS = 29.53058867;
const REF_NEW_MOON_MS = Date.UTC(2000, 0, 6, 18, 14, 0);

/**
 * Computes the current lunar phase using synodic month astronomical math (offline).
 */
export function getMoonPhaseInfo(date: Date = new Date()): MoonPhaseInfo {
  const daysSinceRef = (date.getTime() - REF_NEW_MOON_MS) / 86_400_000;
  const rawPhase = ((daysSinceRef % SYNODIC_MONTH_DAYS) + SYNODIC_MONTH_DAYS) % SYNODIC_MONTH_DAYS;
  const phase = rawPhase / SYNODIC_MONTH_DAYS; // 0..1
  const illumination = Math.round(((1 - Math.cos(phase * Math.PI * 2)) / 2) * 100);

  if (phase < 0.03 || phase >= 0.97) {
    return { phase, name: '新月', emoji: '🌑', illumination };
  }
  if (phase < 0.22) {
    return { phase, name: '蛾眉月', emoji: '🌒', illumination };
  }
  if (phase < 0.28) {
    return { phase, name: '上弦月', emoji: '🌓', illumination };
  }
  if (phase < 0.47) {
    return { phase, name: '盈凸月', emoji: '🌔', illumination };
  }
  if (phase < 0.53) {
    return { phase, name: '满月', emoji: '🌕', illumination };
  }
  if (phase < 0.72) {
    return { phase, name: '亏凸月', emoji: '🌖', illumination };
  }
  if (phase < 0.78) {
    return { phase, name: '下弦月', emoji: '🌗', illumination };
  }
  return { phase, name: '残月', emoji: '🌘', illumination };
}
