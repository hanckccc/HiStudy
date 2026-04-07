<!-- src/components/rag/KnowledgeModal.vue -->
<template>
  <el-dialog
      v-model="visible"
      :title="result?.metadata.title"
      width="800px"
      class="knowledge-modal"
      destroy-on-close
  >
    <div class="modal-content">
      <!-- 相关性指示 -->
      <div class="relevance-header">
        <el-progress
            :percentage="Math.round((result?.score || 0) * 100)"
            :color="progressColors"
            :stroke-width="8"
            class="relevance-progress"
        />
        <span class="relevance-text">{{ relevanceLabel }}</span>
      </div>

      <!-- 原文高亮展示 -->
      <div class="content-display">
        <div class="text-block">
          <span class="context-before">{{ contextBefore }}</span>
          <span class="highlight-text" :class="`color-${suggestedColor}`">
            {{ result?.content }}
          </span>
          <span class="context-after">{{ contextAfter }}</span>
        </div>
      </div>

      <!-- 关联信息 -->
      <div class="relation-info">
        <div class="info-section">
          <div class="section-title">来自笔记</div>
          <div class="note-card" @click="jumpToNote">
            <el-icon><Document /></el-icon>
            <span>{{ result?.metadata.title }}</span>
            <el-icon class="jump-icon"><ArrowRight /></el-icon>
          </div>
        </div>

        <div v-if="relatedChunks.length > 0" class="info-section">
          <div class="section-title">相关片段</div>
          <div class="related-list">
            <div
                v-for="chunk in relatedChunks"
                :key="chunk.chunk_id"
                class="related-item"
                @click="switchChunk(chunk)"
            >
              <span class="rel-score">{{ (chunk.score * 100).toFixed(0) }}%</span>
              <span class="rel-text">{{ chunk.content.slice(0, 60) }}...</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 底部操作 -->
    <template #footer>
      <div class="modal-footer">
        <el-button @click="visible = false">关闭</el-button>
        <el-button type="primary" @click="createCloze">
          <el-icon><EditPen /></el-icon>
          生成挖空卡片
        </el-button>
      </div>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Document, ArrowRight, EditPen } from '@element-plus/icons-vue';
import type { SearchResult } from '@/api/types';

const props = defineProps<{
  modelValue: boolean;
  result: SearchResult | null;
  contextBefore?: string;
  contextAfter?: string;
  relatedChunks?: SearchResult[];
}>();

const emit = defineEmits<{
  'update:modelValue': [value: boolean];
  'create-cloze': [result: SearchResult];
  'jump-note': [nodeId: number];
  'switch-chunk': [chunk: SearchResult];
}>();

const visible = computed({
  get: () => props.modelValue,
  set: (v) => emit('update:modelValue', v)
});

const progressColors = [
  { color: '#ef4444', percentage: 90 },
  { color: '#f59e0b', percentage: 70 },
  { color: '#3b82f6', percentage: 50 },
  { color: '#10b981', percentage: 30 }
];

const relevanceLabel = computed(() => {
  const s = props.result?.score || 0;
  if (s > 0.9) return '高度相关';
  if (s > 0.75) return '非常相关';
  if (s > 0.6) return '比较相关';
  return '可能相关';
});

const suggestedColor = computed(() => props.result?.suggested_color || 'yellow');

function createCloze() {
  if (props.result) {
    emit('create-cloze', props.result);
    visible.value = false;
  }
}

function jumpToNote() {
  if (props.result) {
    emit('jump-note', props.result.node_id);
    visible.value = false;
  }
}

function switchChunk(chunk: SearchResult) {
  emit('switch-chunk', chunk);
}
</script>

<style scoped>
.knowledge-modal :deep(.el-dialog__header) {
  margin: 0;
  padding: 20px 24px;
  border-bottom: 1px solid #e2e8f0;
}

.knowledge-modal :deep(.el-dialog__body) {
  padding: 0;
}

.modal-content {
  padding: 24px;
}

.relevance-header {
  display: flex;
  align-items: center;
  gap: 16px;
  margin-bottom: 24px;
}

.relevance-progress {
  flex: 1;
}

.relevance-text {
  font-size: 13px;
  color: #64748b;
  font-weight: 500;
}

/* 内容展示 */
.content-display {
  background: #f8fafc;
  border-radius: 12px;
  padding: 20px;
  margin-bottom: 24px;
}

.text-block {
  font-size: 15px;
  line-height: 1.8;
  color: #334155;
}

.context-before,
.context-after {
  color: #94a3b8;
}

.highlight-text {
  color: #1e293b;
  font-weight: 500;
  padding: 2px 6px;
  border-radius: 4px;
  background: rgba(102, 126, 234, 0.1);
}

.highlight-text.color-red {
  background: rgba(239, 68, 68, 0.1);
  color: #dc2626;
}

.highlight-text.color-yellow {
  background: rgba(245, 158, 11, 0.1);
  color: #d97706;
}

.highlight-text.color-blue {
  background: rgba(59, 130, 246, 0.1);
  color: #2563eb;
}

.highlight-text.color-green {
  background: rgba(16, 185, 129, 0.1);
  color: #059669;
}

/* 关联信息 */
.relation-info {
  display: grid;
  gap: 20px;
}

.section-title {
  font-size: 12px;
  color: #94a3b8;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  margin-bottom: 10px;
}

.note-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  background: white;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  cursor: pointer;
  transition: all 0.2s;
}

.note-card:hover {
  border-color: #667eea;
  background: #f5f3ff;
}

.jump-icon {
  margin-left: auto;
  color: #94a3b8;
}

.related-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.related-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  background: white;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
}

.related-item:hover {
  background: #f1f5f9;
}

.rel-score {
  font-size: 12px;
  font-weight: 600;
  color: #667eea;
  min-width: 40px;
}

.rel-text {
  font-size: 13px;
  color: #64748b;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
}
</style>