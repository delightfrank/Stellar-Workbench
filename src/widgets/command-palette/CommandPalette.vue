<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { filterDesktopItems } from '@/core/search/fuzzySearch';
import { extractSearchInitials } from '@/core/search/pinyin';
import {
  evaluateMathOrBase,
  matchSystemCommands,
  parseWebSearchQuery,
} from '@/core/search/superCommand';
import { tauriBridge } from '@/core/tauri-bridge';
import type { DesktopItem, IndexedFile, IndexStats, WorkflowScene } from '@/core/plugin-host/types';

const props = defineProps<{
  open: boolean;
  desktopItems: DesktopItem[];
  iconCache: Record<string, string>;
  workflows?: WorkflowScene[];
}>();

const emit = defineEmits<{
  close: [];
  launch: [path: string, asAdmin: boolean];
  reveal: [path: string];
  iconsLoaded: [icons: Record<string, string>];
  runWorkflow: [scene: WorkflowScene];
  askAi: [prompt: string];
  openScreenPin: [];
  openDevToolbox: [];
  openLanDrop: [];
}>();

type CategoryFilter = 'all' | 'app' | 'doc' | 'folder';

interface PaletteResult {
  kind: 'file' | 'math' | 'system' | 'web' | 'workflow' | 'ai';
  path: string;
  name: string;
  subtitle: string;
  category: 'app' | 'doc' | 'folder' | 'file';
  isDir: boolean;
  iconDataUrl?: string;
  sourceBadge: string;
  payload?: unknown;
}

const query = ref('');
const category = ref<CategoryFilter>('all');
const activeIndex = ref(0);
const inputRef = ref<HTMLInputElement | null>(null);
const fileHits = ref<IndexedFile[]>([]);
const recentFiles = ref<IndexedFile[]>([]);
const stats = ref<IndexStats>({ totalFiles: 0, indexing: false, version: 0 });
let snapshotCache: Array<{ file: IndexedFile; initials: string }> | null = null;
let snapshotVersion = -1;

let searchTimer: ReturnType<typeof setTimeout> | null = null;

function desktopCategory(item: DesktopItem): 'app' | 'doc' | 'folder' {
  if (item.isDir) return 'folder';
  const ext = item.extension.toLowerCase();
  if (['lnk', 'exe', 'msi', 'url', 'bat', 'cmd', 'appref-ms'].includes(ext)) return 'app';
  return 'doc';
}

const combinedResults = computed<PaletteResult[]>(() => {
  const q = query.value.trim();
  const seen = new Set<string>();
  const out: PaletteResult[] = [];

  if (q) {
    const aiMatch = q.match(/^(?:\?|ai)\s+(.+)$/i);
    if (aiMatch) {
      out.push({
        kind: 'ai',
        path: '__ai__',
        name: `向 AI 工作台助手提问：${aiMatch[1]}`,
        subtitle: '回车立即唤起 AI 副驾并发送问题',
        category: 'app',
        isDir: false,
        sourceBadge: 'AI 副驾',
        payload: aiMatch[1],
      });
    }

    const math = evaluateMathOrBase(q);
    if (math) {
      const radix = [math.hex, math.bin].filter(Boolean).join(' · ');
      out.push({
        kind: 'math',
        path: '__math__',
        name: `= ${math.display}`,
        subtitle: radix ? `${radix}（回车复制结果）` : '回车复制计算结果到剪贴板',
        category: 'app',
        isDir: false,
        sourceBadge: '秒算',
        payload: math.display,
      });
    }

    const web = parseWebSearchQuery(q);
    if (web) {
      out.push({
        kind: 'web',
        path: web.url,
        name: `${web.engine}：${web.query}`,
        subtitle: web.url,
        category: 'app',
        isDir: false,
        sourceBadge: '网页直搜',
      });
    }

    for (const cmd of matchSystemCommands(q)) {
      out.push({
        kind: 'system',
        path: `__sys_${cmd.id}`,
        name: cmd.label,
        subtitle: cmd.hint,
        category: 'app',
        isDir: false,
        sourceBadge: '系统指令',
        payload: cmd.id,
      });
    }

    for (const wf of props.workflows ?? []) {
      if (wf.name.toLowerCase().includes(q.toLowerCase())) {
        out.push({
          kind: 'workflow',
          path: `__wf_${wf.id}`,
          name: `${wf.icon} ${wf.name}`,
          subtitle: `一键启动 ${wf.targets.length} 个关联项`,
          category: 'app',
          isDir: false,
          sourceBadge: '工作流',
          payload: wf,
        });
      }
    }
  }

  const matchedDesktop = q ? filterDesktopItems(props.desktopItems, q) : props.desktopItems;
  for (const item of matchedDesktop) {
    const cat = desktopCategory(item);
    if (category.value !== 'all' && cat !== category.value) continue;
    seen.add(item.path);
    out.push({
      kind: 'file',
      path: item.path,
      name: item.alias || item.name,
      subtitle: item.source === 'external_ref' ? '外部快捷入口' : '桌面工作台',
      category: cat,
      isDir: item.isDir,
      iconDataUrl: props.iconCache[item.path] || item.iconDataUrl,
      sourceBadge: cat === 'app' ? '软件' : cat === 'folder' ? '文件夹' : '文档',
    });
  }

  const fileList = q ? fileHits.value : recentFiles.value;
  for (const file of fileList) {
    if (seen.has(file.path)) continue;
    const cat = file.category;
    const matchesCat =
      category.value === 'all' ||
      cat === category.value ||
      (category.value === 'doc' && cat === 'file');
    if (!matchesCat) continue;
    seen.add(file.path);
    out.push({
      kind: 'file',
      path: file.path,
      name: file.name,
      subtitle: file.parentDir,
      category: cat,
      isDir: file.isDir,
      iconDataUrl: props.iconCache[file.path],
      sourceBadge: cat === 'app' ? '软件' : cat === 'folder' ? '文件夹' : '文件',
    });
  }

  return out.slice(0, 120);
});

async function executeResult(target: PaletteResult, ctrlKey = false): Promise<void> {
  if (target.kind === 'math') {
    await tauriBridge.writeClipboardText(String(target.payload ?? ''));
    emit('close');
    return;
  }
  if (target.kind === 'ai') {
    emit('close');
    emit('askAi', String(target.payload ?? ''));
    return;
  }
  if (target.kind === 'system') {
    const id = String(target.payload ?? '');
    if (id === 'toggle_native_icons') {
      await tauriBridge.toggleNativeDesktopIcons();
    } else if (id === 'open_screen_pin') {
      emit('openScreenPin');
    } else if (id === 'open_dev_toolbox') {
      emit('openDevToolbox');
    } else if (id === 'open_lan_drop') {
      emit('openLanDrop');
    } else {
      await tauriBridge.runSystemAction(id);
    }
    emit('close');
    return;
  }
  if (target.kind === 'workflow') {
    emit('runWorkflow', target.payload as WorkflowScene);
    emit('close');
    return;
  }
  if (ctrlKey && target.kind === 'file') {
    emit('reveal', target.path);
    return;
  }
  emit('launch', target.path, false);
  emit('close');
}

async function refreshStats(): Promise<void> {
  stats.value = await tauriBridge.getIndexStats();
  if (recentFiles.value.length === 0) {
    recentFiles.value = await tauriBridge.getRecentFiles(25);
  }
}

async function runFileSearch(): Promise<void> {
  const q = query.value.trim();
  if (!q) {
    fileHits.value = [];
    return;
  }
  const hits = await tauriBridge.searchIndexedFiles(q, category.value, 120);

  // Always supplement with Chinese pinyin-initial matching for ASCII queries
  const qLower = q.toLowerCase().replace(/\s+/g, '');
  if (/^[a-z0-9]+$/.test(qLower)) {
    const curVer = stats.value.version ?? 0;
    if (!snapshotCache || snapshotVersion !== curVer) {
      const snap = await tauriBridge.getIndexedFilesSnapshot(30_000);
      snapshotCache = snap.map((file) => ({
        file,
        initials: extractSearchInitials(file.name),
      }));
      snapshotVersion = curVer;
    }
    const seen = new Set(hits.map((h) => h.path));
    for (const entry of snapshotCache) {
      if (hits.length >= 120) break;
      if (seen.has(entry.file.path)) continue;
      const matchesCat =
        category.value === 'all' ||
        entry.file.category === category.value ||
        (category.value === 'doc' && entry.file.category === 'file');
      if (!matchesCat) continue;
      if (entry.initials.includes(qLower)) {
        seen.add(entry.file.path);
        hits.push(entry.file);
      }
    }
  }

  fileHits.value = hits;

  const missing = hits
    .filter((f) => !props.iconCache[f.path])
    .slice(0, 12)
    .map((f) => ({ path: f.path, modifiedMs: f.modifiedMs }));

  if (missing.length > 0) {
    const fetched = await tauriBridge.getItemIcons(missing);
    if (Object.keys(fetched).length > 0) {
      emit('iconsLoaded', fetched);
    }
  }
}

watch(
  () => props.open,
  async (val) => {
    if (val) {
      activeIndex.value = 0;
      await refreshStats();
      await nextTick();
      inputRef.value?.focus();
      inputRef.value?.select();
    }
  },
);

watch([query, category], () => {
  activeIndex.value = 0;
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    void runFileSearch();
  }, 85);
});

function onKeydown(e: KeyboardEvent): void {
  const len = combinedResults.value.length;
  if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (len > 0) activeIndex.value = (activeIndex.value + 1) % len;
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (len > 0) activeIndex.value = (activeIndex.value - 1 + len) % len;
  } else if (e.key === 'Enter') {
    e.preventDefault();
    const target = combinedResults.value[activeIndex.value];
    if (!target) return;
    void executeResult(target, e.ctrlKey);
  } else if (e.key === 'Escape') {
    e.preventDefault();
    emit('close');
  }
}

onMounted(() => {
  void refreshStats();
});
</script>

<template>
  <div v-if="open" class="palette-mask" @click.self="emit('close')">
    <div class="palette-card" @keydown="onKeydown">
      <div class="palette-search-row">
        <span class="palette-icon">✦</span>
        <input
          ref="inputRef"
          v-model="query"
          class="palette-input"
          type="text"
          placeholder="搜索软件、拼音首字母、文档或文件夹..."
        />
        <button class="palette-close" type="button" @click="emit('close')">Esc</button>
      </div>

      <div class="palette-filters">
        <button
          v-for="tab in ([
            ['all', '全部'],
            ['app', '软件'],
            ['doc', '文档与文件'],
            ['folder', '文件夹'],
          ] as const)"
          :key="tab[0]"
          type="button"
          class="filter-pill"
          :class="{ active: category === tab[0] }"
          @click="category = tab[0]"
        >
          {{ tab[1] }}
        </button>
      </div>

      <div class="palette-results">
        <div v-if="combinedResults.length === 0" class="palette-empty">
          未找到匹配的软件或本地文件
        </div>
        <button
          v-for="(res, idx) in combinedResults"
          :key="res.path"
          type="button"
          class="result-row"
          :class="{ active: idx === activeIndex }"
          @mouseenter="activeIndex = idx"
          @click="executeResult(res, false)"
        >
          <img v-if="res.iconDataUrl" class="result-icon" :src="res.iconDataUrl" :alt="res.name" />
          <span v-else class="result-glyph">{{ res.isDir ? '📁' : res.category === 'app' ? '✦' : '📄' }}</span>
          <div class="result-meta">
            <div class="result-name">{{ res.name }}</div>
            <div class="result-sub">{{ res.subtitle }}</div>
          </div>
          <span class="result-badge">{{ res.sourceBadge }}</span>
        </button>
      </div>

      <footer class="palette-footer">
        <span>
          {{ stats.indexing ? '正在更新本地文件索引...' : `已离线索引 ${stats.totalFiles.toLocaleString()} 个本地文件` }}
        </span>
        <span>↑↓ 选择 · Enter 打开 · Ctrl+Enter 定位</span>
      </footer>
    </div>
  </div>
</template>

<style scoped>
.palette-mask {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 11vh;
  background: rgba(5, 8, 18, 0.52);
  backdrop-filter: blur(8px);
}

.palette-card {
  width: min(680px, 92vw);
  max-height: 78vh;
  display: flex;
  flex-direction: column;
  background: rgba(16, 23, 46, 0.92);
  backdrop-filter: blur(24px);
  border: 1px solid var(--sw-border-strong);
  border-radius: 20px;
  box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55), var(--sw-highlight);
  overflow: hidden;
}

.palette-search-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--sw-border);
}

.palette-icon {
  color: var(--sw-accent);
  font-size: 16px;
}

.palette-input {
  flex: 1;
  border: none;
  background: transparent;
  font-size: 15px;
  outline: none;
}

.palette-close {
  padding: 3px 8px;
  font-size: 11px;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: rgba(255, 255, 255, 0.04);
  color: var(--sw-text-muted);
  cursor: pointer;
}

.palette-filters {
  display: flex;
  gap: 6px;
  padding: 8px 16px;
  border-bottom: 1px solid rgba(180, 206, 255, 0.08);
}

.filter-pill {
  padding: 3px 11px;
  font-size: 12px;
  border-radius: 999px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
}

.filter-pill.active {
  color: var(--sw-starlight);
  background: var(--sw-accent-soft);
  border-color: var(--sw-border-strong);
}

.palette-results {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.palette-empty {
  padding: 32px 12px;
  text-align: center;
  color: var(--sw-text-muted);
}

.result-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.result-row.active {
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
}

.result-icon {
  width: 28px;
  height: 28px;
  object-fit: contain;
  flex-shrink: 0;
}

.result-glyph {
  width: 28px;
  height: 28px;
  display: grid;
  place-items: center;
  font-size: 16px;
  flex-shrink: 0;
}

.result-meta {
  flex: 1;
  min-width: 0;
}

.result-name {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.result-sub {
  font-size: 11px;
  color: var(--sw-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.result-badge {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  background: rgba(180, 206, 255, 0.12);
  color: var(--sw-text-muted);
  flex-shrink: 0;
}

.palette-footer {
  display: flex;
  justify-content: space-between;
  padding: 8px 16px;
  font-size: 11px;
  color: var(--sw-text-muted);
  border-top: 1px solid rgba(180, 206, 255, 0.1);
}
</style>
