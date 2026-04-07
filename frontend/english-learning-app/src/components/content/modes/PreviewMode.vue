<!-- src/components/modes/PreviewMode.vue -->
<template>
  <div
      class="preview-mode"
      :class="{
        'mask-active': isMaskMode,
        'selecting-mode': isSelecting,
        'all-revealed': allRevealed
      }"
  >
    <div class="content-wrapper" ref="wrapperRef">
      <div
          ref="contentRef"
          class="text-content"
          @mousedown="onMouseDown"
          @mouseup="onMouseUp"
          v-html="sanitizedContent"
      />

      <div class="mask-indicators">
        <div
            v-for="mask in localMasks"
            :key="mask.id"
            class="mask-indicator"
            :class="[
            mask.color,
            {
              'revealed': mask.revealed || allRevealed,
              'selected': selectedMaskId === mask.id
            }
          ]"
            :style="getIndicatorStyle(mask)"
            @click.stop="handleMaskClick(mask)"
        >
          <button
              v-if="isMaskMode && selectedMaskId === mask.id"
              class="delete-btn"
              @click.stop="deleteMask(mask)"
          >
            ×
          </button>
        </div>
      </div>

      <div v-if="isMaskMode && selectionPreview.length > 0" class="selection-preview">
        <div
            v-for="(rect, index) in selectionPreview"
            :key="index"
            class="preview-rect"
            :style="getPreviewStyle(rect)"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue';
import type { HighlightColor } from '@/api/types';
import { ElMessage } from 'element-plus';

const props = defineProps<{
  content: string;
  masks: TextMask[];
  isMaskMode: boolean;
  selectedColor?: HighlightColor;
  allRevealed?: boolean;  // 新增：全部显示控制
}>();

const emit = defineEmits<{
  'update:masks': [masks: TextMask[]];
  'mask-created': [mask: TextMask];
  'mask-deleted': [maskId: string];
  'toggle-mask': [maskId: string];  // 新增：切换单个遮罩
}>();

export interface TextMask {
  id: string;
  text: string;
  color: HighlightColor;
  revealed: boolean;
  rects: TextRect[];
  createdAt: number;
}

export interface TextRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

const wrapperRef = ref<HTMLElement>();
const contentRef = ref<HTMLElement>();
const localMasks = computed(() => props.masks || []);
const isSelecting = ref(false);
const selectionPreview = ref<TextRect[]>([]);
const selectedMaskId = ref<string | null>(null);
const isProcessing = ref(false);

const sanitizedContent = computed(() => {
  if (!props.content) return '<p class="empty-content">暂无内容</p>';
  return props.content
      .replace(/<mark[^>]*class="highlight-[^"]*"[^>]*>(.*?)<\/mark>/gi, '$1')
      .replace(/<mark[^>]*>(.*?)<\/mark>/gi, '$1');
});

function getIndicatorStyle(mask: TextMask) {
  const rect = mask.rects?.[0];
  if (!rect) return { display: 'none' };

  return {
    left: `${rect.x}px`,
    top: `${rect.y}px`,
    width: `${rect.width}px`,
    height: `${rect.height}px`,
  };
}

function getPreviewStyle(rect: TextRect) {
  return {
    left: `${rect.x}px`,
    top: `${rect.y}px`,
    width: `${rect.width}px`,
    height: `${rect.height}px`,
  };
}

function onMouseDown(e: MouseEvent) {
  if (!props.isMaskMode || isProcessing.value) return;

  const target = e.target as HTMLElement;
  if (target.closest('.mask-indicator')) {
    return;
  }

  isSelecting.value = true;
  selectedMaskId.value = null;
  selectionPreview.value = [];

  document.addEventListener('mousemove', onMouseMove);
  document.addEventListener('mouseup', onGlobalMouseUp, { once: true });
}

function onMouseUp() {}

function onGlobalMouseUp() {
  document.removeEventListener('mousemove', onMouseMove);

  if (!props.isMaskMode || !isSelecting.value || isProcessing.value) {
    isSelecting.value = false;
    return;
  }

  isProcessing.value = true;

  try {
    const selection = window.getSelection();
    if (!selection || selection.isCollapsed || selection.rangeCount === 0) {
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    const text = selection.toString().trim();
    if (!text || text.length < 2) {
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    const range = selection.getRangeAt(0);

    if (!contentRef.value) {
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    const containerNode = contentRef.value;
    const commonAncestor = range.commonAncestorContainer;
    const ancestorElement = commonAncestor.nodeType === Node.TEXT_NODE
        ? commonAncestor.parentElement
        : commonAncestor as Element;

    if (!ancestorElement || !containerNode.contains(ancestorElement)) {
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    if (!wrapperRef.value) {
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    const rects = getRangeRects(range);

    if (rects.length === 0) {
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    if (checkOverlap(rects)) {
      ElMessage.warning('选区与现有遮罩重叠');
      selection.removeAllRanges();
      selectionPreview.value = [];
      isSelecting.value = false;
      isProcessing.value = false;
      return;
    }

    createMask(text, rects);
    selection.removeAllRanges();
    selectionPreview.value = [];
  } finally {
    isSelecting.value = false;
    setTimeout(() => isProcessing.value = false, 100);
  }
}

function onMouseMove() {
  if (!props.isMaskMode || !isSelecting.value) return;

  const selection = window.getSelection();
  if (!selection || selection.isCollapsed || selection.rangeCount === 0) {
    selectionPreview.value = [];
    return;
  }

  const range = selection.getRangeAt(0);
  if (!contentRef.value?.contains(range.commonAncestorContainer)) {
    selectionPreview.value = [];
    return;
  }

  selectionPreview.value = getRangeRects(range);
}

function getRangeRects(range: Range): TextRect[] {
  if (!wrapperRef.value) return [];

  const containerRect = wrapperRef.value.getBoundingClientRect();

  if (containerRect.width === 0 || containerRect.height === 0) {
    return [];
  }

  const clientRects = range.getClientRects();
  const rects: TextRect[] = [];

  for (let i = 0; i < clientRects.length; i++) {
    const rect = clientRects[i];

    if (!rect || rect.width < 1 || rect.height < 1) continue;

    const x = rect.left - containerRect.left;
    const y = rect.top - containerRect.top;
    const width = rect.width;
    const height = rect.height;

    if (isNaN(x) || isNaN(y) || isNaN(width) || isNaN(height)) {
      continue;
    }

    rects.push({ x, y, width, height });
  }

  return rects;
}

function checkOverlap(newRects: TextRect[]): boolean {
  for (const mask of localMasks.value) {
    if (!mask.rects || mask.rects.length === 0) continue;

    for (const existingRect of mask.rects) {
      for (const newRect of newRects) {
        if (isRectOverlap(existingRect, newRect)) return true;
      }
    }
  }
  return false;
}

function isRectOverlap(r1: TextRect, r2: TextRect): boolean {
  const buffer = 2;
  return !(r2.x > r1.x + r1.width + buffer ||
      r2.x + r2.width < r1.x - buffer ||
      r2.y > r1.y + r1.height + buffer ||
      r2.y + r2.height < r1.y - buffer);
}

function createMask(text: string, rects: TextRect[]) {
  if (!rects || rects.length === 0) {
    return;
  }
  console.log('=== 创建遮罩 ===');
  console.log('选中文本:', text);
  console.log('文本长度:', text.length);
  console.log('文本Unicode:', Array.from(text).map(c => c.charCodeAt(0)));

  // 检查HTML中是否存在这段文本
  const contentText = contentRef.value?.textContent || '';
  const foundIndex = contentText.indexOf(text);
  console.log('在HTML文本中找到位置:', foundIndex);

  if (foundIndex === -1) {
    // 尝试模糊匹配
    console.warn('精确匹配失败，尝试模糊匹配...');
    // 去除空白后匹配
    const cleanText = text.replace(/\s+/g, ' ').trim();
    const cleanContent = contentText.replace(/\s+/g, ' ').trim();
    const fuzzyIndex = cleanContent.indexOf(cleanText);
    console.log('模糊匹配位置:', fuzzyIndex);
  }

  const newMask: TextMask = {
    id: `mask_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
    text,
    color: props.selectedColor || 'yellow',
    revealed: false,
    rects,
    createdAt: Date.now(),
  };

  const newMasks = [...localMasks.value, newMask];
  emit('update:masks', newMasks);
  emit('mask-created', newMask);

  const shortText = text.length > 20 ? text.slice(0, 20) + '...' : text;
  ElMessage.success(`已创建遮罩："${shortText}"`);
}

function handleMaskClick(mask: TextMask) {
  if (props.isMaskMode) {
    selectedMaskId.value = selectedMaskId.value === mask.id ? null : mask.id;
  } else {
    // 阅读模式下点击切换单个遮罩
    emit('toggle-mask', mask.id);
  }
}

function deleteMask(mask: TextMask) {
  const newMasks = localMasks.value.filter(m => m.id !== mask.id);
  emit('update:masks', newMasks);

  if (selectedMaskId.value === mask.id) selectedMaskId.value = null;
  emit('mask-deleted', mask.id);
  ElMessage.success('遮罩已删除');
}
// 添加调试函数
function debugMaskData() {
  console.log('=== 遮罩数据调试 ===');
  console.log('HTML Content 长度:', props.content?.length);
  console.log('HTML Content 前200字符:', props.content?.substring(0, 200));

  console.log('Masks 数量:', props.masks?.length);
  props.masks?.forEach((mask, idx) => {
    console.log(`Mask ${idx}:`, {
      id: mask.id,
      text: mask.text,
      color: mask.color,
      // 检查文本是否在HTML中存在
      foundInHtml: props.content?.includes(mask.text),
      // 显示文本的Unicode编码，检查隐藏字符
      textCodes: Array.from(mask.text).slice(0, 10).map(c => c.charCodeAt(0))
    });
  });
}

// 在 onMounted 中调用
onMounted(() => {
  debugMaskData();
});

onUnmounted(() => {
  document.removeEventListener('mousemove', onMouseMove);
  document.removeEventListener('mouseup', onGlobalMouseUp);
});

watch(() => props.isMaskMode, (newVal) => {
  if (!newVal) {
    selectedMaskId.value = null;
    isSelecting.value = false;
    selectionPreview.value = [];
    document.removeEventListener('mousemove', onMouseMove);
  }
});
</script>

<style scoped>
.preview-mode {
  position: relative;
}

.content-wrapper {
  position: relative;
  min-height: 300px;
}

.text-content {
  position: relative;
  z-index: 1;
  line-height: 1.8;
  font-size: 15px;
  color: #303133;
  padding: 20px;
  border: 1px solid #ebeef5;
  border-radius: 8px;
  background: #fafafa;
  min-height: 300px;
  user-select: text !important;
  -webkit-user-select: text !important;
  cursor: text;
}

.mask-indicators {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 2;
  pointer-events: none;
}

.mask-indicator {
  position: absolute;
  border-radius: 3px;
  box-sizing: border-box;
  pointer-events: auto;
  cursor: pointer;
  border: none;
  opacity: 1;
}

/* 不透明颜色 */
.mask-indicator.yellow {
  background: #fbbf24;
}

.mask-indicator.green {
  background: #34d399;
}

.mask-indicator.red {
  background: #f87171;
}

.mask-indicator.blue {
  background: #60a5fa;
}

/* 显示状态（全部显示或单个显示）- 变成透明虚线框 */
.mask-indicator.revealed {
  background: transparent !important;
  border: 2px dashed #909399;
  opacity: 0.7;
}

/* 编辑模式 */
.mask-indicator:hover {
  box-shadow: 0 0 0 2px #667eea;
}

.mask-indicator.selected {
  box-shadow: 0 0 0 3px #667eea;
  z-index: 100;
}

.delete-btn {
  position: absolute;
  top: -10px;
  right: -10px;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background: #ef4444;
  color: white;
  border: 2px solid white;
  font-size: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  opacity: 0;
  transition: opacity 0.2s;
  box-shadow: 0 2px 4px rgba(0,0,0,0.2);
}

.mask-indicator:hover .delete-btn,
.mask-indicator.selected .delete-btn {
  opacity: 1;
}

.selection-preview {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 100;
  pointer-events: none;
}

.preview-rect {
  position: absolute;
  background: rgba(102, 126, 234, 0.25);
  border: 2px dashed #667eea;
  border-radius: 3px;
}

.empty-content {
  color: #999;
  text-align: center;
  padding: 40px;
}

.text-content :deep(h1) { font-size: 28px; font-weight: 700; margin: 24px 0 16px; color: #1e293b; }
.text-content :deep(h2) { font-size: 22px; font-weight: 600; margin: 20px 0 12px; color: #334155; }
.text-content :deep(h3) { font-size: 18px; font-weight: 600; margin: 16px 0 10px; color: #475569; }
.text-content :deep(p) { margin: 12px 0; }
.text-content :deep(ul), .text-content :deep(ol) { margin: 12px 0; padding-left: 24px; }
.text-content :deep(li) { margin: 6px 0; }
</style>