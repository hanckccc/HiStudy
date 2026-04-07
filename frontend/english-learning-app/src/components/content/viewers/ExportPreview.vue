<!-- src/components/export/ExportPreview.vue -->
<template>
  <el-dialog
      v-model="visible"
      title="导出预览"
      width="900px"
      :close-on-click-modal="false"
      class="export-preview-dialog"
  >
    <div class="preview-container">
      <!-- 预览模式切换 -->
      <div class="preview-tabs">
        <button
            v-for="tab in tabs"
            :key="tab.value"
            class="tab-btn"
            :class="{ active: activeTab === tab.value }"
            @click="switchTab(tab.value)"
        >
          {{ tab.label }}
          <span v-if="tab.value === 'cloze'" class="tab-badge">{{ previewData.totalBlanks }}</span>
        </button>
      </div>

      <!-- 分页控制栏 -->
      <div class="pagination-bar">
        <div class="page-info">
          共 {{ totalPages }} 页，当前第 {{ currentPage }} 页
          <span class="total-items">（{{ currentItems }} 项内容）</span>
        </div>
        <div class="page-controls">
          <button
              class="page-btn"
              :disabled="currentPage <= 1"
              @click="goToPage(currentPage - 1)"
          >
            <el-icon><ArrowLeft /></el-icon>
          </button>
          <div class="page-numbers">
            <button
                v-for="page in visiblePageNumbers"
                :key="page"
                class="page-num"
                :class="{ active: page === currentPage, ellipsis: page === '...' }"
                :disabled="page === '...'"
                @click="page !== '...' && goToPage(page as number)"
            >
              {{ page }}
            </button>
          </div>
          <button
              class="page-btn"
              :disabled="currentPage >= totalPages"
              @click="goToPage(currentPage + 1)"
          >
            <el-icon><ArrowRight /></el-icon>
          </button>
        </div>
        <div class="page-size-selector">
          <span>每页</span>
          <select v-model="pageSize" @change="currentPage = 1">
            <option :value="5">5</option>
            <option :value="10">10</option>
            <option :value="20">20</option>
            <option :value="50">50</option>
          </select>
          <span>项</span>
        </div>
      </div>

      <!-- 原文参考预览 -->
      <div v-show="activeTab === 'original'" class="preview-section">
        <div class="section-header">
          <h4>📖 原文参考</h4>
          <span class="hint">重点内容已高亮显示</span>
        </div>
        <div class="preview-content original-mode" ref="originalScrollRef">
          <div
              v-for="(para, idx) in paginatedOriginal"
              :key="idx"
              class="preview-paragraph"
              :class="{
              'is-heading': para.heading,
              [`h${para.heading}`]: para.heading,
              'is-list': para.isList,
              'page-break': para.isPageBreak
            }"
              :style="{ textAlign: para.align || 'left' }"
          >
            <span v-if="para.isList" class="list-bullet">{{ para.listBullet }}</span>
            <template v-for="(seg, sIdx) in para.segments" :key="sIdx">
              <span
                  v-if="seg.isMasked"
                  class="highlight-segment"
                  :class="`color-${seg.color}`"
              >{{ seg.text }}</span>
              <span v-else :class="{ bold: seg.isBold, italic: seg.isItalic }">{{ seg.text }}</span>
            </template>
          </div>

          <!-- 空状态 -->
          <div v-if="paginatedOriginal.length === 0" class="empty-state">
            <el-icon :size="48"><Document /></el-icon>
            <p>暂无内容</p>
          </div>
        </div>
      </div>

      <!-- 挖空练习预览 -->
      <div v-show="activeTab === 'cloze'" class="preview-section">
        <div class="section-header">
          <h4>✏️ 挖空练习</h4>
          <span class="hint">请根据记忆填写空白处</span>
        </div>
        <div class="stats-bar">
          共 {{ previewData.totalBlanks }} 处填空
          <span v-if="previewData.stats" class="stats-detail">
            （基础 {{ previewData.stats.easy }} | 进阶 {{ previewData.stats.medium }} | 难点 {{ previewData.stats.hard }}）
          </span>
        </div>
        <div class="preview-content cloze-mode" ref="clozeScrollRef">
          <div
              v-for="(para, idx) in paginatedCloze"
              :key="idx"
              class="preview-paragraph"
              :class="{
              'is-heading': para.heading,
              [`h${para.heading}`]: para.heading,
              'is-list': para.isList,
              'page-break': para.isPageBreak
            }"
              :style="{ textAlign: para.align || 'left' }"
          >
            <span v-if="para.isList" class="list-bullet">{{ para.listBullet }}</span>
            <template v-for="(seg, sIdx) in para.segments" :key="sIdx">
              <span
                  v-if="seg.isMasked"
                  class="blank-segment"
                  :title="`答案：${seg.originalText}`"
              >
                <span class="blank-num">({{ seg.blankNum }})</span>
                <span class="blank-line">{{ seg.underscores }}</span>
              </span>
              <span v-else>{{ seg.text }}</span>
            </template>
          </div>
        </div>
      </div>

      <!-- 答案对照预览 -->
      <div v-show="activeTab === 'answer'" class="preview-section">
        <div class="section-header">
          <h4>✅ 答案对照</h4>
          <span class="hint">完成后对照检查</span>
        </div>
        <div class="preview-content answer-mode" ref="answerScrollRef">
          <table class="answer-table">
            <thead>
            <tr>
              <th style="width: 60px;">序号</th>
              <th style="width: 100px;">难度</th>
              <th>答案内容</th>
              <th style="width: 120px;">所在段落</th>
              <th style="width: 100px;">掌握情况</th>
            </tr>
            </thead>
            <tbody>
            <tr v-for="(item, idx) in paginatedAnswers" :key="idx">
              <td class="num-cell">{{ (currentPage - 1) * pageSize + idx + 1 }}</td>
              <td>
                  <span class="difficulty-badge" :class="`diff-${item.difficulty}`">
                    {{ difficultyLabel(item.difficulty) }}
                  </span>
              </td>
              <td class="answer-text">
                  <span
                      class="color-dot"
                      :class="`dot-${item.color}`"
                  ></span>
                {{ item.text }}
              </td>
              <td class="context-cell">{{ item.context }}</td>
              <td class="check-cell">
                <span class="checkbox">☐</span>
              </td>
            </tr>
            </tbody>
          </table>

          <!-- 答案空状态 -->
          <div v-if="paginatedAnswers.length === 0" class="empty-state">
            <el-icon :size="48"><CircleCheck /></el-icon>
            <p>暂无答案数据</p>
          </div>
        </div>
      </div>
    </div>

    <!-- 底部操作 -->
    <template #footer>
      <div class="preview-footer">
        <div class="export-options">
          <label class="option-label">
            <input v-model="exportFormat" type="radio" value="word" />
            <span>Word (.docx)</span>
          </label>
          <label class="option-label">
            <input v-model="exportFormat" type="radio" value="pdf" />
            <span>PDF (.pdf)</span>
          </label>
        </div>
        <div class="footer-actions">
          <button class="btn-secondary" @click="close">取消</button>
          <button class="btn-secondary" @click="printPreview">
            <el-icon><Printer /></el-icon>
            打印
          </button>
          <button class="btn-primary" @click="confirmExport" :disabled="exporting">
            <el-icon v-if="exporting" class="loading"><Loading /></el-icon>
            <span>{{ exporting ? '导出中...' : '确认导出' }}</span>
          </button>
        </div>
      </div>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue';
import { Loading, ArrowLeft, ArrowRight, Document, CircleCheck, Printer } from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';

type PreviewTab = 'original' | 'cloze' | 'answer';
type ExportFormat = 'word' | 'pdf';

interface PreviewSegment {
  text: string;
  isMasked: boolean;
  color?: string;
  difficulty?: 'easy' | 'medium' | 'hard';
  blankNum?: number;
  underscores?: string;
  originalText?: string;
  isBold?: boolean;
  isItalic?: boolean;
}

interface PreviewParagraph {
  segments: PreviewSegment[];
  heading?: number;
  align?: 'left' | 'center' | 'right';
  isList?: boolean;
  listBullet?: string;
  isPageBreak?: boolean;
}

interface AnswerItem {
  text: string;
  difficulty: 'easy' | 'medium' | 'hard';
  color: string;
  context: string;
  blankNum: number;
}

interface PreviewData {
  original: PreviewParagraph[];
  cloze: PreviewParagraph[];
  answers: AnswerItem[];
  totalBlanks: number;
  stats?: {
    easy: number;
    medium: number;
    hard: number;
  };
}

const props = defineProps<{
  modelValue: boolean;
  htmlContent: string;
  masks: Array<{ text: string; color: string }>;
  topic: string;
}>();

const emit = defineEmits<{
  'update:modelValue': [value: boolean];
  'export': [format: ExportFormat];
}>();

const visible = computed({
  get: () => props.modelValue,
  set: (val) => emit('update:modelValue', val)
});

const activeTab = ref<PreviewTab>('original');
const exportFormat = ref<ExportFormat>('word');
const exporting = ref(false);

// 分页相关
const currentPage = ref(1);
const pageSize = ref(10);
const originalScrollRef = ref<HTMLElement>();
const clozeScrollRef = ref<HTMLElement>();
const answerScrollRef = ref<HTMLElement>();

const tabs = [
  { value: 'original' as const, label: '原文参考' },
  { value: 'cloze' as const, label: '挖空练习' },
  { value: 'answer' as const, label: '答案对照' }
];

// 生成预览数据
const previewData = computed<PreviewData>(() => {
  return generatePreviewData(props.htmlContent, props.masks);
});

// 分页计算
const paginatedOriginal = computed(() => {
  const start = (currentPage.value - 1) * pageSize.value;
  const end = start + pageSize.value;
  return previewData.value.original.slice(start, end);
});

const paginatedCloze = computed(() => {
  const start = (currentPage.value - 1) * pageSize.value;
  const end = start + pageSize.value;
  return previewData.value.cloze.slice(start, end);
});

const paginatedAnswers = computed(() => {
  const start = (currentPage.value - 1) * pageSize.value;
  const end = start + pageSize.value;
  return previewData.value.answers.slice(start, end);
});

const totalPages = computed(() => {
  let total = 0;
  if (activeTab.value === 'original') total = previewData.value.original.length;
  else if (activeTab.value === 'cloze') total = previewData.value.cloze.length;
  else total = previewData.value.answers.length;
  return Math.max(1, Math.ceil(total / pageSize.value));
});

const currentItems = computed(() => {
  if (activeTab.value === 'original') return paginatedOriginal.value.length;
  if (activeTab.value === 'cloze') return paginatedCloze.value.length;
  return paginatedAnswers.value.length;
});

// 可见页码（最多显示5个）
const visiblePageNumbers = computed(() => {
  const pages: (number | string)[] = [];
  const total = totalPages.value;
  const current = currentPage.value;

  if (total <= 7) {
    for (let i = 1; i <= total; i++) pages.push(i);
  } else {
    if (current <= 4) {
      for (let i = 1; i <= 5; i++) pages.push(i);
      pages.push('...');
      pages.push(total);
    } else if (current >= total - 3) {
      pages.push(1);
      pages.push('...');
      for (let i = total - 4; i <= total; i++) pages.push(i);
    } else {
      pages.push(1);
      pages.push('...');
      for (let i = current - 1; i <= current + 1; i++) pages.push(i);
      pages.push('...');
      pages.push(total);
    }
  }
  return pages;
});

function switchTab(tab: PreviewTab) {
  activeTab.value = tab;
  currentPage.value = 1;
  // 滚动到顶部
  nextTick(() => {
    const scrollRef = {
      original: originalScrollRef,
      cloze: clozeScrollRef,
      answer: answerScrollRef
    }[tab];
    scrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' });
  });
}

function goToPage(page: number) {
  if (page < 1 || page > totalPages.value) return;
  currentPage.value = page;
  // 滚动到顶部
  nextTick(() => {
    const scrollRef = {
      original: originalScrollRef,
      cloze: clozeScrollRef,
      answer: answerScrollRef
    }[activeTab.value];
    scrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' });
  });
}

function generatePreviewData(
    htmlContent: string,
    masks: Array<{ text: string; color: string }>
): PreviewData {
  if (!masks || masks.length === 0) {
    return { original: [], cloze: [], answers: [], totalBlanks: 0 };
  }

  // 去重排序（长的优先）
  const uniqueMasks = [...new Map(masks.map(m => [m.text, m])).values()]
      .sort((a, b) => b.text.length - a.text.length);

  // 解析HTML
  const paragraphs = parseHtmlToParagraphs(htmlContent, uniqueMasks);

  // 构建原文
  const original = paragraphs.map(p => ({ ...p }));

  // 构建挖空（带编号）
  let blankCounter = 1;
  const cloze = paragraphs.map(p => ({
    ...p,
    segments: p.segments.map(s => {
      if (s.isMasked) {
        const num = blankCounter++;
        return {
          ...s,
          blankNum: num,
          underscores: '_'.repeat(calculateUnderscoreLength(s.text)),
          originalText: s.text
        };
      }
      return s;
    })
  }));

  // 构建答案列表（带上下文）
  const answers: AnswerItem[] = uniqueMasks.map((m, idx) => {
    // 查找所在段落
    const contextPara = paragraphs.find(p =>
        p.segments.some(s => s.isMasked && s.text === m.text)
    );
    const context = contextPara
        ? (contextPara.heading ? `标题${contextPara.heading}` :
            contextPara.isList ? '列表项' : '正文')
        : '正文';

    return {
      text: m.text,
      difficulty: mapColorToDifficulty(m.color),
      color: m.color,
      context,
      blankNum: idx + 1
    };
  });

  // 统计
  const stats = {
    easy: answers.filter(a => a.difficulty === 'easy').length,
    medium: answers.filter(a => a.difficulty === 'medium').length,
    hard: answers.filter(a => a.difficulty === 'hard').length
  };

  return {
    original,
    cloze,
    answers,
    totalBlanks: answers.length,
    stats
  };
}

function parseHtmlToParagraphs(
    html: string,
    masks: Array<{ text: string; color: string }>
): PreviewParagraph[] {
  if (!html) return [];

  // 标记格式
  const marked = html
      .replace(/<br\s*\/?>/gi, '\n')
      .replace(/<\/p>/gi, '</p>\n')
      .replace(/<\/h1>/gi, '</h1>\n')
      .replace(/<\/h2>/gi, '</h2>\n')
      .replace(/<\/h3>/gi, '</h3>\n')
      .replace(/<\/li>/gi, '</li>\n');

  const withTags = marked
      .replace(/<h1[^>]*>/gi, '[H1]')
      .replace(/<\/h1>/gi, '[/H1]')
      .replace(/<h2[^>]*>/gi, '[H2]')
      .replace(/<\/h2>/gi, '[/H2]')
      .replace(/<h3[^>]*>/gi, '[H3]')
      .replace(/<\/h3>/gi, '[/H3]')
      .replace(/<p[^>]*style="[^"]*text-align:\s*center[^"]*"[^>]*>/gi, '[P_CENTER]')
      .replace(/<p[^>]*style="[^"]*text-align:\s*right[^"]*"[^>]*>/gi, '[P_RIGHT]')
      .replace(/<p[^>]*>/gi, '[P]')
      .replace(/<\/p>/gi, '[/P]')
      .replace(/<li[^>]*>/gi, '[LI]')
      .replace(/<\/li>/gi, '[/LI]')
      .replace(/<ul[^>]*>/gi, '[UL]')
      .replace(/<\/ul>/gi, '[/UL]')
      .replace(/<ol[^>]*>/gi, '[OL]')
      .replace(/<\/ol>/gi, '[/OL]')
      .replace(/<strong[^>]*>/gi, '[B]')
      .replace(/<\/strong>/gi, '[/B]')
      .replace(/<b[^>]*>/gi, '[B]')
      .replace(/<\/b>/gi, '[/B]')
      .replace(/<em[^>]*>/gi, '[I]')
      .replace(/<\/em>/gi, '[/I]')
      .replace(/<i[^>]*>/gi, '[I]')
      .replace(/<\/i>/gi, '[/I]');

  const cleanText = withTags
      .replace(/<[^>]+>/g, '')
      .replace(/&nbsp;/g, ' ')
      .replace(/&lt;/g, '<')
      .replace(/&gt;/g, '>')
      .replace(/&amp;/g, '&')
      .replace(/\n\s*\n+/g, '\n');

  const lines = cleanText.split('\n').filter(l => l.trim());

  return lines.map(line => {
    const trimmed = line.trim();
    let heading: number | undefined;
    let align: 'left' | 'center' | 'right' = 'left';
    let isList = false;
    let listBullet = '';
    let processText = trimmed;

    // 识别对齐
    if (trimmed.startsWith('[P_CENTER]')) {
      align = 'center';
      processText = trimmed.replace('[P_CENTER]', '[P]');
    } else if (trimmed.startsWith('[P_RIGHT]')) {
      align = 'right';
      processText = trimmed.replace('[P_RIGHT]', '[P]');
    }

    // 识别标题
    const hMatch = processText.match(/^\[H(\d)\](.*?)\[\/H\d\]$/);
    if (hMatch) {
      heading = parseInt(hMatch[1]);
      processText = hMatch[2];
    }

    // 识别列表
    const liMatch = processText.match(/^\[LI\](.*?)\[\/LI\]$/);
    if (liMatch) {
      isList = true;
      processText = liMatch[1];
      listBullet = /^\s*\d+[.)]/.test(processText) ? '' : '• ';
    }

    // 识别普通段落
    const pMatch = processText.match(/^\[P\](.*?)\[\/P\]$/);
    if (pMatch && !heading && !isList) {
      processText = pMatch[1];
    }

    // 解析加粗/斜体并分割遮罩
    const segments = parseSegmentsWithFormat(processText, masks);

    return {
      segments,
      heading,
      align,
      isList,
      listBullet
    };
  }).filter(p => p.segments.length > 0);
}

function parseSegmentsWithFormat(
    text: string,
    masks: Array<{ text: string; color: string }>
): PreviewSegment[] {
  const segments: PreviewSegment[] = [];

  // 先按格式标记分割
  const formatPattern = /\[B\](.*?)\[\/B\]|\[I\](.*?)\[\/I\]|([^[\]]+)/g;
  let match;

  while ((match = formatPattern.exec(text)) !== null) {
    let segText = match[1] || match[2] || match[3] || '';
    if (!segText.trim()) continue;

    const isBold = !!match[1];
    const isItalic = !!match[2];

    // 在这个片段内查找遮罩
    const maskSegments = splitByMasks(segText, masks, isBold, isItalic);
    segments.push(...maskSegments);
  }

  return segments.length > 0 ? segments : [{ text, isMasked: false }];
}

function splitByMasks(
    text: string,
    masks: Array<{ text: string; color: string }>,
    isBold: boolean = false,
    isItalic: boolean = false
): PreviewSegment[] {
  const segments: PreviewSegment[] = [];
  let remaining = text;

  while (remaining.length > 0) {
    let found = false;

    for (const mask of masks) {
      const cleanMask = mask.text.replace(/&nbsp;/g, ' ').trim();
      if (!cleanMask) continue;

      const pos = remaining.indexOf(cleanMask);
      if (pos !== -1) {
        if (pos > 0) {
          segments.push({
            text: remaining.slice(0, pos),
            isMasked: false,
            isBold,
            isItalic
          });
        }

        segments.push({
          text: cleanMask,
          isMasked: true,
          color: mask.color,
          difficulty: mapColorToDifficulty(mask.color),
          isBold,
          isItalic
        });

        remaining = remaining.slice(pos + cleanMask.length);
        found = true;
        break;
      }
    }

    if (!found) {
      segments.push({
        text: remaining,
        isMasked: false,
        isBold,
        isItalic
      });
      break;
    }
  }

  return segments;
}

function calculateUnderscoreLength(text: string): number {
  // 中文字符宽度 = 2，英文 = 1
  let width = 0;
  for (const char of text) {
    width += (char.charCodeAt(0) > 127) ? 2 : 1;
  }
  // 最小长度3，增加一些余量
  return Math.max(width + 2, 3);
}

function mapColorToDifficulty(color: string): 'easy' | 'medium' | 'hard' {
  const map: Record<string, 'easy' | 'medium' | 'hard'> = {
    green: 'easy',
    yellow: 'medium',
    blue: 'medium',
    red: 'hard'
  };
  return map[color] || 'medium';
}

function difficultyLabel(diff: 'easy' | 'medium' | 'hard'): string {
  const labels = { easy: '⭐ 基础', medium: '⭐⭐ 进阶', hard: '⭐⭐⭐ 难点' };
  return labels[diff];
}

function close() {
  visible.value = false;
}

function printPreview() {
  window.print();
}

async function confirmExport() {
  exporting.value = true;
  try {
    emit('export', exportFormat.value);
    close();
  } finally {
    exporting.value = false;
  }
}

watch(() => visible.value, (val) => {
  if (val) {
    activeTab.value = 'original';
    currentPage.value = 1;
    pageSize.value = 10;
  }
});
</script>

<style scoped>
.export-preview-dialog :deep(.el-dialog__body) {
  padding: 0;
  max-height: 70vh;
  overflow: hidden;
}

.preview-container {
  display: flex;
  flex-direction: column;
  height: 100%;
}

/* 标签栏 */
.preview-tabs {
  display: flex;
  border-bottom: 1px solid #e2e8f0;
  background: #f8fafc;
  padding: 0 16px;
  flex-shrink: 0;
}

.tab-btn {
  padding: 12px 20px;
  border: none;
  background: transparent;
  color: #64748b;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  position: relative;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  gap: 6px;
}

.tab-btn:hover {
  color: #334155;
}

.tab-btn.active {
  color: #667eea;
  background: white;
}

.tab-btn.active::after {
  content: '';
  position: absolute;
  bottom: 0;
  left: 0;
  right: 0;
  height: 2px;
  background: #667eea;
}

.tab-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 18px;
  height: 18px;
  padding: 0 6px;
  background: #667eea;
  color: white;
  border-radius: 10px;
  font-size: 11px;
  font-weight: 600;
}

/* 分页控制栏 */
.pagination-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 20px;
  background: #fff;
  border-bottom: 1px solid #e2e8f0;
  flex-shrink: 0;
  gap: 16px;
}

.page-info {
  font-size: 13px;
  color: #475569;
  white-space: nowrap;
}

.total-items {
  color: #94a3b8;
  margin-left: 4px;
}

.page-controls {
  display: flex;
  align-items: center;
  gap: 8px;
}

.page-btn {
  width: 32px;
  height: 32px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: white;
  color: #475569;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.page-btn:hover:not(:disabled) {
  border-color: #667eea;
  color: #667eea;
}

.page-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.page-numbers {
  display: flex;
  gap: 4px;
}

.page-num {
  min-width: 32px;
  height: 32px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: white;
  color: #475569;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.page-num:hover:not(:disabled):not(.ellipsis) {
  border-color: #667eea;
  color: #667eea;
}

.page-num.active {
  background: #667eea;
  border-color: #667eea;
  color: white;
}

.page-num.ellipsis {
  border: none;
  cursor: default;
  background: transparent;
}

.page-size-selector {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: #475569;
  white-space: nowrap;
}

.page-size-selector select {
  padding: 6px 10px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: white;
  color: #475569;
  font-size: 13px;
  cursor: pointer;
}

/* 预览内容区 */
.preview-section {
  flex: 1;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px 12px;
  border-bottom: 1px dashed #e2e8f0;
  flex-shrink: 0;
}

.section-header h4 {
  margin: 0;
  font-size: 16px;
  color: #1e293b;
}

.hint {
  font-size: 13px;
  color: #94a3b8;
}

.stats-bar {
  margin: 12px 20px;
  padding: 10px 16px;
  background: #f1f5f9;
  border-radius: 8px;
  font-size: 13px;
  color: #475569;
  flex-shrink: 0;
}

.stats-detail {
  color: #64748b;
  margin-left: 8px;
}

/* 可滚动内容区 */
.preview-content {
  flex: 1;
  overflow-y: auto;
  padding: 16px 20px;
  font-size: 15px;
  line-height: 1.8;
  color: #334155;
  scroll-behavior: smooth;
}

/* 自定义滚动条 */
.preview-content::-webkit-scrollbar {
  width: 8px;
}

.preview-content::-webkit-scrollbar-track {
  background: #f1f5f9;
  border-radius: 4px;
}

.preview-content::-webkit-scrollbar-thumb {
  background: #cbd5e1;
  border-radius: 4px;
}

.preview-content::-webkit-scrollbar-thumb:hover {
  background: #94a3b8;
}

/* 段落样式 */
.preview-paragraph {
  margin: 12px 0;
  min-height: 1.5em;
  transition: background-color 0.2s;
}

.preview-paragraph:hover {
  background-color: #f8fafc;
  border-radius: 4px;
  margin-left: -8px;
  margin-right: -8px;
  padding-left: 8px;
  padding-right: 8px;
}

.is-heading {
  font-weight: 700;
  color: #1e293b;
  margin: 20px 0 12px;
}

.h1 { font-size: 26px; }
.h2 { font-size: 22px; }
.h3 { font-size: 18px; }

.is-list {
  padding-left: 20px;
}

.list-bullet {
  color: #667eea;
  margin-right: 8px;
  font-weight: 600;
}

.bold {
  font-weight: 700;
}

.italic {
  font-style: italic;
}

/* 高亮样式（原文模式） */
.highlight-segment {
  padding: 2px 6px;
  border-radius: 4px;
  font-weight: 500;
}

.color-yellow { background: rgba(251, 191, 36, 0.4); border-bottom: 2px solid #fbbf24; }
.color-green { background: rgba(52, 211, 153, 0.4); border-bottom: 2px solid #34d399; }
.color-red { background: rgba(248, 113, 113, 0.4); border-bottom: 2px solid #f87171; }
.color-blue { background: rgba(96, 165, 250, 0.4); border-bottom: 2px solid #60a5fa; }

/* 挖空样式（练习模式） */
.blank-segment {
  display: inline-flex;
  align-items: baseline;
  color: #409eff;
  font-weight: 600;
  cursor: help;
  margin: 0 2px;
}

.blank-num {
  font-size: 12px;
  margin-right: 2px;
}

.blank-line {
  text-decoration: underline;
  text-decoration-style: solid;
  text-underline-offset: 4px;
  letter-spacing: 2px;
}

/* 答案表格 */
.answer-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 14px;
}

.answer-table th {
  position: sticky;
  top: 0;
  background: #f8fafc;
  padding: 12px;
  text-align: left;
  font-weight: 600;
  color: #475569;
  border-bottom: 2px solid #e2e8f0;
  z-index: 1;
}

.answer-table td {
  padding: 12px;
  border-bottom: 1px solid #e2e8f0;
}

.num-cell {
  text-align: center;
  font-weight: 600;
  color: #667eea;
}

.difficulty-badge {
  display: inline-block;
  padding: 4px 10px;
  border-radius: 20px;
  font-size: 12px;
  font-weight: 500;
}

.diff-easy { background: #d1fae5; color: #059669; }
.diff-medium { background: #fef3c7; color: #d97706; }
.diff-hard { background: #fee2e2; color: #dc2626; }

.answer-text {
  display: flex;
  align-items: center;
  gap: 8px;
  font-weight: 500;
  color: #1e293b;
}

.color-dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
}

.dot-yellow { background: #fbbf24; }
.dot-green { background: #34d399; }
.dot-red { background: #f87171; }
.dot-blue { background: #60a5fa; }

.context-cell {
  color: #64748b;
  font-size: 13px;
}

.check-cell {
  text-align: center;
}

.checkbox {
  font-size: 18px;
  color: #94a3b8;
}

/* 空状态 */
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 60px 20px;
  color: #94a3b8;
}

.empty-state p {
  margin-top: 12px;
  font-size: 14px;
}

/* 底部操作栏 */
.preview-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  border-top: 1px solid #e2e8f0;
  background: #f8fafc;
  flex-shrink: 0;
}

.export-options {
  display: flex;
  gap: 20px;
}

.option-label {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  font-size: 14px;
  color: #475569;
}

.option-label input[type="radio"] {
  width: 16px;
  height: 16px;
  accent-color: #667eea;
}

.footer-actions {
  display: flex;
  gap: 12px;
}

.btn-secondary {
  padding: 8px 16px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: white;
  color: #64748b;
  font-size: 14px;
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  gap: 6px;
}

.btn-secondary:hover {
  background: #f1f5f9;
  color: #475569;
}

.btn-primary {
  padding: 8px 20px;
  border: none;
  border-radius: 8px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
  display: flex;
  align-items: center;
  gap: 6px;
}

.btn-primary:hover:not(:disabled) {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.3);
}

.btn-primary:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.loading {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

/* 打印样式 */
@media print {
  .preview-tabs,
  .pagination-bar,
  .preview-footer,
  .section-header {
    display: none !important;
  }

  .preview-section {
    overflow: visible !important;
  }

  .preview-content {
    overflow: visible !important;
    max-height: none !important;
  }
}
</style>