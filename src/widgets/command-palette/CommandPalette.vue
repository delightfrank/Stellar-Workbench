<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { filterDesktopItems } from '@/core/search/fuzzySearch';
import {
  evaluateMathOrBase,
  matchSystemCommands,
  parseWebSearchQuery,
} from '@/core/search/superCommand';
import { tauriBridge } from '@/core/tauri-bridge';
import MinimalIcon from '@/core/ui/MinimalIcon.vue';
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
  quickCapture: [payload: { kind: 'todo' | 'note'; text: string }];
  runWorkbenchAction: [actionId: string];
  quickLook: [path: string];
  pinToDock: [path: string];
}>();

const WORKBENCH_ACTIONS: Array<{ id: string; name: string; subtitle: string; keywords: string }> = [
  { id: 'compact-align', name: '紧凑自动对齐', subtitle: '保序消除当前星域多余空隙', keywords: '对齐 整理 排版 消空隙 align compact' },
  { id: 'clear-cache', name: '一键清理本地缓存', subtitle: '清理过期图标与截图缩略图缓存', keywords: '清理 缓存 空间 垃圾 cache clear' },
  { id: 'create-snapshot', name: '立即创建配置快照', subtitle: '备份当前配置与星域布局到时光机', keywords: '快照 备份 时光机 snapshot backup' },
  { id: 'export-diagnostic', name: '导出脱敏诊断包', subtitle: '生成不含个人路径与密钥的排障报告', keywords: '诊断 排障 日志 导出 diagnostic' },
  { id: 'open-settings', name: '打开设置中心', subtitle: '进入工作台常规、外观与维护设置', keywords: '设置 偏好 主题 settings' },
  { id: 'toggle-theme', name: '快速切换深色 / 浅色主题', subtitle: '在星雾深空与浅雾白之间一键切换', keywords: '主题 浅色 深色 护眼 theme dark light' },
  { id: 'toggle-native-icons', name: '显示 / 隐藏原生桌面图标', subtitle: '切换 Windows 系统原生桌面图标可见性', keywords: '桌面 图标 隐藏 恢复 desktop icons' },
  { id: 'toggle-privacy-shield', name: '一键隐私保护', subtitle: '投屏或离席时一键遮罩上锁所有分类盒', keywords: '隐私 锁屏 投屏 遮罩 privacy lock' },
  { id: 'preview-rule-reorg', name: '规则预览智能重排', subtitle: '按最新分流规则预览并整理全桌面分类盒', keywords: '规则 重排 整理 预览 归类 reorg rules' },
  { id: 'import-bookmarks', name: '导入浏览器书签', subtitle: '从 Chrome / Edge / Firefox 书签 HTML 精选导入', keywords: '书签 导入 网页 chrome edge bookmarks' },
  { id: 'toggle-minimal-chrome', name: '切换观星沉浸态', subtitle: '隐匿顶栏与盒框，进入极简星空桌面', keywords: '极简 沉浸 观星 星空 minimal zen star' },
  { id: 'toggle-workbench-mode', name: '切换工作台形态（毛玻璃 / 星空）', subtitle: '在经典毛玻璃分类盒与正宗星空工作台之间一键切换', keywords: '形态 模式 星空 毛玻璃 stellar glass mode' },
  { id: 'open-gravity-ring', name: '打开引力星环（文件中转站）', subtitle: '跨目录暂存文件并一键复制粘贴至微信/网页 (Alt+G)', keywords: '引力 星环 中转 文件 复制 gravity ring' },
  { id: 'open-meteor-capture', name: '打开流星速记（灵感胶囊）', subtitle: '快速记录待办或随记直写星笺 (Alt+Q)', keywords: '流星 速记 灵感 待办 便签 meteor' },
];

type CategoryFilter = 'all' | 'app' | 'doc' | 'folder';

interface PaletteResult {
  kind: 'file' | 'math' | 'system' | 'web' | 'workflow' | 'ai' | 'quick-todo' | 'quick-note' | 'workbench-action';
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
const resultsContainerRef = ref<HTMLElement | null>(null);
const paletteContext = ref<{ item: PaletteResult; x: number; y: number } | null>(null);

function canRunResultAsAdmin(res: PaletteResult): boolean {
  if (res.kind !== 'file' || res.isDir) return false;
  const p = res.path.toLowerCase();
  return ['.exe', '.lnk', '.bat', '.cmd', '.ps1', '.msi', '.msc'].some((ext) => p.endsWith(ext));
}

function openResultContextMenu(event: MouseEvent, res: PaletteResult): void {
  if (res.kind !== 'file') return;
  const menuW = 188;
  const menuH = 230;
  const x = Math.min(Math.max(8, event.clientX), Math.max(8, window.innerWidth - menuW - 8));
  const y = Math.min(Math.max(8, event.clientY), Math.max(8, window.innerHeight - menuH - 8));
  paletteContext.value = { item: res, x, y };
}

function closePaletteContext(): void {
  paletteContext.value = null;
}

async function copyResultPath(path: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(path);
  } catch {
    // Ignore clipboard failure
  }
  closePaletteContext();
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) closePaletteContext();
  },
);

const QUICK_CHIPS = [
  { label: '+ 待办', fill: '+ ' },
  { label: '; 便签', fill: '; ' },
  { label: '= 算式秒算', fill: '= ' },
  { label: '? AI 提问', fill: '? ' },
  { label: 'bd 百度直搜', fill: 'bd ' },
  { label: 'gh GitHub', fill: 'gh ' },
  { label: '> 锁屏', fill: '>锁屏' },
];

const launchpadItems = computed(() =>
  props.desktopItems
    .filter((i) => !i.isDir)
    .slice(0, 18),
);

function applyQuickChip(fill: string): void {
  query.value = fill;
  void nextTick(() => {
    inputRef.value?.focus();
  });
}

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
    const todoMatch = q.match(/^\+\s+(.+)$/);
    if (todoMatch) {
      out.push({
        kind: 'quick-todo',
        path: '__quick_todo__',
        name: `添加待办：${todoMatch[1]}`,
        subtitle: '回车立即写入星笺待办清单',
        category: 'app',
        isDir: false,
        sourceBadge: '速记待办',
        payload: todoMatch[1],
      });
    }

    const noteMatch = q.match(/^[;；]\s*(.+)$/);
    if (noteMatch) {
      out.push({
        kind: 'quick-note',
        path: '__quick_note__',
        name: `记录便签：${noteMatch[1]}`,
        subtitle: '回车立即追加到星笺便签',
        category: 'app',
        isDir: false,
        sourceBadge: '速记便签',
        payload: noteMatch[1],
      });
    }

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

    const ql = q.toLowerCase();
    for (const act of WORKBENCH_ACTIONS) {
      if (act.name.toLowerCase().includes(ql) || act.keywords.toLowerCase().includes(ql)) {
        out.push({
          kind: 'workbench-action',
          path: `__wb_${act.id}__`,
          name: act.name,
          subtitle: act.subtitle,
          category: 'app',
          isDir: false,
          sourceBadge: '工作台指令',
          payload: act.id,
        });
      }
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

const categoryCounts = computed<Record<CategoryFilter, number>>(() => {
  const q = query.value.trim();
  const baseDesktop = q ? filterDesktopItems(props.desktopItems, q) : props.desktopItems;
  const counts: Record<CategoryFilter, number> = { all: 0, app: 0, doc: 0, folder: 0 };
  for (const item of baseDesktop) {
    const cat = desktopCategory(item);
    counts[cat] += 1;
    counts.all += 1;
  }
  const fileList = q ? fileHits.value : recentFiles.value;
  for (const f of fileList) {
    if (f.category === 'app') counts.app += 1;
    else if (f.category === 'folder') counts.folder += 1;
    else counts.doc += 1;
    counts.all += 1;
  }
  return counts;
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
  if (target.kind === 'quick-todo') {
    emit('quickCapture', { kind: 'todo', text: String(target.payload ?? '') });
    emit('close');
    return;
  }
  if (target.kind === 'quick-note') {
    emit('quickCapture', { kind: 'note', text: String(target.payload ?? '') });
    emit('close');
    return;
  }
  if (target.kind === 'workbench-action') {
    emit('runWorkbenchAction', String(target.payload ?? ''));
    emit('close');
    return;
  }
  if (target.kind === 'system') {
    const id = String(target.payload ?? '');
    if (id === 'toggle_native_icons') {
      await tauriBridge.toggleNativeDesktopIcons();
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

watch(activeIndex, async () => {
  await nextTick();
  const activeEl = resultsContainerRef.value?.querySelector('.result-row.active') as HTMLElement | null;
  activeEl?.scrollIntoView({ block: 'nearest' });
});

onMounted(() => {
  void refreshStats();
});
</script>

<template>
  <Transition name="sw-modal">
    <div v-if="open" class="palette-mask" @mousedown="closePaletteContext" @click.self="emit('close')">
      <div class="palette-card" @keydown="onKeydown">
        <div class="palette-search-row">
          <MinimalIcon name="search" :size="17" class="palette-icon" />
          <input
            ref="inputRef"
            v-model="query"
            class="palette-input"
            type="text"
            placeholder="搜索软件、拼音首字母、文档或文件夹..."
          />
          <button v-if="query" class="palette-clear" type="button" title="清空" @click="query = ''">
            <MinimalIcon name="close" :size="12" />
          </button>
          <button class="palette-close kbd-cap" type="button" @click="emit('close')">Esc</button>
        </div>

        <div class="palette-filters">
          <button
            v-for="tab in ([
              ['all', '全部'],
              ['app', '软件'],
              ['doc', '文档'],
              ['folder', '文件夹'],
            ] as const)"
            :key="tab[0]"
            type="button"
            class="filter-pill"
            :class="{ active: category === tab[0] }"
            @click="category = tab[0]"
          >
            <span>{{ tab[1] }}</span>
            <span class="filter-count">{{ categoryCounts[tab[0]] }}</span>
          </button>
        </div>

        <div v-if="!query.trim()" class="palette-quick-chips">
          <span class="quick-label">快捷指令</span>
          <button
            v-for="chip in QUICK_CHIPS"
            :key="chip.label"
            type="button"
            class="quick-chip"
            @click="applyQuickChip(chip.fill)"
          >
            {{ chip.label }}
          </button>
        </div>

        <div ref="resultsContainerRef" class="palette-results">
          <div v-if="!query.trim() && category === 'all' && launchpadItems.length > 0" class="launchpad-section">
            <div class="launchpad-title">常用启动台</div>
            <div class="launchpad-grid">
              <button
                v-for="item in launchpadItems"
                :key="item.path"
                type="button"
                class="launchpad-tile"
                @click="emit('launch', item.path, false); emit('close')"
              >
                <img
                  v-if="iconCache[item.path] || item.iconDataUrl"
                  class="launchpad-icon"
                  :src="iconCache[item.path] || item.iconDataUrl"
                  :alt="item.alias || item.name"
                />
                <span v-else class="launchpad-glyph">✦</span>
                <span class="launchpad-name">{{ item.alias || item.name }}</span>
              </button>
            </div>
          </div>

          <template v-else>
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
            @contextmenu.prevent.stop="openResultContextMenu($event, res)"
          >
            <div class="result-icon-box">
              <img v-if="res.iconDataUrl" class="result-icon" :src="res.iconDataUrl" :alt="res.name" />
              <span v-else class="result-glyph">{{ res.isDir ? '📁' : res.category === 'app' ? '✦' : '📄' }}</span>
            </div>
            <div class="result-meta">
              <div class="result-name">{{ res.name }}</div>
              <div class="result-sub">{{ res.subtitle }}</div>
            </div>
            <kbd v-if="idx === activeIndex" class="result-enter-kbd">↵ 打开</kbd>
            <span class="result-badge">{{ res.sourceBadge }}</span>
          </button>
          </template>
        </div>

        <footer class="palette-footer">
          <span class="footer-status">
            <span class="status-dot" :class="{ indexing: stats.indexing }" />
            {{ stats.indexing ? '正在更新本地文件索引...' : `已离线索引 ${stats.totalFiles.toLocaleString()} 个本地文件` }}
            <span class="engine-badge">{{ stats.everythingAvailable ? '⚡ Everything' : '内置索引' }}</span>
          </span>
          <span class="footer-hints">
            <kbd class="kbd-cap">↑↓</kbd> 选择 · <kbd class="kbd-cap">Enter</kbd> 打开 · <kbd class="kbd-cap">右键</kbd> 更多
          </span>
        </footer>
      </div>
    </div>
  </Transition>

  <Teleport to="body">
    <div
      v-if="paletteContext"
      class="stellar-context-menu"
      :style="{ left: `${paletteContext.x}px`, top: `${paletteContext.y}px`, zIndex: 220 }"
      @mousedown.stop
      @click.stop
    >
      <button type="button" @click="emit('launch', paletteContext.item.path, false); closePaletteContext()">
        打开
      </button>
      <button
        v-if="canRunResultAsAdmin(paletteContext.item)"
        type="button"
        @click="emit('launch', paletteContext.item.path, true); closePaletteContext()"
      >
        以管理员身份运行
      </button>
      <button
        v-if="!paletteContext.item.isDir"
        type="button"
        @click="emit('quickLook', paletteContext.item.path); closePaletteContext(); emit('close')"
      >
        QuickLook 预览
      </button>
      <button type="button" @click="emit('reveal', paletteContext.item.path); closePaletteContext()">
        打开所在位置
      </button>
      <button type="button" @click="copyResultPath(paletteContext.item.path)">
        复制路径
      </button>
      <button type="button" @click="emit('pinToDock', paletteContext.item.path); closePaletteContext()">
        固定到高频星轨
      </button>
    </div>
  </Teleport>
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
  background: rgba(3, 5, 14, 0.58);
  backdrop-filter: blur(10px);
}

.palette-card {
  width: min(720px, 92vw);
  max-height: 78vh;
  display: flex;
  flex-direction: column;
  background: var(--sw-modal-bg);
  border: 1px solid var(--sw-modal-border);
  border-radius: 16px;
  box-shadow: var(--sw-shadow-elevated);
  color: var(--sw-modal-text);
  overflow: hidden;
}

.palette-search-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 16px 18px;
  border-bottom: 1px solid var(--sw-hairline);
  transition: box-shadow 140ms ease;
}

.palette-search-row:focus-within {
  box-shadow: inset 0 -1.5px 0 var(--sw-accent);
}

.palette-icon {
  color: var(--sw-accent);
  font-size: 16px;
}

.palette-input {
  flex: 1;
  border: none;
  background: transparent;
  color: var(--sw-text);
  font-size: 16.5px;
  font-weight: 400;
  letter-spacing: -0.01em;
  outline: none;
}

.palette-clear {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: none;
  background: var(--sw-panel-inset);
  color: var(--sw-text-muted);
  display: grid;
  place-items: center;
  cursor: pointer;
}

.palette-clear:hover {
  color: var(--sw-text);
}

.kbd-cap,
.palette-close {
  padding: 2px 7px;
  font-size: 11px;
  font-family: inherit;
  border-radius: 6px;
  border: 1px solid var(--sw-border);
  background: var(--sw-panel-inset);
  box-shadow: inset 0 -1px 0 rgba(0, 0, 0, 0.28), inset 0 1px 0 rgba(255, 255, 255, 0.08);
  color: var(--sw-text-muted);
}

.palette-close {
  cursor: pointer;
}

.palette-filters {
  display: flex;
  gap: 8px;
  padding: 9px 16px;
  border-bottom: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
}

.filter-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 12px;
  font-size: 11.5px;
  font-weight: 500;
  border-radius: 999px;
  border: 1px solid var(--sw-border);
  background: transparent;
  color: var(--sw-text-muted);
  cursor: pointer;
  transition: background-color 120ms ease, color 120ms ease, border-color 120ms ease;
}

.filter-count {
  font-size: 10.5px;
  font-variant-numeric: tabular-nums;
  opacity: 0.72;
}

.palette-quick-chips {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 7px 16px;
  border-bottom: 1px solid var(--sw-hairline);
  overflow-x: auto;
}

.quick-label {
  font-size: 10.5px;
  color: var(--sw-text-muted);
  white-space: nowrap;
  margin-right: 2px;
}

.quick-chip {
  padding: 2px 9px;
  font-size: 11px;
  border-radius: 999px;
  border: 1px solid var(--sw-hairline);
  background: var(--sw-panel-inset);
  color: var(--sw-text);
  white-space: nowrap;
  cursor: pointer;
}

.quick-chip:hover {
  border-color: var(--sw-accent);
  background: var(--sw-accent-soft);
}

.filter-pill:hover {
  color: var(--sw-text);
  border-color: var(--sw-border-strong);
}

.filter-pill.active {
  color: var(--sw-accent-contrast);
  background: var(--sw-accent);
  border-color: var(--sw-accent);
  font-weight: 600;
}

.palette-results {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.launchpad-section {
  padding: 10px 8px 14px;
}

.launchpad-title {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--sw-modal-sub);
  margin: 0 0 12px 6px;
}

.launchpad-grid {
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 10px;
}

.launchpad-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 10px 6px;
  border-radius: 11px;
  border: 1px solid transparent;
  background: var(--sw-modal-card);
  cursor: pointer;
  transition: border-color 120ms ease, background-color 120ms ease, transform 120ms ease;
}

.launchpad-tile:hover {
  border-color: var(--sw-accent);
  background: var(--sw-modal-card-hover);
  transform: translateY(-1px);
}

.launchpad-icon {
  width: 38px;
  height: 38px;
  object-fit: contain;
}

.launchpad-glyph {
  width: 34px;
  height: 34px;
  display: grid;
  place-items: center;
  font-size: 18px;
}

.launchpad-name {
  width: 100%;
  font-size: 11px;
  color: var(--sw-text);
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.palette-empty {
  padding: 32px 12px;
  text-align: center;
  color: var(--sw-text-muted);
}

.result-row {
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 9px 12px;
  border: 1px solid transparent;
  border-bottom-color: var(--sw-hairline);
  border-radius: 9px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background-color 110ms ease, border-color 110ms ease;
}

.result-row:last-child {
  border-bottom-color: transparent;
}

.result-row.active {
  background: var(--sw-accent-soft);
  border-color: var(--sw-border);
  box-shadow: inset 3px 0 0 var(--sw-accent);
}

.result-icon-box {
  width: 36px;
  height: 36px;
  border-radius: 9px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-hairline);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.result-icon {
  width: 22px;
  height: 22px;
  object-fit: contain;
}

.result-glyph {
  font-size: 16px;
  line-height: 1;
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

.result-enter-kbd {
  padding: 2px 7px;
  font-size: 10.5px;
  font-family: inherit;
  border-radius: 5px;
  border: 1px solid var(--sw-border-strong);
  background: var(--sw-surface);
  color: var(--sw-starlight);
  flex-shrink: 0;
}

.result-badge {
  padding: 2px 8px;
  font-size: 11px;
  border-radius: 999px;
  background: var(--sw-panel-inset);
  border: 1px solid var(--sw-hairline);
  color: var(--sw-text-muted);
  flex-shrink: 0;
}

.palette-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 16px;
  font-size: 11px;
  color: var(--sw-text-muted);
  background: var(--sw-panel-inset);
  border-top: 1px solid var(--sw-hairline);
}

.footer-status {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.status-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #4ade80;
}

.status-dot.indexing {
  background: var(--sw-accent);
}

.footer-hints {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.engine-badge {
  padding: 1px 7px;
  border-radius: 999px;
  font-size: 11px;
  background: var(--sw-modal-card);
  border: 1px solid var(--sw-modal-border);
  color: var(--sw-modal-muted);
}
</style>
