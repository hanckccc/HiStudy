<!-- src/components/memory/ReviewSession.vue -->
<template>
  <div class="review-session" :class="{ 'mini-mode': miniMode }">
    <!-- 头部信息 -->
    <div v-if="!miniMode" class="session-header">
      <div class="session-title">
        <el-icon><Timer /></el-icon>
        <span>复习会话</span>
        <el-tag size="small" type="info">
          {{ sessionProgress.completed }}/{{ sessionProgress.total }}
        </el-tag>
      </div>

      <div class="session-stats">
        <div class="stat-item">
          <span class="stat-label">正确率</span>
          <span class="stat-value" :class="rateClass">
            {{ Math.round(sessionProgress.correctRate * 100) }}%
          </span>
        </div>
        <div class="stat-item">
          <span class="stat-label">预计剩余</span>
          <span class="stat-value">{{ formatTime(sessionProgress.estimatedRemainingMs) }}</span>
        </div>
      </div>

      <el-button
          v-if="!miniMode"
          circle
          @click="pauseSession"
      >
        <el-icon><VideoPause v-if="!isPaused" /><VideoPlay v-else /></el-icon>
      </el-button>
    </div>

    <!-- 卡片区域 -->
    <div class="card-container">
      <Transition name="card-slide" mode="out-in">
        <MemoryCard
            v-if="currentCard"
            :key="currentCard.id"
            :unit="currentCard"
            :card-state="cardState"
            :current-index="currentIndex"
            :total-count="sessionQueue.length"
            :source-note-name="getNoteName(currentCard.nodeId)"
            @reveal="handleReveal"
            @rate="handleRate"
        />

        <!-- 完成状态 -->
        <div v-else-if="!loading && sessionQueue.length === 0" class="session-complete">
          <el-result
              icon="success"
              title="复习完成！"
              :sub-title="`本次复习 ${sessionHistory.length} 张卡片，正确率 ${Math.round(sessionProgress.correctRate * 100)}%`"
          >
            <template #extra>
              <el-button type="primary" @click="startNewSession">再来一组</el-button>
              <el-button @click="closeSession">关闭</el-button>
            </template>
          </el-result>
        </div>
      </Transition>
    </div>

    <!-- Mini模式下的简化控制 -->
    <div v-if="miniMode" class="mini-controls">
      <el-button
          v-if="cardState === 'question'"
          type="primary"
          size="small"
          @click="handleReveal"
      >
        显示答案
      </el-button>
      <template v-else>
        <el-button-group>
          <el-button
              v-for="i in [0, 3, 5]"
              :key="i"
              :type="i >= 3 ? 'success' : 'danger'"
              size="small"
              @click="handleRate(i)"
          >
            {{ i }}
          </el-button>
        </el-button-group>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Timer, VideoPause, VideoPlay } from '@element-plus/icons-vue';
import { useMemoryStore } from '@/stores/memory/useMemoryStore';
import MemoryCard from './MemoryCard.vue';

const props = defineProps<{
  miniMode?: boolean;  // Mini悬浮窗模式
}>();

const emit = defineEmits<{
  close: [];
  'new-session': [];
}>();

const memoryStore = useMemoryStore();

// 从store解构状态
const {
  currentCard,
  cardState,
  currentIndex,
  sessionQueue,
  sessionHistory,
  sessionProgress,
  loading,
} = memoryStore;

const isPaused = ref(false);

// 计算属性
const rateClass = computed(() => {
  const rate = sessionProgress.correctRate;
  if (rate >= 0.8) return 'excellent';
  if (rate >= 0.6) return 'good';
  return 'needs-improvement';
});

// 方法
function handleReveal() {
  memoryStore.revealAnswer();
}

async function handleRate(score: number) {
  const hasMore = await memoryStore.submitRating(score);
  if (!hasMore && props.miniMode) {
    emit('close');
  }
}

function pauseSession() {
  isPaused.value = !isPaused.value;
  // 实际暂停逻辑
}

function startNewSession() {
  emit('new-session');
}

function closeSession() {
  emit('close');
}

function formatTime(ms: number): string {
  const minutes = Math.ceil(ms / 60000);
  if (minutes < 60) return `${minutes}分钟`;
  const hours = Math.floor(minutes / 60);
  return `${hours}小时${minutes % 60}分钟`;
}

function getNoteName(nodeId: number): string {
  // 从treeStore查找笔记名称
  // 简化实现
  return '';
}
</script>

<style scoped>
.review-session {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--bg-color, #f5f7fa);
}

.session-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  background: white;
  border-bottom: 1px solid var(--border-color);
  gap: 16px;
}

.session-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 16px;
  font-weight: 600;
}

.session-stats {
  display: flex;
  gap: 24px;
  flex: 1;
  justify-content: center;
}

.stat-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
}

.stat-label {
  font-size: 12px;
  color: var(--text-secondary);
}

.stat-value {
  font-size: 18px;
  font-weight: 600;
  color: var(--text-primary);
}

.stat-value.excellent { color: #10b981; }
.stat-value.good { color: #3b82f6; }
.stat-value.needs-improvement { color: #f59e0b; }

.card-container {
  flex: 1;
  padding: 20px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
}

.session-complete {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
}

/* Mini模式 */
.review-session.mini-mode {
  width: 320px;
  height: 400px;
  border-radius: 12px;
  overflow: hidden;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.12);
}

.mini-mode .card-container {
  padding: 12px;
}

.mini-controls {
  padding: 12px;
  background: white;
  border-top: 1px solid var(--border-color);
  display: flex;
  justify-content: center;
}

/* 卡片切换动画 */
.card-slide-enter-active,
.card-slide-leave-active {
  transition: all 0.3s ease;
}

.card-slide-enter-from {
  opacity: 0;
  transform: translateX(30px);
}

.card-slide-leave-to {
  opacity: 0;
  transform: translateX(-30px);
}
</style>