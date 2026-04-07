<!-- src/views/RAGCenter.vue -->
<template>
  <div class="rag-center">
    <!-- 英雄区搜索 -->
    <div class="hero-section">
      <div class="hero-content">
        <h1 class="hero-title">
          <span class="gradient-text">智能知识检索</span>
        </h1>
        <p class="hero-subtitle">基于AI语义理解，快速定位笔记内容，一键生成记忆卡片</p>

        <SmartSearchBar
            class="hero-search"
            placeholder="搜索笔记内容，或向AI提问..."
            :loading="searching"
            @search="onSearch"
        />

        <!-- 快捷入口 -->
        <div class="quick-access">
          <div class="access-card" @click="goToRecent">
            <el-icon><Clock /></el-icon>
            <span>最近笔记</span>
          </div>
          <div class="access-card" @click="goToHighlights">
            <el-icon><CollectionTag /></el-icon>
            <span>我的标记</span>
          </div>
          <div class="access-card" @click="goToReview">
            <el-icon><Calendar /></el-icon>
            <span>今日复习</span>
            <el-tag v-if="dueCount > 0" type="danger" size="small" class="due-badge">
              {{ dueCount }}
            </el-tag>
          </div>
        </div>
      </div>
    </div>

    <!-- 统计面板 -->
    <div class="stats-section">
      <div class="stats-grid">
        <div class="stat-card">
          <div class="stat-icon blue"><el-icon><Document /></el-icon></div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.totalNotes }}</div>
            <div class="stat-label">笔记总数</div>
          </div>
        </div>
        <div class="stat-card">
          <div class="stat-icon purple"><el-icon><DataLine /></el-icon></div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.indexedChunks }}</div>
            <div class="stat-label">已索引片段</div>
          </div>
        </div>
        <div class="stat-card">
          <div class="stat-icon orange"><el-icon><Search /></el-icon></div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.totalSearches }}</div>
            <div class="stat-label">累计检索</div>
          </div>
        </div>
        <div class="stat-card">
          <div class="stat-icon green"><el-icon><CircleCheck /></el-icon></div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.cardsCreated }}</div>
            <div class="stat-label">生成卡片</div>
          </div>
        </div>
      </div>
    </div>

    <!-- 最近检索历史 -->
    <div v-if="searchHistory.length > 0" class="history-section">
      <h3 class="section-title">最近搜索</h3>
      <div class="history-list">
        <div
            v-for="(item, index) in searchHistory"
            :key="index"
            class="history-item"
            @click="onSearch(item.query)"
        >
          <el-icon><Search /></el-icon>
          <span class="history-query">{{ item.query }}</span>
          <span class="history-time">{{ formatTime(item.time) }}</span>
          <span class="history-results">{{ item.resultCount }} 个结果</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useRouter } from 'vue-router';
import { ElMessage } from 'element-plus';
import {
  Clock, CollectionTag, Calendar, Document,
  DataLine, Search, CircleCheck
} from '@element-plus/icons-vue';
import SmartSearchBar from '@/components/rag/SmartSearchBar.vue';
import ragService from '@/api/service/ragService';

const router = useRouter();
const searching = ref(false);
const dueCount = ref(3);

const stats = ref({
  totalNotes: 0,
  indexedChunks: 0,
  totalSearches: 0,
  cardsCreated: 0
});

const searchHistory = ref<Array<{
  query: string;
  time: Date;
  resultCount: number;
}>>([]);

onMounted(async () => {
  // 加载统计数据
  loadStats();
  loadSearchHistory();
});

function loadStats() {
  // 从 localStorage 或 API 获取统计数据
  stats.value = {
    totalNotes: 128,
    indexedChunks: 456,
    totalSearches: 89,
    cardsCreated: 234
  };
}

function loadSearchHistory() {
  const history = localStorage.getItem('rag_search_history');
  if (history) {
    const queries = JSON.parse(history).slice(0, 5);
    searchHistory.value = queries.map((q: string) => ({
      query: q,
      time: new Date(),
      resultCount: Math.floor(Math.random() * 20) + 1
    }));
  }
}

async function onSearch(query: string) {
  if (!query.trim()) return;

  searching.value = true;

  try {
    const response = await ragService.search({
      query: query.trim(),
      topK: 10
    });

    // 保存搜索历史
    const history = JSON.parse(localStorage.getItem('rag_search_history') || '[]');
    const newHistory = [query, ...history.filter((h: string) => h !== query)].slice(0, 10);
    localStorage.setItem('rag_search_history', JSON.stringify(newHistory));

    // 跳转到结果页
    router.push({
      path: '/rag/results',
      query: { q: query },
      state: {
        results: response.results,
        suggestions: response.suggestions
      }
    });
  } catch (error) {
    ElMessage.error('搜索失败：' + (error as Error).message);
  } finally {
    searching.value = false;
  }
}

function goToRecent() {
  router.push('/notes/recent');
}

function goToHighlights() {
  router.push('/notes/highlights');
}

function goToReview() {
  router.push('/review');
}

function formatTime(time: Date): string {
  const now = new Date();
  const diff = now.getTime() - new Date(time).getTime();
  const minutes = Math.floor(diff / 60000);

  if (minutes < 1) return '刚刚';
  if (minutes < 60) return `${minutes}分钟前`;
  if (minutes < 1440) return `${Math.floor(minutes / 60)}小时前`;
  return `${Math.floor(minutes / 1440)}天前`;
}
</script>

<style scoped>
.rag-center {
  min-height: 100vh;
  background: linear-gradient(135deg, #f8fafc 0%, #f1f5f9 100%);
  padding: 40px 24px;
}

/* 英雄区 */
.hero-section {
  max-width: 800px;
  margin: 0 auto 60px;
  text-align: center;
}

.hero-content {
  padding: 60px 40px;
  background: white;
  border-radius: 24px;
  box-shadow: 0 4px 24px rgba(0,0,0,0.06);
}

.hero-title {
  font-size: 42px;
  font-weight: 700;
  margin: 0 0 16px;
  letter-spacing: -0.5px;
}

.gradient-text {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.hero-subtitle {
  font-size: 16px;
  color: #64748b;
  margin: 0 0 32px;
}

.hero-search {
  max-width: 600px;
  margin: 0 auto 32px;
}

/* 快捷入口 */
.quick-access {
  display: flex;
  justify-content: center;
  gap: 16px;
  flex-wrap: wrap;
}

.access-card {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 14px 24px;
  background: #f8fafc;
  border-radius: 12px;
  cursor: pointer;
  transition: all 0.2s;
  position: relative;
  font-size: 14px;
  color: #475569;
  font-weight: 500;
}

.access-card:hover {
  background: #f1f5f9;
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0,0,0,0.08);
}

.access-card .el-icon {
  font-size: 18px;
  color: #667eea;
}

.due-badge {
  position: absolute;
  top: -6px;
  right: -6px;
  border-radius: 10px;
  padding: 2px 8px;
  font-size: 11px;
  font-weight: 600;
}

/* 统计面板 */
.stats-section {
  max-width: 1000px;
  margin: 0 auto 40px;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 20px;
}

.stat-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 24px;
  background: white;
  border-radius: 16px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.04);
  transition: all 0.2s;
}

.stat-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 20px rgba(0,0,0,0.08);
}

.stat-icon {
  width: 48px;
  height: 48px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 24px;
}

.stat-icon.blue {
  background: #eff6ff;
  color: #3b82f6;
}

.stat-icon.purple {
  background: #f5f3ff;
  color: #8b5cf6;
}

.stat-icon.orange {
  background: #fff7ed;
  color: #f97316;
}

.stat-icon.green {
  background: #f0fdf4;
  color: #22c55e;
}

.stat-info {
  flex: 1;
}

.stat-value {
  font-size: 28px;
  font-weight: 700;
  color: #1e293b;
  line-height: 1;
  margin-bottom: 4px;
}

.stat-label {
  font-size: 13px;
  color: #64748b;
}

/* 历史记录 */
.history-section {
  max-width: 800px;
  margin: 0 auto;
}

.section-title {
  font-size: 18px;
  font-weight: 600;
  color: #1e293b;
  margin: 0 0 16px;
  padding-left: 8px;
}

.history-list {
  background: white;
  border-radius: 16px;
  overflow: hidden;
  box-shadow: 0 2px 12px rgba(0,0,0,0.04);
}

.history-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 24px;
  cursor: pointer;
  transition: all 0.2s;
  border-bottom: 1px solid #f1f5f9;
}

.history-item:last-child {
  border-bottom: none;
}

.history-item:hover {
  background: #f8fafc;
}

.history-item .el-icon {
  color: #94a3b8;
  font-size: 16px;
}

.history-query {
  flex: 1;
  font-size: 14px;
  color: #334155;
  font-weight: 500;
}

.history-time {
  font-size: 12px;
  color: #94a3b8;
}

.history-results {
  font-size: 12px;
  color: #667eea;
  font-weight: 500;
  padding: 4px 10px;
  background: #f5f3ff;
  border-radius: 20px;
}

/* 响应式 */
@media (max-width: 768px) {
  .stats-grid {
    grid-template-columns: repeat(2, 1fr);
  }

  .hero-title {
    font-size: 32px;
  }

  .quick-access {
    flex-direction: column;
    align-items: stretch;
  }

  .access-card {
    justify-content: center;
  }
}
</style>