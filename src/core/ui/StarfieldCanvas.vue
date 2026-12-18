<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { useWorkbenchVisible } from '@/core/ui/useWindowVisibility';

const props = defineProps<{
  enabled: boolean;
  intensity: number;
  immersive: boolean;
  isLightTheme: boolean;
}>();

const canvasRef = ref<HTMLCanvasElement | null>(null);
const workbenchVisible = useWorkbenchVisible();

interface Star {
  x: number;
  y: number;
  r: number;
  depth: number;
  baseAlpha: number;
  speed: number;
  phase: number;
  color: string;
}

interface ShootingStar {
  x: number;
  y: number;
  vx: number;
  vy: number;
  len: number;
  life: number;
  maxLife: number;
}

const DARK_STAR_COLORS = ['226, 236, 255', '175, 212, 255', '255, 236, 198', '205, 195, 255'];
const LIGHT_STAR_COLORS = ['100, 125, 175', '135, 155, 200', '180, 145, 95'];

let rafId: number | null = null;
let stars: Star[] = [];
let shootingStars: ShootingStar[] = [];
let width = 0;
let height = 0;
let lastFrameMs = 0;
let nextMeteorAt = 0;
let mouseTargetX = 0;
let mouseTargetY = 0;
let mouseX = 0;
let mouseY = 0;

function initStars(): void {
  const count = 75;
  const palette = props.isLightTheme ? LIGHT_STAR_COLORS : DARK_STAR_COLORS;
  stars = Array.from({ length: count }, (_, i) => {
    const depth = i % 3 === 0 ? 1.0 : i % 3 === 1 ? 0.65 : 0.35;
    return {
      x: Math.random() * width,
      y: Math.random() * height,
      r: depth * 1.15 + 0.35,
      depth,
      baseAlpha: 0.22 + depth * 0.52,
      speed: 0.6 + Math.random() * 1.4,
      phase: Math.random() * Math.PI * 2,
      color: palette[i % palette.length],
    };
  });
}

function resizeCanvas(): void {
  const canvas = canvasRef.value;
  if (!canvas) return;
  const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
  width = window.innerWidth;
  height = window.innerHeight;
  canvas.width = Math.floor(width * dpr);
  canvas.height = Math.floor(height * dpr);
  const ctx = canvas.getContext('2d');
  if (ctx) {
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }
  initStars();
}

function spawnMeteor(now: number): void {
  const startX = width * (0.15 + Math.random() * 0.7);
  const startY = height * (0.04 + Math.random() * 0.35);
  const angle = Math.PI * (0.14 + Math.random() * 0.12);
  const speed = 9 + Math.random() * 5;
  shootingStars.push({
    x: startX,
    y: startY,
    vx: Math.cos(angle) * speed,
    vy: Math.sin(angle) * speed,
    len: 75 + Math.random() * 55,
    life: 0,
    maxLife: 26 + Math.floor(Math.random() * 12),
  });
  const interval = props.immersive ? 7000 + Math.random() * 7000 : 10000 + Math.random() * 12000;
  nextMeteorAt = now + interval;
}

function drawFrame(now: number): void {
  if (!props.enabled || props.intensity <= 0 || !workbenchVisible.value) {
    rafId = null;
    return;
  }
  rafId = requestAnimationFrame(drawFrame);
  if (now - lastFrameMs < 42) return; // ~24fps cap
  lastFrameMs = now;

  const canvas = canvasRef.value;
  const ctx = canvas?.getContext('2d');
  if (!canvas || !ctx || width <= 0 || height <= 0) return;

  ctx.clearRect(0, 0, width, height);

  const strength = Math.max(0, Math.min(1, props.intensity / 100)) * (props.immersive ? 1.25 : 1);
  mouseX += (mouseTargetX - mouseX) * 0.08;
  mouseY += (mouseTargetY - mouseY) * 0.08;

  // 1. Soft Nebula Drift
  const t = now * 0.00015;
  const n1x = width * (0.28 + Math.sin(t) * 0.05) + mouseX * 1.5;
  const n1y = height * (0.24 + Math.cos(t * 0.8) * 0.04) + mouseY * 1.5;
  const g1 = ctx.createRadialGradient(n1x, n1y, 0, n1x, n1y, width * 0.42);
  if (props.isLightTheme) {
    g1.addColorStop(0, `rgba(120, 165, 235, ${0.08 * strength})`);
    g1.addColorStop(1, 'rgba(120, 165, 235, 0)');
  } else {
    g1.addColorStop(0, `rgba(92, 138, 255, ${0.09 * strength})`);
    g1.addColorStop(1, 'rgba(92, 138, 255, 0)');
  }
  ctx.fillStyle = g1;
  ctx.fillRect(0, 0, width, height);

  const n2x = width * (0.76 + Math.cos(t * 0.7) * 0.05) - mouseX * 1.2;
  const n2y = height * (0.72 + Math.sin(t * 0.9) * 0.04) - mouseY * 1.2;
  const g2 = ctx.createRadialGradient(n2x, n2y, 0, n2x, n2y, width * 0.38);
  if (props.isLightTheme) {
    g2.addColorStop(0, `rgba(170, 145, 225, ${0.06 * strength})`);
    g2.addColorStop(1, 'rgba(170, 145, 225, 0)');
  } else {
    g2.addColorStop(0, `rgba(125, 95, 240, ${0.075 * strength})`);
    g2.addColorStop(1, 'rgba(125, 95, 240, 0)');
  }
  ctx.fillStyle = g2;
  ctx.fillRect(0, 0, width, height);

  // 2. Twinkling Stars
  const sec = now * 0.001;
  for (const s of stars) {
    const twinkle = 0.55 + 0.45 * Math.sin(sec * s.speed + s.phase);
    const alpha = Math.min(0.95, s.baseAlpha * twinkle * strength);
    const sx = s.x + mouseX * s.depth * 4;
    const sy = s.y + mouseY * s.depth * 4;
    ctx.beginPath();
    ctx.arc(sx, sy, s.r, 0, Math.PI * 2);
    ctx.fillStyle = `rgba(${s.color}, ${alpha})`;
    ctx.fill();
  }

  // 3. Occasional Shooting Stars
  if (nextMeteorAt === 0) {
    nextMeteorAt = now + 4500;
  } else if (now >= nextMeteorAt && shootingStars.length < 2) {
    spawnMeteor(now);
  }

  for (let i = shootingStars.length - 1; i >= 0; i -= 1) {
    const m = shootingStars[i];
    m.x += m.vx;
    m.y += m.vy;
    m.life += 1;
    const progress = m.life / m.maxLife;
    const alpha = Math.sin(progress * Math.PI) * 0.85 * Math.min(1.1, strength);
    const norm = Math.hypot(m.vx, m.vy) || 1;
    const tailX = m.x - (m.vx / norm) * m.len;
    const tailY = m.y - (m.vy / norm) * m.len;

    const grad = ctx.createLinearGradient(m.x, m.y, tailX, tailY);
    const headColor = props.isLightTheme ? `rgba(70, 115, 210, ${alpha})` : `rgba(220, 238, 255, ${alpha})`;
    const tailColor = props.isLightTheme ? 'rgba(70, 115, 210, 0)' : 'rgba(138, 180, 255, 0)';
    grad.addColorStop(0, headColor);
    grad.addColorStop(1, tailColor);

    ctx.strokeStyle = grad;
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.moveTo(m.x, m.y);
    ctx.lineTo(tailX, tailY);
    ctx.stroke();

    if (m.life >= m.maxLife) {
      shootingStars.splice(i, 1);
    }
  }
}

function syncLoop(): void {
  const shouldRun = props.enabled && props.intensity > 0 && workbenchVisible.value;
  if (shouldRun && rafId === null) {
    lastFrameMs = 0;
    rafId = requestAnimationFrame(drawFrame);
  } else if (!shouldRun && rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
    const ctx = canvasRef.value?.getContext('2d');
    if (ctx) ctx.clearRect(0, 0, width, height);
  }
}

function onMouseMove(e: MouseEvent): void {
  if (!props.enabled || !workbenchVisible.value || width <= 0 || height <= 0) return;
  mouseTargetX = (e.clientX / width - 0.5) * 2;
  mouseTargetY = (e.clientY / height - 0.5) * 2;
}

watch(
  [() => props.enabled, () => props.intensity, () => props.isLightTheme, workbenchVisible],
  () => {
    initStars();
    syncLoop();
  },
);

onMounted(() => {
  resizeCanvas();
  window.addEventListener('resize', resizeCanvas, { passive: true });
  window.addEventListener('mousemove', onMouseMove, { passive: true });
  syncLoop();
});

onUnmounted(() => {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  window.removeEventListener('resize', resizeCanvas);
  window.removeEventListener('mousemove', onMouseMove);
});
</script>

<template>
  <canvas v-show="enabled && intensity > 0" ref="canvasRef" class="starfield-canvas" />
</template>

<style scoped>
.starfield-canvas {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  pointer-events: none;
  z-index: 0;
}
</style>
