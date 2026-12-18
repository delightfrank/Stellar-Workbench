<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import MinimalIcon, { type MinimalIconName } from '@/core/ui/MinimalIcon.vue';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';

const props = defineProps<{
  workspaceId: string;
  widgets: GridWidgetPlacement[];
  itemsByWidget: Record<string, DesktopItem[]>;
  allBoxes: Array<{ id: string; label: string }>;
  formation: 'wings' | 'arc' | 'ring';
  externalHoverBoxId?: string | null;
}>();

const emit = defineEmits<{
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  moveItems: [paths: string[], targetBoxId: string];
  hideItems: [paths: string[]];
  togglePin: [path: string];
}>();

type Formation = 'wings' | 'arc' | 'ring';

const orbBoxes = computed(() =>
  props.widgets.filter((w) => w.pluginId === 'com.stellar.icon-box'),
);

const positions = ref<Record<string, { x: number; y: number }>>({});
const hoveredOrbId = ref<string | null>(null);
const expandedId = ref<string | null>(null);
const orbitAngle = ref(0);
const hoveredSatPath = ref<string | null>(null);
const contextSat = ref<{ item: DesktopItem; x: number; y: number } | null>(null);

function computeFormation(count: number, form: Formation): Array<{ x: number; y: number }> {
  if (count <= 0) return [];
  const out: Array<{ x: number; y: number }> = [];
  if (form === 'wings') {
    const leftCount = Math.ceil(count / 2);
    const rightCount = count - leftCount;
    for (let i = 0; i < leftCount; i += 1) {
      const t = leftCount === 1 ? 0.5 : i / (leftCount - 1);
      const y = 26 + t * 48;
      const x = 15 + Math.sin(t * Math.PI) * 8;
      out.push({ x, y });
    }
    for (let i = 0; i < rightCount; i += 1) {
      const t = rightCount === 1 ? 0.5 : i / (rightCount - 1);
      const y = 26 + t * 48;
      const x = 85 - Math.sin(t * Math.PI) * 8;
      out.push({ x, y });
    }
    return out;
  }
  if (form === 'arc') {
    for (let i = 0; i < count; i += 1) {
      const t = count === 1 ? 0.5 : i / (count - 1);
      const x = 14 + t * 72;
      const y = 68 - Math.sin(t * Math.PI) * 28;
      out.push({ x, y });
    }
    return out;
  }
  // 'ring'
  for (let i = 0; i < count; i += 1) {
    const angle = (i / count) * Math.PI * 2 - Math.PI / 2;
    out.push({
      x: 50 + Math.cos(angle) * 33,
      y: 52 + Math.sin(angle) * 26,
    });
  }
  return out;
}

async function loadPositions(): Promise<void> {
  const saved = await tauriBridge.pluginStorageGet<Record<string, Record<string, { x: number; y: number }>>>(
    'com.stellar.starfield',
    'positions',
  );
  const wsSaved = saved?.[props.workspaceId] ?? {};
  const defaults = computeFormation(orbBoxes.value.length, props.formation);
  const next: Record<string, { x: number; y: number }> = {};
  orbBoxes.value.forEach((w, idx) => {
    next[w.id] = wsSaved[w.id] ?? defaults[idx] ?? { x: 50, y: 50 };
  });
  positions.value = next;
}

async function savePositions(): Promise<void> {
  const saved =
    (await tauriBridge.pluginStorageGet<Record<string, Record<string, { x: number; y: number }>>>(
      'com.stellar.starfield',
      'positions',
    )) ?? {};
  saved[props.workspaceId] = positions.value;
  await tauriBridge.pluginStorageSet('com.stellar.starfield', 'positions', saved);
}

watch(
  () => props.formation,
  () => {
    const defaults = computeFormation(orbBoxes.value.length, props.formation);
    const next: Record<string, { x: number; y: number }> = {};
    orbBoxes.value.forEach((w, idx) => {
      next[w.id] = defaults[idx] ?? { x: 50, y: 50 };
    });
    positions.value = next;
    void savePositions();
  },
);

watch(
  () => [props.workspaceId, orbBoxes.value.length],
  () => {
    void loadPositions();
  },
  { immediate: true },
);

const guideLines = computed(() => {
  const list = orbBoxes.value;
  const lines: Array<{ id: string; x1: number; y1: number; x2: number; y2: number; active: boolean }> = [];
  for (let i = 0; i < list.length - 1; i += 1) {
    const a = list[i];
    const b = list[i + 1];
    const pa = positions.value[a.id];
    const pb = positions.value[b.id];
    if (!pa || !pb) continue;
    const active = hoveredOrbId.value === a.id || hoveredOrbId.value === b.id;
    lines.push({
      id: `${a.id}-${b.id}`,
      x1: pa.x,
      y1: pa.y,
      x2: pb.x,
      y2: pb.y,
      active,
    });
  }
  return lines;
});

function orbSizePx(w: GridWidgetPlacement): number {
  const count = props.itemsByWidget[w.id]?.length ?? 0;
  return Math.min(76, Math.max(62, 60 + Math.floor(count / 3) * 2));
}

// Dragging vs Clicking an Orb
let dragState: {
  id: string;
  startX: number;
  startY: number;
  origPctX: number;
  origPctY: number;
  moved: boolean;
} | null = null;

function onOrbMouseDown(e: MouseEvent, w: GridWidgetPlacement): void {
  if (e.button !== 0) return;
  const pos = positions.value[w.id] ?? { x: 50, y: 50 };
  dragState = {
    id: w.id,
    startX: e.clientX,
    startY: e.clientY,
    origPctX: pos.x,
    origPctY: pos.y,
    moved: false,
  };
  window.addEventListener('mousemove', onOrbMouseMove);
  window.addEventListener('mouseup', onOrbMouseUp);
}

function onOrbMouseMove(e: MouseEvent): void {
  if (!dragState) return;
  const dx = e.clientX - dragState.startX;
  const dy = e.clientY - dragState.startY;
  if (!dragState.moved && Math.hypot(dx, dy) > 5) {
    dragState.moved = true;
  }
  if (!dragState.moved) return;
  const vw = Math.max(1, window.innerWidth);
  const vh = Math.max(1, window.innerHeight);
  const nx = Math.min(92, Math.max(8, dragState.origPctX + (dx / vw) * 100));
  const ny = Math.min(86, Math.max(16, dragState.origPctY + (dy / vh) * 100));
  positions.value = {
    ...positions.value,
    [dragState.id]: { x: nx, y: ny },
  };
}

function onOrbMouseUp(): void {
  window.removeEventListener('mousemove', onOrbMouseMove);
  window.removeEventListener('mouseup', onOrbMouseUp);
  if (!dragState) return;
  const wasMoved = dragState.moved;
  const id = dragState.id;
  dragState = null;
  if (wasMoved) {
    void savePositions();
  } else {
    toggleExpand(id);
  }
}

function toggleExpand(id: string): void {
  contextSat.value = null;
  if (expandedId.value === id) {
    expandedId.value = null;
  } else {
    expandedId.value = id;
    orbitAngle.value = 0;
  }
}

const expandedOrb = computed(() =>
  orbBoxes.value.find((w) => w.id === expandedId.value) ?? null,
);

const expandedCenterPx = computed(() => {
  if (!expandedOrb.value) return { x: 0, y: 0 };
  const pos = positions.value[expandedOrb.value.id] ?? { x: 50, y: 50 };
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const rawX = (pos.x / 100) * vw;
  const rawY = (pos.y / 100) * vh;
  return {
    x: Math.min(Math.max(240, rawX), Math.max(240, vw - 240)),
    y: Math.min(Math.max(185, rawY), Math.max(185, vh - 175)),
  };
});

const TILT_RAD = (-16 * Math.PI) / 180;
const RX = 195;
const RY = 76;

const expandedSatellites = computed(() => {
  if (!expandedOrb.value) return [];
  const items = props.itemsByWidget[expandedOrb.value.id] ?? [];
  const count = items.length;
  if (count === 0) return [];
  const cosT = Math.cos(TILT_RAD);
  const sinT = Math.sin(TILT_RAD);

  return items.map((item, idx) => {
    const theta = (idx / count) * Math.PI * 2 + orbitAngle.value;
    const lx = Math.cos(theta) * RX;
    const ly = Math.sin(theta) * RY;
    const x = lx * cosT - ly * sinT;
    const y = lx * sinT + ly * cosT;
    const depth = Math.sin(theta); // -1 (back) .. +1 (front)
    const isFront = depth >= 0;
    const scale = 0.8 + ((depth + 1) / 2) * 0.34; // 0.80 .. 1.14
    const opacity = isFront ? 1 : 0.72 + ((depth + 1) / 2) * 0.2;
    return { item, x, y, depth, isFront, scale, opacity };
  });
});

function onRingWheel(e: WheelEvent): void {
  if (!expandedId.value) return;
  e.preventDefault();
  orbitAngle.value += e.deltaY > 0 ? 0.36 : -0.36;
}

function isHttpUrl(path: string): boolean {
  return path.startsWith('http://') || path.startsWith('https://');
}

function canRunAsAdmin(item: DesktopItem): boolean {
  if (item.isDir || isHttpUrl(item.path)) return false;
  const ext = (item.extension || '').toLowerCase();
  return ['exe', 'lnk', 'bat', 'cmd', 'ps1', 'msi', 'msc'].includes(ext);
}

function openSatContext(e: MouseEvent, item: DesktopItem): void {
  e.preventDefault();
  e.stopPropagation();
  const x = Math.min(Math.max(8, e.clientX), Math.max(8, window.innerWidth - 190));
  const y = Math.min(Math.max(8, e.clientY), Math.max(8, window.innerHeight - 240));
  contextSat.value = { item, x, y };
}

function onGlobalKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    contextSat.value = null;
    expandedId.value = null;
  }
}

onMounted(() => {
  window.addEventListener('keydown', onGlobalKeydown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
  window.removeEventListener('mousemove', onOrbMouseMove);
  window.removeEventListener('mouseup', onOrbMouseUp);
});
</script>

<template>
  <div class="stellar-orb-field" @click.self="expandedId = null; contextSat = null">
    <!-- Subtle Constellation Guide Lines -->
    <svg class="constellation-guides" viewBox="0 0 100 100" preserveAspectRatio="none">
      <line
        v-for="l in guideLines"
        :key="l.id"
        :x1="l.x1"
        :y1="l.y1"
        :x2="l.x2"
        :y2="l.y2"
        :stroke="l.active ? 'rgba(138, 180, 255, 0.48)' : 'rgba(138, 180, 255, 0.13)'"
        stroke-width="0.16"
        stroke-dasharray="0.6 0.8"
      />
    </svg>

    <!-- Floating 3D Star Orbs -->
    <div
      v-for="w in orbBoxes"
      :key="w.id"
      class="star-orb-wrap"
      :class="{
        'is-dimmed': expandedId !== null && expandedId !== w.id,
        'is-expanded-hidden': expandedId === w.id,
        'is-drag-over': externalHoverBoxId === w.id,
      }"
      :data-drop-box="w.id"
      :style="{
        left: `${positions[w.id]?.x ?? 50}%`,
        top: `${positions[w.id]?.y ?? 50}%`,
      }"
      @mouseenter="hoveredOrbId = w.id"
      @mouseleave="hoveredOrbId = null"
      @mousedown.stop="onOrbMouseDown($event, w)"
    >
      <div
        class="star-orb-sphere"
        :class="{ 'is-inbox': w.isInbox }"
        :style="{
          width: `${orbSizePx(w)}px`,
          height: `${orbSizePx(w)}px`,
          '--orb-accent': w.accentColor || (w.isInbox ? '#e8c98a' : '#8ab4ff'),
        }"
      >
        <div class="orb-tilted-halo" />
        <MinimalIcon
          :name="((w.boxIcon && w.boxIcon !== 'dot' ? w.boxIcon : w.isInbox ? 'inbox' : 'sparkle') as MinimalIconName)"
          :size="22"
          class="orb-center-icon"
        />
      </div>
      <div class="orb-caption">
        <span class="orb-name">{{ w.title }}</span>
        <span class="orb-count">{{ (itemsByWidget[w.id] ?? []).length }}</span>
      </div>
    </div>

    <!-- Expanded 3D Tilted Saturn Ring Overlay -->
    <div
      v-if="expandedOrb"
      class="saturn-ring-stage"
      :style="{ left: `${expandedCenterPx.x}px`, top: `${expandedCenterPx.y}px` }"
      @wheel.prevent="onRingWheel"
      @click.stop
    >
      <!-- Layer 1: Back Arc + Back Satellites (Behind Sphere) -->
      <svg class="saturn-svg saturn-back-svg" viewBox="-230 -115 460 230">
        <path
          d="M -195 0 A 195 76 0 0 1 195 0"
          transform="rotate(-16)"
          fill="none"
          stroke="rgba(138, 180, 255, 0.25)"
          stroke-width="1.4"
          stroke-dasharray="4 4"
        />
      </svg>
      <button
        v-for="s in expandedSatellites.filter((x) => !x.isFront)"
        :key="s.item.path"
        type="button"
        class="saturn-sat is-back"
        :class="{ 'is-hovered': hoveredSatPath === s.item.path }"
        :style="{
          transform: `translate(calc(-50% + ${s.x}px), calc(-50% + ${s.y}px)) scale(${hoveredSatPath === s.item.path ? 1.16 : s.scale})`,
          opacity: hoveredSatPath === s.item.path ? 1 : s.opacity,
          zIndex: hoveredSatPath === s.item.path ? 35 : 3,
        }"
        :title="`${s.item.alias || s.item.name}\n${s.item.path}`"
        @mouseenter="hoveredSatPath = s.item.path"
        @mouseleave="hoveredSatPath = null"
        @click.stop="emit('launch', s.item.path, false)"
        @contextmenu.prevent.stop="openSatContext($event, s.item)"
      >
        <img v-if="s.item.iconDataUrl" class="sat-img" :src="s.item.iconDataUrl" :alt="s.item.name" />
        <span v-else class="sat-glyph">{{ s.item.isDir ? '📁' : '📄' }}</span>
        <span class="sat-label">{{ s.item.alias || s.item.name }}</span>
      </button>

      <!-- Layer 2: Central 3D Glowing Star Sphere -->
      <button
        type="button"
        class="saturn-center-orb"
        :style="{ '--orb-accent': expandedOrb.accentColor || (expandedOrb.isInbox ? '#e8c98a' : '#8ab4ff') }"
        title="点击收起星环"
        @click.stop="expandedId = null"
      >
        <MinimalIcon
          :name="((expandedOrb.boxIcon && expandedOrb.boxIcon !== 'dot' ? expandedOrb.boxIcon : expandedOrb.isInbox ? 'inbox' : 'sparkle') as MinimalIconName)"
          :size="28"
        />
        <span class="center-orb-title">{{ expandedOrb.title }}</span>
      </button>

      <!-- Layer 3: Front Arc + Front Satellites (In Front of Sphere Shadow Line) -->
      <svg class="saturn-svg saturn-front-svg" viewBox="-230 -115 460 230">
        <defs>
          <linearGradient id="saturnFrontGrad" x1="0%" y1="0%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="rgba(138, 180, 255, 0.35)" />
            <stop offset="50%" stop-color="rgba(232, 201, 138, 0.85)" />
            <stop offset="100%" stop-color="rgba(138, 180, 255, 0.35)" />
          </linearGradient>
        </defs>
        <path
          d="M 195 0 A 195 76 0 0 1 -195 0"
          transform="rotate(-16)"
          fill="none"
          stroke="url(#saturnFrontGrad)"
          stroke-width="2"
        />
      </svg>
      <button
        v-for="s in expandedSatellites.filter((x) => x.isFront)"
        :key="s.item.path"
        type="button"
        class="saturn-sat is-front"
        :class="{ 'is-hovered': hoveredSatPath === s.item.path }"
        :style="{
          transform: `translate(calc(-50% + ${s.x}px), calc(-50% + ${s.y}px)) scale(${hoveredSatPath === s.item.path ? 1.18 : s.scale})`,
          zIndex: hoveredSatPath === s.item.path ? 35 : 22,
        }"
        :title="`${s.item.alias || s.item.name}\n${s.item.path}`"
        @mouseenter="hoveredSatPath = s.item.path"
        @mouseleave="hoveredSatPath = null"
        @click.stop="emit('launch', s.item.path, false)"
        @contextmenu.prevent.stop="openSatContext($event, s.item)"
      >
        <img v-if="s.item.iconDataUrl" class="sat-img" :src="s.item.iconDataUrl" :alt="s.item.name" />
        <span v-else class="sat-glyph">{{ s.item.isDir ? '📁' : '📄' }}</span>
        <span class="sat-label">{{ s.item.alias || s.item.name }}</span>
      </button>

      <div v-if="(itemsByWidget[expandedOrb.id]?.length ?? 0) > 6" class="saturn-hint">
        滚轮可 3D 旋转星环 · 共 {{ itemsByWidget[expandedOrb.id]?.length ?? 0 }} 项
      </div>
    </div>

    <!-- Satellite Context Menu -->
    <Teleport to="body">
      <div
        v-if="contextSat"
        class="stellar-context-menu"
        :style="{ left: `${contextSat.x}px`, top: `${contextSat.y}px`, zIndex: 240 }"
        @mousedown.stop
        @click.stop
      >
        <button type="button" @click="emit('launch', contextSat.item.path, false); contextSat = null">
          打开
        </button>
        <button
          v-if="canRunAsAdmin(contextSat.item)"
          type="button"
          @click="emit('launch', contextSat.item.path, true); contextSat = null"
        >
          以管理员身份运行
        </button>
        <button
          v-if="!isHttpUrl(contextSat.item.path)"
          type="button"
          @click="emit('reveal', contextSat.item.path); contextSat = null"
        >
          打开所在位置
        </button>
        <button type="button" @click="emit('togglePin', contextSat.item.path); contextSat = null">
          固定 / 取消高频星轨
        </button>
        <div class="ctx-divider" />
        <button
          v-for="b in allBoxes.filter((x) => x.id !== expandedId)"
          :key="b.id"
          type="button"
          @click="emit('moveItems', [contextSat.item.path], b.id); contextSat = null"
        >
          移至「{{ b.label }}」
        </button>
        <button
          type="button"
          class="danger-item"
          @click="emit('hideItems', [contextSat.item.path]); contextSat = null"
        >
          从工作台隐藏
        </button>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.stellar-orb-field {
  position: relative;
  width: 100%;
  height: calc(100vh - 180px);
  min-height: 420px;
}

.constellation-guides {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  pointer-events: none;
  z-index: 1;
}

.star-orb-wrap {
  position: fixed;
  transform: translate(-50%, -50%);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  cursor: grab;
  z-index: 8;
  transition: opacity 200ms ease, transform 220ms cubic-bezier(0.22, 1, 0.36, 1);
  user-select: none;
}

.star-orb-wrap:active {
  cursor: grabbing;
}

.star-orb-wrap:hover {
  z-index: 15;
}

.star-orb-wrap.is-dimmed {
  opacity: 0.26;
  transform: translate(-50%, -50%) scale(0.86);
}

.star-orb-wrap.is-expanded-hidden {
  opacity: 0;
  pointer-events: none;
}

.star-orb-sphere {
  position: relative;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #f8fbff;
  background:
    radial-gradient(circle at 30% 28%, rgba(255, 255, 255, 0.55), transparent 36%),
    radial-gradient(circle at 72% 76%, rgba(4, 8, 18, 0.86), transparent 58%),
    radial-gradient(circle at 45% 45%, var(--orb-accent, #8ab4ff), rgba(14, 22, 46, 0.92));
  border: 1px solid rgba(255, 255, 255, 0.28);
  box-shadow:
    inset -6px -8px 16px rgba(4, 8, 18, 0.72),
    0 0 24px color-mix(in srgb, var(--orb-accent, #8ab4ff) 42%, transparent);
  transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 200ms ease;
}

.star-orb-wrap:hover .star-orb-sphere,
.star-orb-wrap.is-drag-over .star-orb-sphere {
  transform: scale(1.22);
  box-shadow:
    inset -6px -8px 16px rgba(4, 8, 18, 0.72),
    0 0 36px color-mix(in srgb, var(--orb-accent, #8ab4ff) 72%, transparent);
}

.orb-tilted-halo {
  position: absolute;
  width: 148%;
  height: 148%;
  border-radius: 50%;
  border: 1px solid rgba(232, 201, 138, 0.32);
  transform: rotate(-16deg) scaleY(0.36);
  pointer-events: none;
}

.orb-caption {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 9px;
  border-radius: 999px;
  background: rgba(10, 15, 28, 0.68);
  border: 1px solid rgba(138, 180, 255, 0.22);
  font-size: 11.5px;
  color: #e8eefc;
  backdrop-filter: blur(8px);
}

.orb-count {
  color: #e8c98a;
  font-size: 10.5px;
  font-weight: 600;
}

/* 3D Saturn Ring Expanded Stage */
.saturn-ring-stage {
  position: fixed;
  width: 0;
  height: 0;
  z-index: 40;
}

.saturn-svg {
  position: absolute;
  left: -230px;
  top: -115px;
  width: 460px;
  height: 230px;
  pointer-events: none;
}

.saturn-back-svg {
  z-index: 2;
}

.saturn-front-svg {
  z-index: 20;
}

.saturn-center-orb {
  position: absolute;
  left: 0;
  top: 0;
  transform: translate(-50%, -50%);
  width: 96px;
  height: 96px;
  border-radius: 50%;
  z-index: 10;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  color: #fff;
  cursor: pointer;
  background:
    radial-gradient(circle at 28% 26%, rgba(255, 255, 255, 0.6), transparent 36%),
    radial-gradient(circle at 74% 78%, rgba(4, 8, 18, 0.88), transparent 58%),
    radial-gradient(circle at 45% 45%, var(--orb-accent, #8ab4ff), rgba(14, 22, 46, 0.94));
  border: 1px solid rgba(232, 201, 138, 0.55);
  box-shadow:
    inset -8px -10px 20px rgba(4, 8, 18, 0.78),
    0 0 42px color-mix(in srgb, var(--orb-accent, #8ab4ff) 62%, transparent);
}

.center-orb-title {
  font-size: 11px;
  font-weight: 600;
  max-width: 76px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.saturn-sat {
  position: absolute;
  left: 0;
  top: 0;
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: 1px solid rgba(138, 180, 255, 0.35);
  background: rgba(14, 20, 38, 0.88);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.42);
  transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), opacity 180ms ease, border-color 150ms ease;
}

.saturn-sat:hover,
.saturn-sat.is-hovered {
  border-color: #e8c98a;
  box-shadow: 0 0 18px rgba(138, 180, 255, 0.48);
}

.sat-img {
  width: 26px;
  height: 26px;
  object-fit: contain;
}

.sat-glyph {
  font-size: 18px;
}

.sat-label {
  position: absolute;
  top: 47px;
  left: 50%;
  transform: translateX(-50%);
  max-width: 84px;
  padding: 1px 6px;
  border-radius: 6px;
  background: rgba(8, 12, 24, 0.78);
  color: #eef4ff;
  font-size: 10.5px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  pointer-events: none;
}

.saturn-hint {
  position: absolute;
  left: 0;
  top: 122px;
  transform: translateX(-50%);
  white-space: nowrap;
  font-size: 11px;
  color: rgba(232, 201, 138, 0.85);
  background: rgba(8, 12, 24, 0.72);
  padding: 3px 10px;
  border-radius: 999px;
  pointer-events: none;
}
</style>
