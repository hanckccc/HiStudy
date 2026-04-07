<!-- src/components/pomodoro/PomodoroRestView.vue -->
<template>
  <div class="rest-view" :class="[restType, { 'auto-starting': autoStartCountdown > 0 }]">
    <!-- 背景氛围 -->
    <div class="rest-bg">
      <div class="rest-aurora"></div>
      <div class="rest-particles">
        <div v-for="n in 20" :key="n" class="particle" :style="particleStyle(n)"></div>
      </div>
    </div>

    <!-- 弹幕层（休息建议） -->
    <DanmakuLayer
        v-if="danmakuEnabled"
        :enabled="true"
        mode="rest"
        :remaining-seconds="remainingSeconds"
        :total-seconds="totalSeconds"
        :progress="progressPercent"
    />

    <!-- 主内容 -->
    <div class="rest-content">
      <!-- 休息类型标识 -->
      <div class="rest-type-badge">
        <div class="type-icon">
          <span v-if="restType === 'short'">☕</span>
          <span v-else>🌴</span>
        </div>
        <div class="type-text">
          <h2>{{ restType === 'short' ? '短休息' : '长休息' }}</h2>
          <p>{{ restType === 'short' ? '放松一下，准备下一次专注' : '好好休息一下，你已经很努力了' }}</p>
        </div>
      </div>

      <!-- 倒计时 -->
      <div class="rest-timer" :class="{ 'pulse': remainingSeconds <= 10 && autoStartCountdown === 0 }">
        <div class="timer-ring">
          <svg class="progress-ring" :width="300" :height="300">
            <defs>
              <linearGradient id="restGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                <stop offset="0%" :stop-color="restType === 'short' ? '#10b981' : '#8b5cf6'" stop-opacity="0.3" />
                <stop offset="100%" :stop-color="restType === 'short' ? '#10b981' : '#8b5cf6'" stop-opacity="1" />
              </linearGradient>
            </defs>
            <circle
                class="progress-bg"
                cx="150"
                cy="150"
                r="140"
                fill="none"
                stroke="rgba(255,255,255,0.1)"
                stroke-width="6"
            />
            <circle
                class="progress-fill"
                cx="150"
                cy="150"
                r="140"
                fill="none"
                stroke="url(#restGradient)"
                stroke-width="6"
                stroke-linecap="round"
                :stroke-dasharray="circumference"
                :stroke-dashoffset="strokeOffset"
                transform="rotate(-90 150 150)"
            />
          </svg>

          <div class="timer-display">
            <span class="minutes">{{ displayMinutes }}</span>
            <span class="separator">:</span>
            <span class="seconds">{{ displaySeconds }}</span>
          </div>
        </div>
      </div>

      <!-- 自动开始倒计时提示 -->
      <Transition name="fade-up">
        <div v-if="autoStartCountdown > 0" class="auto-start-hint">
          <div class="hint-content">
            <span class="hint-icon">⏱️</span>
            <span class="hint-text">{{ autoStartText }}</span>
          </div>
          <div class="countdown-bar">
            <div class="countdown-fill" :style="{ width: `${(autoStartCountdown / 5) * 100}%` }"></div>
          </div>
        </div>
      </Transition>

      <!-- 统计信息 -->
      <div class="rest-stats">
        <div class="stat-item">
          <span class="stat-value">{{ completedFocusCount }}</span>
          <span class="stat-label">已完成专注</span>
        </div>
        <div class="stat-divider"></div>
        <div class="stat-item">
          <span class="stat-value">{{ nextBreakType }}</span>
          <span class="stat-label">下次休息</span>
        </div>
      </div>
    </div>

    <!-- 底部控制 -->
    <div class="rest-controls">
      <button class="control-btn skip" @click="handleSkip">
        <el-icon><Right /></el-icon>
        <span>跳过休息</span>
      </button>

      <button v-if="!isRunning" class="control-btn resume" @click="handleResume">
        <el-icon><VideoPlay /></el-icon>
        <span>继续休息</span>
      </button>
      <button v-else class="control-btn pause" @click="handlePause">
        <el-icon><VideoPause /></el-icon>
        <span>暂停</span>
      </button>

      <button class="control-btn stop" @click="handleStop">
        <el-icon><CircleClose /></el-icon>
        <span>结束</span>
      </button>
    </div>

    <!-- 休息完成弹窗 -->
    <Transition name="scale-in">
      <div v-if="showCompleteModal" class="complete-modal">
        <div class="modal-content">
          <div class="modal-icon">🎉</div>
          <h3>休息完成！</h3>
          <p>准备好开始下一次专注了吗？</p>

          <div class="modal-actions">
            <button class="btn-secondary" @click="handleEndRest">
              结束休息
            </button>
            <button class="btn-primary" @click="handleStartNextFocus">
              <el-icon><VideoPlay /></el-icon>
              开始专注
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { VideoPlay, VideoPause, CircleClose, Right } from '@element-plus/icons-vue';
import DanmakuLayer from './DanmakuLayer.vue';
import { useSettingsStore } from '@/stores/settingsStore';

const props = defineProps<{
  restType: 'short' | 'long';
  duration: number;              // 休息时长（秒）
  completedFocusCount: number;   // 已完成专注次数
  focusCountBeforeLongBreak: number;
  danmakuEnabled: boolean;
  autoStartNext?: boolean;       // 是否自动开始下一个
}>();

const emit = defineEmits<{
  skip: [];                      // 跳过休息
  complete: [];                  // 休息完成
  startNext: [];                 // 开始下一次专注
  end: [];                       // 结束休息（不开始专注）
}>();

const settingsStore = useSettingsStore();

// 状态
const remainingSeconds = ref(props.duration);
const totalSeconds = ref(props.duration);
const isRunning = ref(true);
const isPaused = ref(false);
const showCompleteModal = ref(false);
const autoStartCountdown = ref(0);
let timerInterval: ReturnType<typeof setInterval> | null = null;
let autoStartTimer: ReturnType<typeof setInterval> | null = null;

// 计算属性
const circumference = 2 * Math.PI * 140;
const strokeOffset = computed(() => {
  const progress = (totalSeconds.value - remainingSeconds.value) / totalSeconds.value;
  return circumference - (progress * circumference);
});

const displayMinutes = computed(() => Math.floor(remainingSeconds.value / 60).toString().padStart(2, '0'));
const displaySeconds = computed(() => Math.floor(remainingSeconds.value % 60).toString().padStart(2, '0'));
const progressPercent = computed(() => (totalSeconds.value - remainingSeconds.value) / totalSeconds.value);

// 计算下次休息类型（与全局一致）
const nextBreakType = computed(() => {
  const nextCount = props.completedFocusCount + 1;
  if (nextCount % props.focusCountBeforeLongBreak === 0) {
    return '长休息';
  }
  return '短休息';
});

const autoStartText = computed(() => {
  if (settingsStore.pomodoroAutoStartFocus) {
    return `${autoStartCountdown.value}秒后开始专注`;
  }
  return `${autoStartCountdown.value}秒后自动结束`;
});

// 方法
const startTimer = () => {
  if (timerInterval) return;
  isRunning.value = true;
  isPaused.value = false;

  timerInterval = setInterval(() => {
    if (remainingSeconds.value > 0) {
      remainingSeconds.value--;
    } else {
      handleComplete();
    }
  }, 1000);
};

const pauseTimer = () => {
  if (timerInterval) {
    clearInterval(timerInterval);
    timerInterval = null;
  }
  isRunning.value = false;
  isPaused.value = true;
};

const handleComplete = () => {
  pauseTimer();
  showCompleteModal.value = true;

  // 自动开始倒计时
  if (settingsStore.pomodoroAutoStartFocus || !settingsStore.pomodoroAutoStartFocus) {
    autoStartCountdown.value = 5;
    autoStartTimer = setInterval(() => {
      autoStartCountdown.value--;
      if (autoStartCountdown.value <= 0) {
        clearInterval(autoStartTimer!);
        if (settingsStore.pomodoroAutoStartFocus) {
          handleStartNextFocus();
        } else {
          handleEndRest();
        }
      }
    }, 1000);
  }
};

const handleSkip = () => {
  pauseTimer();
  emit('skip');
};

const handlePause = () => {
  pauseTimer();
};

const handleResume = () => {
  startTimer();
};

const handleStop = () => {
  pauseTimer();
  emit('end');
};

const handleEndRest = () => {
  if (autoStartTimer) {
    clearInterval(autoStartTimer);
  }
  showCompleteModal.value = false;
  emit('end');
};

const handleStartNextFocus = () => {
  if (autoStartTimer) {
    clearInterval(autoStartTimer);
  }
  showCompleteModal.value = false;
  emit('startNext');
};

const particleStyle = (n: number) => ({
  left: `${Math.random() * 100}%`,
  animationDelay: `${Math.random() * 5}s`,
  animationDuration: `${10 + Math.random() * 10}s`,
});

// 生命周期
onMounted(() => {
  startTimer();
});

onUnmounted(() => {
  pauseTimer();
  if (autoStartTimer) {
    clearInterval(autoStartTimer);
  }
});
</script>

<style scoped>
@import "@/styles/pomodoro/pomodoro-rest-view.css";
</style>