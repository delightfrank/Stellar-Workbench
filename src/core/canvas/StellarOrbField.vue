<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { tauriBridge } from '@/core/tauri-bridge';
import jupiterImg from '@/assets/planets/jupiter.png';
import marsImg from '@/assets/planets/mars.png';
import venusImg from '@/assets/planets/venus.png';
import neptuneImg from '@/assets/planets/neptune.png';
import saturnImg from '@/assets/planets/saturn.png';
import moonImg from '@/assets/planets/moon.png';
import type { DesktopItem, GridWidgetPlacement } from '@/core/plugin-host/types';
import type { BoxSortMode } from '@/core/workspace/reconciler';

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
  deleteBox: [widgetId: string];
  renameBox: [widgetId: string, title: string];
  sortBox: [widgetId: string, mode: BoxSortMode];
  autoRouteInbox: [];
}>();

type Formation = 'wings' | 'arc' | 'ring';
type PlanetId = 'jupiter' | 'venus' | 'mars' | 'neptune' | 'saturn' | 'moon';

const PLANET_CHOICES: Array<{ id: PlanetId; name: string; src: string }> = [
  { id: 'jupiter', name: '木星', src: jupiterImg },
  { id: 'venus', name: '金星', src: venusImg },
  { id: 'mars', name: '火星', src: marsImg },
  { id: 'neptune', name: '海王星', src: neptuneImg },
  { id: 'saturn', name: '土星', src: saturnImg },
  { id: 'moon', name: '月球', src: moonImg },
];
const PLANET_POOL = [jupiterImg, venusImg, marsImg, neptuneImg, saturnImg];
const planetOverrides = ref<Record<string, PlanetId>>({});

const orbBoxes = computed(() =>
  props.widgets.filter((w) => w.pluginId === 'com.stellar.icon-box'),
);

function planetForBox(w: GridWidgetPlacement, idx: number): string {
  const override = planetOverrides.value[w.id];
  if (override) {
    const found = PLANET_CHOICES.find((p) => p.id === override);
    if (found) return found.src;
  }
  if (w.isInbox) return moonImg;
  return PLANET_POOL[idx % PLANET_POOL.length];
}

const positions = ref<Record<string, { x: number; y: number }>>({});
const hoveredOrbId = ref<string | null>(null);
const expandedId = ref<string | null>(null);
const currentPage = ref(0);
const orbitAngle = ref(0);
const hoveredSatPath = ref<string | null>(null);
const contextSat = ref<{ item: DesktopItem; x: number; y: number } | null>(null);
const orbContext = ref<{ widget: GridWidgetPlacement; x: number; y: number } | null>(null);
const renameModal = ref<{ widgetId: string; draft: string } | null>(null);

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
  const savedPlanets = await tauriBridge.pluginStorageGet<Record<string, PlanetId>>(
    'com.stellar.starfield',
    'planets',
  );
  if (savedPlanets) {
    planetOverrides.value = savedPlanets;
  }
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
  return Math.min(80, Math.max(66, 64 + Math.floor(count / 3) * 2));
}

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
    currentPage.value = 0;
    orbitAngle.value = 0;
  }
}

const expandedOrbIndex = computed(() =>
  orbBoxes.value.findIndex((w) => w.id === expandedId.value),
);

const expandedOrb = computed(() =>
  expandedOrbIndex.value >= 0 ? orbBoxes.value[expandedOrbIndex.value] : null,
);

const expandedCenterPx = computed(() => {
  if (!expandedOrb.value) return { x: 0, y: 0 };
  const pos = positions.value[expandedOrb.value.id] ?? { x: 50, y: 50 };
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  const rawX = (pos.x / 100) * vw;
  const rawY = (pos.y / 100) * vh;
  return {
    x: Math.min(Math.max(280, rawX), Math.max(280, vw - 280)),
    y: Math.min(Math.max(200, rawY), Math.max(200, vh - 190)),
  };
});

const VISIBLE_SLOTS = 6;
const TILT_RAD = (-16 * Math.PI) / 180;
const RX = 235;
const RY = 94;

const expandedTotalItems = computed(() =>
  expandedOrb.value ? (props.itemsByWidget[expandedOrb.value.id]?.length ?? 0) : 0,
);

const totalPages = computed(() =>
  Math.max(1, Math.ceil(expandedTotalItems.value / VISIBLE_SLOTS)),
);

const pageRangeStart = computed(() =>
  expandedTotalItems.value === 0 ? 0 : currentPage.value * VISIBLE_SLOTS + 1,
);

const pageRangeEnd = computed(() =>
  Math.min(expandedTotalItems.value, (currentPage.value + 1) * VISIBLE_SLOTS),
);

const expandedSatellites = computed(() => {
  if (!expandedOrb.value) return [];
  const allItems = props.itemsByWidget[expandedOrb.value.id] ?? [];
  const total = allItems.length;
  if (total === 0) return [];

  const start = currentPage.value * VISIBLE_SLOTS;
  const pageItems = allItems.slice(start, start + VISIBLE_SLOTS);
  const showCount = pageItems.length;
  const cosT = Math.cos(TILT_RAD);
  const sinT = Math.sin(TILT_RAD);

  return pageItems.map((item, i) => {
    const theta = (i / showCount) * Math.PI * 2 + orbitAngle.value;
    const lx = Math.cos(theta) * RX;
    const ly = Math.sin(theta) * RY;
    const x = lx * cosT - ly * sinT;
    const y = lx * sinT + ly * cosT;
    const depth = Math.sin(theta);
    const isFront = depth >= 0;
    const scale = 0.82 + ((depth + 1) / 2) * 0.34;
    const opacity = isFront ? 1 : 0.78 + ((depth + 1) / 2) * 0.18;
    return { item, x, y, depth, isFront, scale, opacity };
  });
});

function stepRing(delta: number): void {
  const pages = totalPages.value;
  if (pages <= 1) {
    orbitAngle.value += delta * 0.45;
    return;
  }
  currentPage.value = (((currentPage.value + delta) % pages) + pages) % pages;
  orbitAngle.value += delta * 0.45;
}

let lastWheelAt = 0;
function onRingWheel(e: WheelEvent): void {
  if (!expandedId.value) return;
  e.preventDefault();
  const now = Date.now();
  if (now - lastWheelAt < 180) return;
  lastWheelAt = now;
  stepRing(e.deltaY > 0 ? 1 : -1);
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
  orbContext.value = null;
  const x = Math.min(Math.max(8, e.clientX), Math.max(8, window.innerWidth - 190));
  const y = Math.min(Math.max(8, e.clientY), Math.max(8, window.innerHeight - 240));
  contextSat.value = { item, x, y };
}

function openOrbContext(e: MouseEvent, w: GridWidgetPlacement): void {
  e.preventDefault();
  e.stopPropagation();
  contextSat.value = null;
  const x = Math.min(Math.max(8, e.clientX), Math.max(8, window.innerWidth - 210));
  const y = Math.min(Math.max(8, e.clientY), Math.max(8, window.innerHeight - 290));
  orbContext.value = { widget: w, x, y };
}

async function setPlanetSprite(widgetId: string, planetId: PlanetId): Promise<void> {
  planetOverrides.value = { ...planetOverrides.value, [widgetId]: planetId };
  await tauriBridge.pluginStorageSet('com.stellar.starfield', 'planets', planetOverrides.value);
}

function commitOrbRename(): void {
  if (!renameModal.value) return;
  const title = renameModal.value.draft.trim();
  if (title) {
    emit('renameBox', renameModal.value.widgetId, title);
  }
  renameModal.value = null;
}

function onGlobalMouseDown(e: MouseEvent): void {
  const target = e.target as HTMLElement | null;
  if (!target?.closest('.stellar-context-menu')) {
    contextSat.value = null;
    orbContext.value = null;
  }
}

function onGlobalBlur(): void {
  contextSat.value = null;
  orbContext.value = null;
}

function onGlobalKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') {
    contextSat.value = null;
    orbContext.value = null;
    renameModal.value = null;
    expandedId.value = null;
  }
}

onMounted(() => {
  window.addEventListener('keydown', onGlobalKeydown);
  window.addEventListener('mousedown', onGlobalMouseDown, { capture: true });
  window.addEventListener('blur', onGlobalBlur);
});

onUnmounted(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
  window.removeEventListener('mousedown', onGlobalMouseDown, { capture: true });
  window.removeEventListener('blur', onGlobalBlur);
  window.removeEventListener('mousemove', onOrbMouseMove);
  window.removeEventListener('mouseup', onOrbMouseUp);
});
</script>

<template>
  <div class="stellar-orb-field" @click.self="expandedId = null; contextSat = null">
    <!-- Apple-Astronomy Style Vector Astrolabe Backdrop -->
    <svg class="astrolabe-backdrop" viewBox="0 0 100 100" preserveAspectRatio="none">
      <circle cx="50" cy="52" r="24" fill="none" stroke="rgba(165, 200, 255, 0.1)" stroke-width="0.12" />
      <circle cx="50" cy="52" r="38" fill="none" stroke="rgba(165, 200, 255, 0.08)" stroke-width="0.12" stroke-dasharray="0.5 0.9" />
      <circle cx="50" cy="52" r="54" fill="none" stroke="rgba(232, 201, 138, 0.07)" stroke-width="0.1" />
      <line
        v-for="l in guideLines"
        :key="l.id"
        :x1="l.x1"
        :y1="l.y1"
        :x2="l.x2"
        :y2="l.y2"
        :stroke="l.active ? 'rgba(138, 180, 255, 0.42)' : 'rgba(138, 180, 255, 0.11)'"
        stroke-width="0.14"
        stroke-dasharray="0.5 0.7"
      />
    </svg>

    <!-- Photorealistic Floating Planet Orbs -->
    <div
      v-for="(w, idx) in orbBoxes"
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
      @contextmenu.prevent.stop="openOrbContext($event, w)"
    >
      <div
        class="planet-orb-shell"
        :style="{ width: `${orbSizePx(w)}px`, height: `${orbSizePx(w)}px` }"
      >
        <img class="planet-img" :src="planetForBox(w, idx)" :alt="w.title" draggable="false" />
        <div class="orb-tilted-halo" />
      </div>
      <div class="orb-caption">
        <span class="orb-name">{{ w.title }}</span>
        <span class="orb-count">· {{ (itemsByWidget[w.id] ?? []).length }}</span>
      </div>
    </div>

    <!-- Expanded 3D Tilted Saturn Ring (Strict 6-Slot Zero-Overlap) -->
    <Transition name="saturn-bloom">
      <div
        v-if="expandedOrb"
        class="saturn-ring-stage"
        :style="{ left: `${expandedCenterPx.x}px`, top: `${expandedCenterPx.y}px` }"
        @wheel.prevent="onRingWheel"
        @click.stop
      >
        <!-- Layer 1: Back Arc + Back Satellites (Behind Planet) -->
        <svg class="saturn-svg saturn-back-svg" viewBox="-275 -135 550 270">
          <path
            d="M -235 0 A 235 94 0 0 1 235 0"
            transform="rotate(-16)"
            fill="none"
            stroke="rgba(165, 200, 255, 0.24)"
            stroke-width="1.3"
            stroke-dasharray="4 4"
          />
        </svg>
        <TransitionGroup name="sat-fade">
          <button
            v-for="s in expandedSatellites.filter((x) => !x.isFront)"
            :key="s.item.path"
            type="button"
            class="saturn-sat is-back"
            :class="{ 'is-hovered': hoveredSatPath === s.item.path }"
            :style="{
              transform: `translate(calc(-50% + ${s.x}px), calc(-50% + ${s.y}px)) scale(${hoveredSatPath === s.item.path ? 1.18 : s.scale})`,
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
        </TransitionGroup>

        <!-- Layer 2: Central Photorealistic Planet -->
        <button
          type="button"
          class="saturn-center-orb"
          title="点击收起星环 · 右键管理星球"
          @click.stop="expandedId = null"
          @contextmenu.prevent.stop="openOrbContext($event, expandedOrb)"
        >
          <img
            class="planet-img"
            :src="planetForBox(expandedOrb, expandedOrbIndex)"
            :alt="expandedOrb.title"
            draggable="false"
          />
          <span class="center-orb-title">{{ expandedOrb.title }}</span>
        </button>

        <!-- Layer 3: Front Arc + Front Satellites (In Front of Planet Shadow Line) -->
        <svg class="saturn-svg saturn-front-svg" viewBox="-275 -135 550 270">
          <defs>
            <linearGradient id="saturnFrontGrad" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stop-color="rgba(138, 180, 255, 0.35)" />
              <stop offset="50%" stop-color="rgba(232, 201, 138, 0.88)" />
              <stop offset="100%" stop-color="rgba(138, 180, 255, 0.35)" />
            </linearGradient>
          </defs>
          <path
            d="M 235 0 A 235 94 0 0 1 -235 0"
            transform="rotate(-16)"
            fill="none"
            stroke="url(#saturnFrontGrad)"
            stroke-width="1.8"
          />
        </svg>
        <TransitionGroup name="sat-fade">
          <button
            v-for="s in expandedSatellites.filter((x) => x.isFront)"
            :key="s.item.path"
            type="button"
            class="saturn-sat is-front"
            :class="{ 'is-hovered': hoveredSatPath === s.item.path }"
            :style="{
              transform: `translate(calc(-50% + ${s.x}px), calc(-50% + ${s.y}px)) scale(${hoveredSatPath === s.item.path ? 1.2 : s.scale})`,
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
        </TransitionGroup>

        <!-- Minimal Pager for >6 Items -->
        <div v-if="expandedTotalItems > 6" class="saturn-pager">
          <button type="button" class="pager-btn" @click.stop="stepRing(-1)">‹</button>
          <span>第 {{ currentPage + 1 }}/{{ totalPages }} 页 · {{ pageRangeStart }}–{{ pageRangeEnd }} / {{ expandedTotalItems }}</span>
          <span class="pager-dots">
            <button
              v-for="p in totalPages"
              :key="p"
              type="button"
              class="pager-dot"
              :class="{ active: currentPage === p - 1 }"
              @click.stop="currentPage = p - 1"
            />
          </span>
          <button type="button" class="pager-btn" @click.stop="stepRing(1)">›</button>
        </div>
      </div>
    </Transition>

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

      <!-- Planet Orb Context Menu -->
      <div
        v-if="orbContext"
        class="stellar-context-menu"
        :style="{ left: `${orbContext.x}px`, top: `${orbContext.y}px`, zIndex: 240 }"
        @mousedown.stop
        @click.stop
      >
        <button type="button" @click="toggleExpand(orbContext.widget.id); orbContext = null">
          {{ expandedId === orbContext.widget.id ? '收起星环' : '展开星环' }}
        </button>
        <button
          v-if="!orbContext.widget.isInbox"
          type="button"
          @click="renameModal = { widgetId: orbContext.widget.id, draft: orbContext.widget.title }; orbContext = null"
        >
          重命名星球…
        </button>
        <div class="planet-pick-row">
          <button
            v-for="p in PLANET_CHOICES"
            :key="p.id"
            type="button"
            class="planet-pick-dot"
            :title="`切换外观：${p.name}`"
            @click="setPlanetSprite(orbContext.widget.id, p.id); orbContext = null"
          >
            <img :src="p.src" :alt="p.name" />
          </button>
        </div>
        <button type="button" @click="emit('sortBox', orbContext.widget.id, 'name'); orbContext = null">
          按名称排序
        </button>
        <button type="button" @click="emit('sortBox', orbContext.widget.id, 'freq'); orbContext = null">
          按频率排序
        </button>
        <button
          v-if="orbContext.widget.isInbox"
          type="button"
          @click="emit('autoRouteInbox'); orbContext = null"
        >
          按规则智能整理
        </button>
        <template v-if="!orbContext.widget.isInbox">
          <div class="ctx-divider" />
          <button
            type="button"
            class="danger-item"
            @click="if (expandedId === orbContext.widget.id) expandedId = null; emit('deleteBox', orbContext.widget.id); orbContext = null"
          >
            删除星球（图标退回收件箱）
          </button>
        </template>
      </div>

      <!-- Inline Rename Planet Modal -->
      <div v-if="renameModal" class="modal-mask" @click.self="renameModal = null">
        <div class="modal-card" style="max-width: 360px;">
          <h3>重命名星球</h3>
          <input
            v-model="renameModal.draft"
            class="modal-input"
            type="text"
            autofocus
            @keydown.enter="commitOrbRename"
            @keydown.esc="renameModal = null"
          />
          <div class="modal-actions">
            <button type="button" class="pill-btn" @click="renameModal = null">取消</button>
            <button type="button" class="pill-btn primary" @click="commitOrbRename">保存</button>
          </div>
        </div>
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

.astrolabe-backdrop {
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
  gap: 6px;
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
  opacity: 0.25;
  transform: translate(-50%, -50%) scale(0.86);
}

.star-orb-wrap.is-expanded-hidden {
  opacity: 0;
  pointer-events: none;
}

.planet-orb-shell {
  position: relative;
  border-radius: 50%;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.52);
  transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1), filter 200ms ease;
}

.planet-img {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  object-fit: cover;
  display: block;
  pointer-events: none;
}

.star-orb-wrap:hover .planet-orb-shell,
.star-orb-wrap.is-drag-over .planet-orb-shell {
  transform: scale(1.22);
  filter: drop-shadow(0 0 18px rgba(168, 210, 255, 0.48));
}

.orb-tilted-halo {
  position: absolute;
  left: -22%;
  top: -22%;
  width: 144%;
  height: 144%;
  border-radius: 50%;
  border: 1px solid rgba(232, 201, 138, 0.28);
  transform: rotate(-16deg) scaleY(0.36);
  pointer-events: none;
  opacity: 0;
  transition: opacity 200ms ease;
}

.star-orb-wrap:hover .orb-tilted-halo {
  opacity: 1;
}

.orb-caption {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  font-weight: 500;
  color: #f4f8ff;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.9), 0 0 12px rgba(0, 0, 0, 0.65);
}

.orb-count {
  color: #e8c98a;
  font-size: 11px;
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
  left: -275px;
  top: -135px;
  width: 550px;
  height: 270px;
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
  width: 104px;
  height: 104px;
  padding: 0;
  border-radius: 50%;
  z-index: 10;
  border: none;
  background: transparent;
  cursor: pointer;
  box-shadow: 0 12px 36px rgba(0, 0, 0, 0.65);
}

.center-orb-title {
  position: absolute;
  left: 50%;
  bottom: -22px;
  transform: translateX(-50%);
  white-space: nowrap;
  font-size: 12px;
  font-weight: 600;
  color: #f6f9ff;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.95);
}

/* Clean Bare Floating Icons (Zero Square Box Clutter) */
.saturn-sat {
  position: absolute;
  left: 0;
  top: 0;
  width: 44px;
  height: 44px;
  padding: 0;
  border-radius: 50%;
  border: 1px solid transparent;
  background: transparent;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), opacity 180ms ease, background-color 150ms ease, border-color 150ms ease;
}

.saturn-sat:hover,
.saturn-sat.is-hovered {
  background: radial-gradient(circle, rgba(138, 180, 255, 0.28), transparent 72%);
  border-color: rgba(232, 201, 138, 0.55);
}

.sat-img {
  width: 36px;
  height: 36px;
  object-fit: contain;
  filter: drop-shadow(0 4px 10px rgba(0, 0, 0, 0.65));
}

.sat-glyph {
  font-size: 24px;
  filter: drop-shadow(0 4px 10px rgba(0, 0, 0, 0.65));
}

.sat-label {
  position: absolute;
  top: 45px;
  left: 50%;
  transform: translateX(-50%);
  max-width: 92px;
  color: #f4f8ff;
  font-size: 11px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.95), 0 0 10px rgba(0, 0, 0, 0.8);
  pointer-events: none;
}

.saturn-pager {
  position: absolute;
  left: 0;
  top: 148px;
  transform: translateX(-50%);
  display: inline-flex;
  align-items: center;
  gap: 8px;
  white-space: nowrap;
  font-size: 11px;
  color: rgba(232, 201, 138, 0.92);
  background: rgba(8, 12, 24, 0.62);
  border: 1px solid rgba(138, 180, 255, 0.22);
  padding: 2px 10px;
  border-radius: 999px;
}

.pager-btn {
  border: none;
  background: transparent;
  color: #f4f8ff;
  font-size: 14px;
  cursor: pointer;
  padding: 0 4px;
}

.pager-dots {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.pager-dot {
  width: 6px;
  height: 6px;
  padding: 0;
  border-radius: 50%;
  border: none;
  background: rgba(165, 200, 255, 0.3);
  cursor: pointer;
}

.pager-dot.active {
  background: #e8c98a;
  box-shadow: 0 0 6px rgba(232, 201, 138, 0.85);
}

.saturn-bloom-enter-active,
.saturn-bloom-leave-active {
  transition: opacity 240ms cubic-bezier(0.22, 1, 0.36, 1), transform 240ms cubic-bezier(0.22, 1, 0.36, 1);
}

.saturn-bloom-enter-from,
.saturn-bloom-leave-to {
  opacity: 0;
  transform: scale(0.65);
}

.sat-fade-enter-active,
.sat-fade-leave-active {
  transition: opacity 200ms cubic-bezier(0.22, 1, 0.36, 1);
}

.sat-fade-enter-from,
.sat-fade-leave-to {
  opacity: 0 !important;
}

.planet-pick-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  padding: 5px 8px;
}

.planet-pick-dot {
  width: 22px;
  height: 22px;
  padding: 0;
  border-radius: 50%;
  border: 1px solid rgba(138, 180, 255, 0.3);
  background: transparent;
  cursor: pointer;
  overflow: hidden;
  transition: transform 140ms ease, border-color 140ms ease;
}

.planet-pick-dot:hover {
  transform: scale(1.18);
  border-color: #e8c98a;
}

.planet-pick-dot img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}
</style>
