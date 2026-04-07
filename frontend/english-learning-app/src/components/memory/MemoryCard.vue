<!-- src/components/memory/MemoryCard.vue -->
<template>
  <div
      class="memory-card"
      :class="[
      `status-${unit?.status}`,
      `state-${cardState}`,
      { 'eye-care': eyeCareMode }
    ]"
      @keydown="handleKeydown"
      tabindex="0"
  >
    <!-- 进度条 -->
    <div class="card-progress">
      <div
          class="progress-fill"
          :style="{ width: `${progressPercent}%` }"
      ></div>
      <span class="progress-text">{{ currentIndex + 1 }} / {{ totalCount }}</span>
    </div>

    <!-- 状态徽章 -->
    <div class="status-badges">
      <el-tag
          v-if="unit?.status"
          :type="statusTagType"
          size="small"
          effect="light"
      >
        {{ statusLabel }}
      </el-tag>
      <el-tag
          v-if="unit?.srs.intervalDays > 0"
          type="info"
          size="small"
      >
        间隔 {{ formatInterval(unit.srs.intervalDays) }}
      </el-tag>
    </div>

    <!-- 问题区域（挖空显示） -->
    <div class="question-section" @click="handleQuestionClick">
      <div class="context-before" v-if="contextBefore">{{ contextBefore }}</div>

      <div class="cloze-container">
        <span class="text-before">{{ textBefore }}</span>

        <!-- 挖空区域 -->
        <div
            class="cloze-blank"
            :class="{ 'revealed': cardState !== 'question' }"
            @click.stop="reveal"
        >
          <template v-if="cardState === 'question'">
            <span class="blank-hint">?</span>
            <span class="blank-hint-text">点击查看</span>
          </template>
          <template v-else>
            <span class="answer-text">{{ unit?.answer }}</span>
          </template>
        </div>

        <span class="text-after">{{ textAfter }}</span>
      </div>

      <div class="context-after" v-if="contextAfter">{{ contextAfter }}</div>
    </div>

    <!-- 答案区域（评分按钮） -->
    <Transition name="slide-up">
      <div v-if="cardState !== 'question'" class="rating-section">
        <div class="rating-hint">刚才回想难度如何？</div>
        <div class="rating-buttons">
          <button
              v-for="rating in ratings"
              :key="rating.score"
              class="rating-btn"
              :class="`rating-${rating.score}`"
              :style="{ '--rating-color': rating.color }"
              @click="rate(rating.score)"
              :title="`${rating.shortcut}: ${rating.desc}`"
          >
            <span class="rating-score">{{ rating.score }}</span>
            <span class="rating-label">{{ rating.label }}</span>
            <span class="rating-shortcut">{{ rating.shortcut }}</span>
          </button>
        </div>
      </div>
    </Transition>

    <!-- 底部信息 -->
    <div class="card-footer">
      <div class="source-info" v-if="sourceNoteName">
        <el-icon><Document /></el-icon>
        <span>{{ sourceNoteName }}</span>
      </div>
      <div class="keyboard-hint" v-if="settings.enableKeyboardShortcuts">
        空格显示答案 · 0-5评分
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Document } from '@element-plus/icons-vue';
import type { MemoryUnit, CardState, HighlightColor } from '@/api/types';
import { HIGHLIGHT_COLORS, QUALITY_RATINGS } from '@/api/types';
import { useSettingsStore } from '@/stores/settingsStore';

const props = defineProps<{
  unit: MemoryUnit | undefined;
  cardState: CardState;
  currentIndex: number;
  totalCount: number;
  sourceNoteName?: string;
}>();

const emit = defineEmits<{
  reveal: [];
  rate: [score: number];
}>();

const settingsStore = useSettingsStore();
const eyeCareMode = computed(() => settingsStore.eyeCareMode);
const settings = computed(() => ({
  enableKeyboardShortcuts: true, // 可从store读取
}));

// 进度百分比
const progressPercent = computed(() => {
  if (props.totalCount === 0) return 0;
  return ((props.currentIndex + 1) / props.totalCount) * 100;
});

// 解析挖空内容
const parsedQuestion = computed(() => {
  if (!props.unit) return { before: '', blank: '', after: '' };

  const q = props.unit.question;
  // 问题格式: "context_before____context_after"
  const parts = q.split('____');
  if (parts.length === 2) {
    return {
      before: parts[0],
      blank: props.unit.answer,
      after: parts[1],
    };
  }
  return { before: q, blank: props.unit.answer, after: '' };
});

const contextBefore = computed(() => {
  // 从fullContext提取更多上下文
  return props.unit?.fullContext?.slice(0, 50) || '';
});

const contextAfter = computed(() => '');
const textBefore = computed(() => parsedQuestion.value.before);
const textAfter = computed(() => parsedQuestion.value.after);

// 状态标签
const statusTagType = computed(() => {
  const map: Record<string, string> = {
    new: 'info',
    learning: 'warning',
    review: 'success',
    mastered: 'success',
    lapsed: 'danger',
  };
  return map[props.unit?.status || 'new'];
});

const statusLabel = computed(() => {
  const map: Record<string, string> = {
    new: '新卡片',
    learning: '学习中',
    review: '待复习',
    mastered: '已掌握',
    lapsed: '已遗忘',
  };
  return map[props.unit?.status || 'new'];
});

// 评分配置
const ratings = QUALITY_RATINGS;

// 方法
function reveal() {
  if (props.cardState === 'question') {
    emit('reveal');
  }
}

function rate(score: number) {
  emit('rate', score);
}

function handleQuestionClick() {
  reveal();
}

function handleKeydown(e: KeyboardEvent) {
  if (!settings.value.enableKeyboardShortcuts) return;

  if (e.code === 'Space') {
    e.preventDefault();
    reveal();
  }

  if (props.cardState !== 'question') {
    const num = parseInt(e.key);
    if (num >= 0 && num <= 5) {
      e.preventDefault();
      rate(num);
    }
  }
}

function formatInterval(days: number): string {
  if (days === 0) return '今天';
  if (days === 1) return '明天';
  if (days < 7) return `${days}天后`;
  if (days < 30) return `${Math.ceil(days / 7)}周后`;
  return `${Math.ceil(days / 30)}月后`;
}
</script>

<style scoped>
.memory-card {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 24px;
  background: var(--card-bg, #ffffff);
  border-radius: 16px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.08);
  min-height: 300px;
  outline: none;
  transition: all 0.3s ease;
}

.memory-card.eye-care {
  --card-bg: #faf8f0;
  --text-primary: #4a4a3a;
  --text-secondary: #6b6b5a;
}

/* 进度条 */
.card-progress {
  position: relative;
  height: 4px;
  background: var(--el-fill-color);
  border-radius: 2px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, #667eea 0%, #764ba2 100%);
  transition: width 0.3s ease;
}

.progress-text {
  position: absolute;
  right: 0;
  top: -20px;
  font-size: 12px;
  color: var(--text-secondary, #6b7280);
}

/* 状态徽章 */
.status-badges {
  display: flex;
  gap: 8px;
}

/* 问题区域 */
.question-section {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 20px;
  background: var(--el-fill-color-light, #f3f4f6);
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.2s;
}

.question-section:hover {
  background: var(--el-fill-color, #e5e7eb);
}

.context-before,
.context-after {
  font-size: 14px;
  color: var(--text-secondary, #6b7280);
  font-style: italic;
}

.cloze-container {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  font-size: 18px;
  line-height: 1.8;
  color: var(--text-primary, #1f2937);
}

.cloze-blank {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 80px;
  padding: 4px 16px;
  background: linear-gradient(135deg, #fee2e2 0%, #fecaca 100%);
  border: 2px dashed #ef4444;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
}

.cloze-blank.revealed {
  background: linear-gradient(135deg, #d1fae5 0%, #a7f3d0 100%);
  border-style: solid;
  border-color: #10b981;
}

.blank-hint {
  font-size: 20px;
  color: #ef4444;
  font-weight: bold;
}

.blank-hint-text {
  font-size: 12px;
  color: #ef4444;
  margin-left: 4px;
}

.answer-text {
  color: #059669;
  font-weight: 600;
}

/* 评分区域 */
.rating-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
  animation: slideUp 0.3s ease;
}

@keyframes slideUp {
  from {
    opacity: 0;
    transform: translateY(20px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.rating-hint {
  text-align: center;
  font-size: 14px;
  color: var(--text-secondary);
}

.rating-buttons {
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 8px;
}

.rating-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 12px 4px;
  border: 2px solid transparent;
  border-radius: 10px;
  background: var(--el-fill-color-light);
  cursor: pointer;
  transition: all 0.2s;
  position: relative;
}

.rating-btn:hover {
  transform: translateY(-2px);
  border-color: var(--rating-color);
  background: var(--rating-color)15;
}

.rating-score {
  font-size: 20px;
  font-weight: bold;
  color: var(--rating-color);
}

.rating-label {
  font-size: 11px;
  color: var(--text-secondary);
}

.rating-shortcut {
  position: absolute;
  top: 2px;
  right: 4px;
  font-size: 10px;
  color: var(--text-secondary);
  opacity: 0.6;
}

/* 底部 */
.card-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 12px;
  color: var(--text-secondary);
}

.source-info {
  display: flex;
  align-items: center;
  gap: 4px;
}

.keyboard-hint {
  opacity: 0.6;
}

/* 过渡动画 */
.slide-up-enter-active,
.slide-up-leave-active {
  transition: all 0.3s ease;
}

.slide-up-enter-from,
.slide-up-leave-to {
  opacity: 0;
  transform: translateY(20px);
}

/* 响应式 */
@media (max-width: 600px) {
  .rating-buttons {
    grid-template-columns: repeat(3, 1fr);
  }

  .cloze-container {
    font-size: 16px;
  }
}
</style>