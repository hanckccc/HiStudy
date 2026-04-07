<!-- src/components/rag/ReviewAssistant.vue -->
<template>
  <div v-if="currentCard" class="review-assistant">
    <!-- 悬浮触发按钮 -->
    <button
        class="assistant-trigger"
        :class="{ 'has-context': hasContext }"
        @click="togglePanel"
    >
      <el-icon><Magic /></el-icon>
      <span class="trigger-badge" v-if="contextResults.length > 0">
        {{ contextResults.length }}
      </span>
    </button>

    <!-- 上下文面板 -->
    <transition name="slide">
      <div v-if="showPanel" class="context-panel">
        <div class="panel-header">
          <h4>相关知识</h4>
          <span class="panel-subtitle">AI找到 {{ contextResults.length }} 个关联片段</span>
          <button class="close-btn" @click="showPanel = false">
            <el-icon><Close /></el-icon>
          </button>
        </div>

        <div class="panel-content">
          <div
              v-for="result in contextResults"
              :key="result.chunk_id"
              class="context-item"
              @click="showDetail(result)"
          >
            <div class="item-score">
              <el-progress
                  type="circle"
                  :percentage="Math.round(result.score * 100)"
                  :width="40"
                  :stroke-width="3"
                  :color="scoreColor(result.score)"
              />
            </div>
            <div class="item-content">
              <div class="item-title">{{ result.metadata.title }}</div>
              <div class="item-text">{{ result.content.slice(0, 80) }}...</div>
            </div>
          </div>
        </div>

        <div class="panel-footer">
          <el-button
              size="small"
              text
              @click="searchMore"
          >
            <el-icon><Search /></el-icon>
            搜索更多
          </el-button>
        </div>
      </div>
    </transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { Magic, Close, Search } from '@element-plus/icons-vue';
import ragService from '@/api/service/ragService';
import type { MemoryUnit } from '@/api/types';

const props = defineProps<{
  currentCard: MemoryUnit | null;
}>();

const showPanel = ref(false);
const contextResults = ref<any[]>([]);
const hasContext = computed(() => contextResults.value.length > 0);

// 当卡片变化时自动检索相关知识
watch(() => props.currentCard, async (card) => {
  if (!card) {
    contextResults.value = [];
    return;
  }

  // 使用卡片的问题和答案作为检索查询
  const query = `${card.question} ${card.answer}`;

  try {
    const resp = await ragService.search({
      query,
      topK: 5,
      filterNodeIds: [card.nodeId] // 优先同一笔记
    });

    contextResults.value = resp.results.filter(r => r.score > 0.6);
  } catch (e) {
    console.error('检索相关知识失败:', e);
  }
}, { immediate: true });

function togglePanel() {
  showPanel.value = !showPanel.value;
}

function scoreColor(score: number) {
  if (score > 0.8) return '#ef4444';
  if (score > 0.6) return '#f59e0b';
  return '#3b82f6';
}

function showDetail(result: any) {
  // 显示详情或跳转
}

function searchMore() {
  // 打开完整搜索
}
</script>

<style scoped>
.review-assistant {
  position: fixed;
  right: 24px;
  bottom: 100px;
  z-index: 100;
}

.assistant-trigger {
  width: 56px;
  height: 56px;
  border-radius: 50%;
  border: none;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  font-size: 24px;
  cursor: pointer;
  box-shadow: 0 4px 16px rgba(102, 126, 234, 0.4);
  transition: all 0.3s;
  position: relative;
}

.assistant-trigger:hover {
  transform: scale(1.1);
}

.assistant-trigger.has-context {
  animation: pulse 2s infinite;
}

@keyframes pulse {
  0%, 100% { box-shadow: 0 4px 16px rgba(102, 126, 234, 0.4); }
  50% { box-shadow: 0 4px 24px rgba(102, 126, 234, 0.6); }
}

.trigger-badge {
  position: absolute;
  top: -4px;
  right: -4px;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: #ef4444;
  color: white;
  font-size: 12px;
  font-weight: 600;
  display: flex;
  align-items: center;
  justify-content: center;
}

/* 面板 */
.context-panel {
  position: absolute;
  right: 72px;
  bottom: 0;
  width: 360px;
  background: white;
  border-radius: 16px;
  box-shadow: 0 8px 32px rgba(0,0,0,0.15);
  overflow: hidden;
}

.panel-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 20px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
}

.panel-header h4 {
  margin: 0;
  font-size: 16px;
}

.panel-subtitle {
  font-size: 12px;
  opacity: 0.9;
  flex: 1;
}

.close-btn {
  width: 32px;
  height: 32px;
  border: none;
  border-radius: 8px;
  background: rgba(255,255,255,0.2);
  color: white;
  cursor: pointer;
}

.panel-content {
  max-height: 400px;
  overflow-y: auto;
  padding: 12px;
}

.context-item {
  display: flex;
  gap: 12px;
  padding: 12px;
  border-radius: 10px;
  cursor: pointer;
  transition: all 0.2s;
  margin-bottom: 8px;
}

.context-item:hover {
  background: #f8fafc;
}

.item-content {
  flex: 1;
  min-width: 0;
}

.item-title {
  font-size: 13px;
  font-weight: 600;
  color: #1e293b;
  margin-bottom: 4px;
}

.item-text {
  font-size: 12px;
  color: #64748b;
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.panel-footer {
  padding: 12px 16px;
  border-top: 1px solid #e2e8f0;
  display: flex;
  justify-content: center;
}

/* 动画 */
.slide-enter-active,
.slide-leave-active {
  transition: all 0.3s ease;
}

.slide-enter-from,
.slide-leave-to {
  opacity: 0;
  transform: translateX(20px);
}
</style>