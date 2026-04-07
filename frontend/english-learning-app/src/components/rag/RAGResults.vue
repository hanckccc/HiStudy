<!-- src/components/rag/RAGResults.vue -->
<template>
  <div class="rag-results-page">
    <!-- 顶部搜索栏（固定） -->
    <div class="results-header-sticky">
      <div class="header-content">
        <button class="back-btn" @click="$router.back()">
          <el-icon><ArrowLeft /></el-icon>
        </button>

        <SmartSearchBar
            :initial-query="query"
            class="header-search"
            @search="onReSearch"
        />

        <div class="view-toggle">
          <button
              :class="{ active: viewMode === 'list' }"
              @click="viewMode = 'list'"
          >
            <el-icon><List /></el-icon>
          </button>
          <button
              :class="{ active: viewMode === 'split' }"
              @click="viewMode = 'split'"
          >
            <el-icon><Grid /></el-icon>
          </button>
        </div>
      </div>

      <!-- 筛选栏 -->
      <div class="filter-bar">
        <div class="filter-stats">
          <span class="stat-item">
            <el-icon><Document /></el-icon>
            {{ results.length }} 个片段
          </span>
          <span class="stat-item">
            <el-icon><Collection /></el-icon>
            {{ uniqueNotes.length }} 个笔记
          </span>
          <span v-if="suggestions.length > 0" class="stat-item highlight">
            <el-icon><Mic /></el-icon>
            {{ suggestions.length }} 个挖空建议
          </span>
        </div>

        <div class="filter-actions">
          <el-slider
              v-model="relevanceThreshold"
              :min="0"
              :max="100"
              :step="10"
              show-stops
              class="relevance-slider"
          />
          <span class="threshold-label">相关度 ≥ {{ relevanceThreshold }}%</span>

          <el-checkbox v-model="autoSelectAll" @change="toggleSelectAll">
            全选
          </el-checkbox>
        </div>
      </div>
    </div>

    <!-- 主内容区 -->
    <div class="results-main" :class="`view-${viewMode}`">
      <!-- 左侧：结果列表 -->
      <div class="results-list-panel">
        <div v-if="filteredResults.length === 0" class="empty-results">
          <el-empty description="未找到符合条件的片段" />
        </div>

        <div
            v-for="(result, index) in filteredResults"
            :key="result.chunk_id"
            class="result-card"
            :class="{
            'is-selected': selectedChunks.has(result.chunk_id),
            'high-relevance': result.score > 0.85,
            'medium-relevance': result.score > 0.7 && result.score <= 0.85,
            'expanded': expandedCard === result.chunk_id
          }"
            @click="selectChunk(result)"
        >
          <!-- 相关性指示条 -->
          <div class="relevance-bar" :style="{ width: `${result.score * 100}%` }" />

          <div class="card-header">
            <div class="header-left">
              <el-checkbox
                  :model-value="selectedChunks.has(result.chunk_id)"
                  @click.stop
                  @change="toggleChunkSelection(result)"
              />
              <span class="result-index">#{{ index + 1 }}</span>
              <el-tag
                  :type="scoreTagType(result.score)"
                  size="small"
                  effect="dark"
                  class="score-tag"
              >
                {{ (result.score * 100).toFixed(0) }}%
              </el-tag>
            </div>
            <span class="note-title">{{ result.metadata.title }}</span>
          </div>

          <div class="card-content">
            <p class="content-text">{{ result.content }}</p>

            <!-- 展开后的挖空建议 -->
            <div v-if="expandedCard === result.chunk_id" class="expanded-panel">
              <div class="panel-section">
                <div class="section-title">
                  <el-icon><EditPen /></el-icon>
                  挖空建议
                </div>
                <div class="cloze-suggestions">
                  <div
                      v-for="sugg in getSuggestionsForChunk(result)"
                      :key="sugg.text"
                      class="suggestion-chip"
                      :class="`color-${sugg.suggested_color}`"
                      @click.stop="toggleSuggestion(sugg)"
                  >
                    <el-checkbox
                        :model-value="selectedSuggestions.has(sugg.text)"
                        @click.stop
                    />
                    <span class="sugg-text">{{ sugg.text }}</span>
                    <span class="sugg-context">{{ sugg.context_before }}...{{ sugg.context_after }}</span>
                  </div>
                </div>
              </div>

              <div class="panel-actions">
                <el-button
                    size="small"
                    @click.stop="viewInContext(result)"
                >
                  <el-icon><View /></el-icon>
                  查看上下文
                </el-button>
                <el-button
                    type="primary"
                    size="small"
                    @click.stop="quickCreateCloze(result)"
                >
                  <el-icon><Plus /></el-icon>
                  快速生成挖空
                </el-button>
              </div>
            </div>
          </div>

          <div class="card-footer">
            <div class="footer-left">
              <span class="meta-item">
                <el-icon><Clock /></el-icon>
                第 {{ result.metadata.chunk_index + 1 }} 段
              </span>
            </div>
            <button
                class="expand-btn"
                @click.stop="toggleExpand(result.chunk_id)"
            >
              <el-icon v-if="expandedCard !== result.chunk_id"><ArrowDown /></el-icon>
              <el-icon v-else><ArrowUp /></el-icon>
              {{ expandedCard === result.chunk_id ? '收起' : '展开' }}
            </button>
          </div>
        </div>
      </div>

      <!-- 右侧：操作面板（可折叠） -->
      <div class="action-panel" :class="{ collapsed: panelCollapsed }">
        <button class="panel-toggle" @click="panelCollapsed = !panelCollapsed">
          <el-icon v-if="panelCollapsed"><ArrowLeft /></el-icon>
          <el-icon v-else><ArrowRight /></el-icon>
        </button>

        <div v-if="!panelCollapsed" class="panel-content">
          <div class="panel-header">
            <h3>生成记忆卡片</h3>
            <span class="sub-title">从检索结果创建挖空</span>
          </div>

          <!-- 已选统计 -->
          <div class="selection-stats">
            <div class="stat-row">
              <span class="stat-label">已选片段</span>
              <span class="stat-value">{{ selectedChunks.size }}</span>
            </div>
            <div class="stat-row">
              <span class="stat-label">挖空建议</span>
              <span class="stat-value">{{ selectedSuggestions.size }}</span>
            </div>
            <div class="stat-row highlight">
              <span class="stat-label">预计生成</span>
              <span class="stat-value">{{ estimatedCards }}</span>
            </div>
          </div>

          <!-- 颜色分布预览 -->
          <div v-if="colorDistribution.length > 0" class="color-preview">
            <div class="preview-title">难度分布</div>
            <div class="color-bars">
              <div
                  v-for="item in colorDistribution"
                  :key="item.color"
                  class="color-bar"
                  :class="`color-${item.color}`"
                  :style="{ width: `${item.percentage}%` }"
                  :title="`${item.label}: ${item.count}`"
              />
            </div>
            <div class="color-legend">
              <span
                  v-for="item in colorDistribution"
                  :key="item.color"
                  class="legend-item"
              >
                <span class="dot" :class="`dot-${item.color}`" />
                {{ item.label }} {{ item.count }}
              </span>
            </div>
          </div>

          <!-- 生成按钮 -->
          <div class="generate-section">
            <el-button
                type="primary"
                size="large"
                class="generate-btn"
                :disabled="estimatedCards === 0"
                :loading="generating"
                @click="generateMemoryCards"
            >
              <el-icon v-if="!generating"><Magic /></el-icon>
              <span>生成 {{ estimatedCards }} 张记忆卡片</span>
            </el-button>

            <el-button
                text
                size="small"
                class="clear-btn"
                @click="clearSelection"
            >
              清空选择
            </el-button>
          </div>

          <!-- 高级选项 -->
          <div class="advanced-options">
            <el-divider>高级选项</el-divider>

            <el-form :model="options" label-position="top" size="small">
              <el-form-item label="自动提取关键概念">
                <el-switch v-model="options.autoExtract" />
              </el-form-item>
              <el-form-item label="关联到计划">
                <el-select v-model="options.planId" placeholder="选择计划（可选）">
                  <el-option label="不关联" :value="null" />
                  <el-option
                      v-for="plan in availablePlans"
                      :key="plan.id"
                      :label="plan.name"
                      :value="plan.id"
                  />
                </el-select>
              </el-form-item>
              <el-form-item label="批量操作">
                <el-checkbox v-model="options.skipConfirmation">跳过确认</el-checkbox>
              </el-form-item>
            </el-form>
          </div>
        </div>
      </div>
    </div>

    <!-- 知识详情弹窗 -->
    <KnowledgeModal
        v-model="showKnowledgeModal"
        :result="selectedResult"
        @create-cloze="handleCreateCloze"
        @jump-note="handleJumpToNote"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useRouter } from 'vue-router';
import { ElMessage } from 'element-plus';
import {
  ArrowLeft, List, Grid, Document, Collection, Mic,
  EditPen, View, Plus, Clock, ArrowDown, ArrowUp
} from '@element-plus/icons-vue';
import SmartSearchBar from './SmartSearchBar.vue';
import KnowledgeModal from './KnowledgeModal.vue';
import type { SearchResult, ClozeSuggestion } from '@/api/types';
import ragService from '@/api/service/ragService';

const props = defineProps<{
  query: string;
  results: SearchResult[];
  suggestions: ClozeSuggestion[];
}>();

const router = useRouter();

// 视图状态
const viewMode = ref<'list' | 'split'>('list');
const relevanceThreshold = ref(0);
const expandedCard = ref<string | null>(null);
const panelCollapsed = ref(false);
const selectedChunks = ref<Set<string>>(new Set());
const selectedSuggestions = ref<Set<string>>(new Set());
const generating = ref(false);
const autoSelectAll = ref(false);
const showKnowledgeModal = ref(false);
const selectedResult = ref<SearchResult | null>(null);

// 选项
const options = ref({
  autoExtract: true,
  planId: null as number | null,
  skipConfirmation: false
});

// 模拟可用计划（实际应从API获取）
const availablePlans = ref([
  { id: 1, name: '英语学习计划' },
  { id: 2, name: '前端技术栈' }
]);

// 过滤后的结果
const filteredResults = computed(() => {
  return props.results.filter(r => r.score * 100 >= relevanceThreshold.value);
});

// 唯一笔记数
const uniqueNotes = computed(() => {
  return [...new Set(props.results.map(r => r.node_id))];
});

// 预估卡片数
const estimatedCards = computed(() => {
  let count = selectedSuggestions.value.size;
  if (options.value.autoExtract) {
    count += selectedChunks.value.size * 2;
  }
  return Math.min(count, 20);
});

// 颜色分布
const colorDistribution = computed(() => {
  const dist = { red: 0, yellow: 0, blue: 0, green: 0 };
  const labels = { red: '难点', yellow: '重点', blue: '疑问', green: '掌握' };

  props.suggestions.forEach(s => {
    if (selectedSuggestions.value.has(s.text)) {
      dist[s.suggested_color as keyof typeof dist]++;
    }
  });

  const total = Object.values(dist).reduce((a, b) => a + b, 0);
  if (total === 0) return [];

  return Object.entries(dist)
      .filter(([, count]) => count > 0)
      .map(([color, count]) => ({
        color,
        count,
        label: labels[color as keyof typeof labels],
        percentage: (count / total) * 100
      }));
});

function scoreTagType(score: number): string {
  if (score > 0.85) return 'danger';
  if (score > 0.7) return 'warning';
  if (score > 0.5) return 'info';
  return 'success';
}

function getSuggestionsForChunk(result: SearchResult): ClozeSuggestion[] {
  return props.suggestions.filter(s =>
      result.content.includes(s.text) ||
      s.context_before.includes(result.content.slice(0, 50))
  );
}

function toggleExpand(chunkId: string) {
  expandedCard.value = expandedCard.value === chunkId ? null : chunkId;
}

function selectChunk(result: SearchResult) {
  selectedResult.value = result;
  showKnowledgeModal.value = true;
}

function toggleChunkSelection(result: SearchResult) {
  if (selectedChunks.value.has(result.chunk_id)) {
    selectedChunks.value.delete(result.chunk_id);
  } else {
    selectedChunks.value.add(result.chunk_id);
  }
}

function toggleSuggestion(sugg: ClozeSuggestion) {
  if (selectedSuggestions.value.has(sugg.text)) {
    selectedSuggestions.value.delete(sugg.text);
  } else {
    selectedSuggestions.value.add(sugg.text);
  }
}

function toggleSelectAll() {
  if (autoSelectAll.value) {
    filteredResults.value.forEach(r => selectedChunks.value.add(r.chunk_id));
  } else {
    selectedChunks.value.clear();
  }
}

function clearSelection() {
  selectedChunks.value.clear();
  selectedSuggestions.value.clear();
  autoSelectAll.value = false;
}

function onReSearch(query: string) {
  router.push({ path: '/rag/search', query: { q: query } });
}

function viewInContext(result: SearchResult) {
  router.push({
    path: '/note',
    query: {
      id: result.node_id,
      highlight: result.chunk_id
    }
  });
}

function quickCreateCloze(result: SearchResult) {
  ElMessage.success('已生成挖空卡片');
}

function handleCreateCloze(result: SearchResult) {
  ElMessage.success('正在生成记忆卡片...');
}

function handleJumpToNote(nodeId: number) {
  router.push({ path: '/note', query: { id: nodeId } });
}

async function generateMemoryCards() {
  generating.value = true;
  await new Promise(r => setTimeout(r, 1500));
  generating.value = false;
  ElMessage.success(`成功生成 ${estimatedCards.value} 张记忆卡片！`);
  clearSelection();
}
</script>

<style scoped>
.rag-results-page {
  min-height: 100vh;
  background: #f8fafc;
}

/* 固定头部 */
.results-header-sticky {
  position: sticky;
  top: 0;
  z-index: 100;
  background: rgba(255, 255, 255, 0.95);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid #e2e8f0;
  padding: 16px 24px;
}

.header-content {
  display: flex;
  align-items: center;
  gap: 16px;
  max-width: 1400px;
  margin: 0 auto;
}

.back-btn {
  width: 40px;
  height: 40px;
  border: none;
  border-radius: 12px;
  background: #f1f5f9;
  color: #64748b;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.back-btn:hover {
  background: #e2e8f0;
  color: #475569;
}

.header-search {
  flex: 1;
  max-width: 600px;
}

.view-toggle {
  display: flex;
  gap: 4px;
  padding: 4px;
  background: #f1f5f9;
  border-radius: 10px;
}

.view-toggle button {
  padding: 8px 12px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #64748b;
  cursor: pointer;
  transition: all 0.2s;
}

.view-toggle button.active {
  background: white;
  color: #667eea;
  box-shadow: 0 2px 4px rgba(0,0,0,0.06);
}

/* 筛选栏 */
.filter-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  max-width: 1400px;
  margin: 16px auto 0;
  padding-top: 16px;
  border-top: 1px dashed #e2e8f0;
}

.filter-stats {
  display: flex;
  gap: 20px;
}

.stat-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: #64748b;
}

.stat-item.highlight {
  color: #667eea;
  font-weight: 500;
}

.filter-actions {
  display: flex;
  align-items: center;
  gap: 16px;
}

.relevance-slider {
  width: 120px;
}

.threshold-label {
  font-size: 12px;
  color: #94a3b8;
  min-width: 80px;
}

/* 主内容区 */
.results-main {
  display: flex;
  max-width: 1400px;
  margin: 0 auto;
  padding: 24px;
  gap: 24px;
  min-height: calc(100vh - 200px);
}

.results-list-panel {
  flex: 1;
  min-width: 0;
}

/* 结果卡片 */
.result-card {
  background: white;
  border-radius: 12px;
  border: 2px solid transparent;
  margin-bottom: 16px;
  overflow: hidden;
  transition: all 0.2s;
  cursor: pointer;
  position: relative;
}

.result-card:hover {
  border-color: #e2e8f0;
  box-shadow: 0 4px 12px rgba(0,0,0,0.06);
}

.result-card.is-selected {
  border-color: #667eea;
  background: #f5f3ff;
}

.result-card.high-relevance {
  border-left: 4px solid #ef4444;
}

.result-card.medium-relevance {
  border-left: 4px solid #f59e0b;
}

.relevance-bar {
  position: absolute;
  top: 0;
  left: 0;
  height: 3px;
  background: linear-gradient(90deg, #667eea 0%, #764ba2 100%);
  opacity: 0.6;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 16px;
  border-bottom: 1px solid #f1f5f9;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.result-index {
  font-size: 12px;
  color: #94a3b8;
  font-weight: 600;
}

.note-title {
  font-size: 13px;
  color: #64748b;
  font-weight: 500;
}

.card-content {
  padding: 16px;
}

.content-text {
  margin: 0;
  font-size: 14px;
  line-height: 1.7;
  color: #334155;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.result-card.expanded .content-text {
  -webkit-line-clamp: unset;
}

/* 展开面板 */
.expanded-panel {
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px dashed #e2e8f0;
}

.panel-section {
  margin-bottom: 16px;
}

.section-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: #475569;
  margin-bottom: 12px;
}

.cloze-suggestions {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.suggestion-chip {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 10px;
  border: 1px solid #e2e8f0;
  transition: all 0.2s;
}

.suggestion-chip:hover {
  border-color: #cbd5e1;
  background: #f8fafc;
}

.suggestion-chip.color-red {
  background: #fef2f2;
  border-color: #fecaca;
}

.suggestion-chip.color-yellow {
  background: #fefce8;
  border-color: #fde047;
}

.suggestion-chip.color-blue {
  background: #eff6ff;
  border-color: #bfdbfe;
}

.suggestion-chip.color-green {
  background: #f0fdf4;
  border-color: #86efac;
}

.sugg-text {
  font-weight: 500;
  color: #1e293b;
}

.sugg-context {
  font-size: 12px;
  color: #94a3b8;
  flex: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.panel-actions {
  display: flex;
  gap: 12px;
  justify-content: flex-end;
}

.card-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 16px;
  background: #f8fafc;
  border-top: 1px solid #f1f5f9;
}

.meta-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #94a3b8;
}

.expand-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: none;
  border-radius: 8px;
  background: white;
  color: #64748b;
  font-size: 12px;
  cursor: pointer;
  transition: all 0.2s;
}

.expand-btn:hover {
  background: #e2e8f0;
}

/* 右侧面板 */
.action-panel {
  width: 320px;
  flex-shrink: 0;
  background: white;
  border-radius: 16px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.06);
  position: relative;
  transition: all 0.3s;
}

.action-panel.collapsed {
  width: 48px;
}

.panel-toggle {
  position: absolute;
  left: -12px;
  top: 24px;
  width: 24px;
  height: 48px;
  border: none;
  border-radius: 12px 0 0 12px;
  background: white;
  box-shadow: -2px 0 8px rgba(0,0,0,0.06);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  color: #64748b;
  z-index: 10;
}

.panel-content {
  padding: 24px;
  height: 100%;
  overflow-y: auto;
}

.panel-header {
  margin-bottom: 20px;
}

.panel-header h3 {
  margin: 0 0 4px;
  font-size: 18px;
  color: #1e293b;
}

.sub-title {
  font-size: 13px;
  color: #94a3b8;
}

/* 统计区 */
.selection-stats {
  background: #f8fafc;
  border-radius: 12px;
  padding: 16px;
  margin-bottom: 20px;
}

.stat-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 0;
  border-bottom: 1px dashed #e2e8f0;
}

.stat-row:last-child {
  border-bottom: none;
}

.stat-row.highlight {
  color: #667eea;
  font-weight: 600;
}

.stat-label {
  font-size: 13px;
  color: #64748b;
}

.stat-value {
  font-size: 15px;
  font-weight: 600;
  color: #1e293b;
}

/* 颜色分布 */
.color-preview {
  margin-bottom: 20px;
}

.preview-title {
  font-size: 12px;
  color: #94a3b8;
  margin-bottom: 10px;
}

.color-bars {
  display: flex;
  height: 8px;
  border-radius: 4px;
  overflow: hidden;
  margin-bottom: 10px;
}

.color-bar {
  height: 100%;
  transition: all 0.3s;
}

.color-bar.color-red { background: #ef4444; }
.color-bar.color-yellow { background: #f59e0b; }
.color-bar.color-blue { background: #3b82f6; }
.color-bar.color-green { background: #10b981; }

.color-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
}

.legend-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #64748b;
}

.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.dot-red { background: #ef4444; }
.dot-yellow { background: #f59e0b; }
.dot-blue { background: #3b82f6; }
.dot-green { background: #10b981; }

/* 生成按钮 */
.generate-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-bottom: 20px;
}

.generate-btn {
  width: 100%;
  height: 48px;
  border-radius: 12px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border: none;
  font-size: 15px;
  font-weight: 600;
}

.generate-btn:disabled {
  background: #e2e8f0;
  color: #94a3b8;
}

.clear-btn {
  color: #94a3b8;
}

/* 空状态 */
.empty-results {
  padding: 60px 20px;
}
</style>