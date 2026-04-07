<!-- src/components/pomodoro/PomodoroFocus.vue -->
<template>
  <Teleport to="body">
    <Transition name="focus-zoom">
      <div
          v-if="visible"
          class="focus-mode"
          :class="{
          'ui-hidden': uiHidden && !isCompleted,
          'completed': isCompleted,
          'running': isRunning,
          'has-danmaku': showDanmaku
        }"
          :data-type="config.type"
          @mousemove="handleMouseMove"
          @click="handleClick"
      >
        <!-- 动态背景 -->
        <div class="immersive-bg">
          <div class="aurora-bg" :style="{ '--type-color': typeColor }">
            <div class="aurora aurora-1"></div>
            <div class="aurora aurora-2"></div>
            <div class="aurora aurora-3"></div>
          </div>
          <div class="particles-container">
            <div v-for="n in 30" :key="n" class="particle" :style="particleStyle(n)"></div>
          </div>
          <div class="mesh-gradient"></div>
        </div>

        <!-- 弹幕层 -->
        <DanmakuLayer
            v-if="showDanmaku"
            :enabled="isRunning || isPaused"
            mode="focus"
            :remaining-seconds="localRemainingSeconds"
            :total-seconds="totalSeconds"
            :progress="progressPercent"
            @milestone="onMilestone"
            class="danmaku-layer"
        />

        <!-- 完成庆祝弹幕 -->
        <CelebrationDanmaku v-if="isCompleted" :duration="3000" class="celebration-layer"/>

        <!-- CSS 动画主视觉 - 替代 Lottie -->
        <div class="visual-hero" :class="{ 'breathing': isRunning }">
          <div class="hero-icon-container" :style="{ '--type-color': typeColor }">
            <div class="hero-ring ring-1"></div>
            <div class="hero-ring ring-2"></div>
            <div class="hero-ring ring-3"></div>
            <div class="hero-core">
              <el-icon :size="80" :color="typeColor">
                <component :is="typeIcon"/>
              </el-icon>
            </div>
            <div class="hero-particles">
              <span v-for="n in 8" :key="n" class="hero-particle"></span>
            </div>
          </div>
        </div>

        <!-- 唯一的 AudioPlayer 组件实例 -->
        <AudioPlayer
            v-if="shouldShowAudioPlayer"
            ref="audioPlayerRef"
            :src="currentMusicSrc"
            :autoplay="shouldAutoPlay"
            :volume="musicStore.volume"
            @play="onAudioPlay"
            @pause="onAudioPause"
            @error="onAudioError"
            style="position: absolute; opacity: 0; pointer-events: none; width: 0; height: 0;"
        />

        <!-- 主计时器 -->
        <div class="timer-container" :class="{ 'glow': isCompleted }">
          <div class="timer-ring">
            <svg class="progress-ring" :width="400" :height="400">
              <defs>
                <linearGradient id="progressGradient" x1="0%" y1="0%" x2="100%" y2="0%">
                  <stop offset="0%" :stop-color="typeColor" stop-opacity="0.3"/>
                  <stop offset="100%" :stop-color="typeColor" stop-opacity="1"/>
                </linearGradient>
                <filter id="glow">
                  <feGaussianBlur stdDeviation="3" result="coloredBlur"/>
                  <feMerge>
                    <feMergeNode in="coloredBlur"/>
                    <feMergeNode in="SourceGraphic"/>
                  </feMerge>
                </filter>
              </defs>
              <circle
                  class="progress-bg"
                  cx="200"
                  cy="200"
                  r="190"
                  fill="none"
                  stroke="rgba(255,255,255,0.1)"
                  stroke-width="4"
              />
              <circle
                  class="progress-fill"
                  cx="200"
                  cy="200"
                  r="190"
                  fill="none"
                  stroke="url(#progressGradient)"
                  stroke-width="4"
                  stroke-linecap="round"
                  :stroke-dasharray="circumference"
                  :stroke-dashoffset="strokeOffset"
                  filter="url(#glow)"
                  transform="rotate(-90 200 200)"
              />
            </svg>

            <div class="timer-content">
              <div class="time-display" :class="{ 'pulse': isRunning }">
                <span class="time-minutes">{{ timeDigits.minutes }}</span>
                <span class="time-separator">:</span>
                <span class="time-seconds">{{ timeDigits.seconds }}</span>
              </div>
              <div v-if="isRunning" class="time-milliseconds">.{{ timeDigits.milliseconds }}</div>
            </div>
          </div>

          <!-- 状态徽章 -->
          <Transition name="badge-pop">
            <div class="status-badge" :class="statusClass" :key="statusText">
              <div class="badge-icon">
                <div class="status-icon-anim" :class="statusClass">
                  <el-icon :size="24" v-if="isRunning"><VideoPlay /></el-icon>
                  <el-icon :size="24" v-else-if="isPaused"><VideoPause /></el-icon>
                  <el-icon :size="24" v-else-if="isCompleted"><CircleCheck /></el-icon>
                  <el-icon :size="24" v-else><Timer /></el-icon>
                </div>
              </div>
              <span>{{ statusText }}</span>
            </div>
          </Transition>
        </div>

        <!-- 完成庆祝层 -->
        <Transition name="celebration">
          <div v-if="isCompleted" class="completion-overlay">
            <div class="celebration-visual">
              <div class="success-ring"></div>
              <div class="success-icon">🎉</div>
            </div>
            <div class="celebration-content">
              <h2 class="celebration-title">专注达成！</h2>
              <p class="celebration-subtitle">你已完成 {{ config.name }}</p>
              <div class="stats-grid">
                <div class="stat-item">
                  <div class="stat-value">{{ completedDuration }}</div>
                  <div class="stat-label">专注分钟</div>
                </div>
                <div class="stat-divider"></div>
                <div class="stat-item">
                  <div class="stat-value">{{ globalCompletedFocusCount }}</div>
                  <div class="stat-label">本日番茄</div>
                </div>
              </div>

              <div v-if="restMode !== 'silent'" class="rest-hint">
                <div class="rest-hint-icon">☕</div>
                <div class="rest-hint-text">
                  <p>准备进入{{ nextRestType === 'long' ? '长休息' : '短休息' }}</p>
                  <span>{{ Math.floor(nextRestDuration / 60) }}分钟</span>
                </div>
              </div>
            </div>
          </div>
        </Transition>

        <!-- UI 控制层 -->
        <div class="focus-ui" :class="{ 'hidden': uiHidden && !isCompleted }">
          <div class="focus-header">
            <div class="header-glass">
              <div class="type-icon-large" :style="{
                background: `linear-gradient(135deg, ${typeColor}30 0%, ${typeColor}50 100%)`,
                color: typeColor
              }">
                <el-icon :size="32">
                  <component :is="typeIcon"/>
                </el-icon>
              </div>
              <div class="header-info">
                <h2>{{ config.name }}</h2>
                <div class="session-badge">第 {{ currentSession }} 个番茄</div>
              </div>
            </div>

            <button class="exit-btn" @click.stop="handleExit">
              <el-icon><Close /></el-icon>
              <span>退出</span>
            </button>
          </div>

          <div class="focus-controls">
            <TransitionGroup name="control-btn" tag="div" class="controls-wrapper">
              <template v-if="isIdle">
                <button key="start" class="control-glass start" @click.stop="handleStart">
                  <div class="btn-icon-anim">
                    <el-icon :size="24"><VideoPlay /></el-icon>
                  </div>
                  <span>开始专注</span>
                </button>
              </template>

              <template v-else-if="isRunning">
                <button key="pause" class="control-glass pause" @click.stop="handlePause">
                  <el-icon><VideoPause /></el-icon>
                  <span>暂停</span>
                </button>
                <button key="end" class="control-glass stop" @click.stop="handleStop">
                  <el-icon><CircleClose /></el-icon>
                  <span>结束</span>
                </button>
              </template>

              <template v-else-if="isPaused">
                <button key="resume" class="control-glass resume" @click.stop="handleResume">
                  <el-icon><VideoPlay /></el-icon>
                  <span>继续</span>
                </button>
                <button key="end2" class="control-glass stop" @click.stop="handleStop">
                  <el-icon><CircleClose /></el-icon>
                  <span>结束</span>
                </button>
              </template>

              <template v-else-if="isCompleted">
                <button key="complete" class="control-glass complete" @click.stop="handleCompleteAndRest">
                  <el-icon><Coffee /></el-icon>
                  <span>开始休息</span>
                </button>
              </template>
            </TransitionGroup>
          </div>
        </div>

        <!-- 快捷键提示 -->
        <div class="shortcuts-hint" :class="{ 'fade-out': uiHidden }">
          <div class="hint-glass">
            <span v-if="isRunning">空格暂停 · Esc退出</span>
            <span v-else-if="isPaused">空格继续 · Esc退出</span>
            <span v-else-if="isIdle">空格开始 · Esc退出</span>
            <span v-else-if="isCompleted">点击开始休息</span>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import {
  VideoPlay, VideoPause, CircleClose, Close, Coffee,
  Reading, Basketball, Moon, More, Timer, CircleCheck
} from '@element-plus/icons-vue';
import type { PomodoroConfig, PomodoroTimerState, PomodoroType, PomodoroPhase } from '@/api/types';
import { POMODORO_TYPE_OPTIONS, DEFAULT_MUSIC_CONFIG } from '@/constants/musicConfig';
import { pomodoroService } from "@/api/service/pomodoroService";
import { ElMessage } from "element-plus";
import AudioPlayer from '@/components/audio/AudioPlayer.vue';
import { useSettingsStore } from '@/stores/settingsStore';
import DanmakuLayer from '@/components/pomodoro/DanmakuLayer.vue';
import CelebrationDanmaku from '@/components/pomodoro/CelebrationDanmaku.vue';
import { useMusicStore } from '@/stores/musicStore';

const settingsStore = useSettingsStore();
const musicStore = useMusicStore();

const props = defineProps<{
  visible: boolean;
  config: PomodoroConfig;
  timerState?: PomodoroTimerState | null;
  currentSession?: number;
  completedFocusCount?: number;
}>();

const emit = defineEmits<{
  start: [];
  pause: [];
  resume: [];
  stop: [];
  end: [actualDuration: number];
  complete: [data: {
    record: any;
    restType: 'short' | 'long';
    restDuration: number;
    completedFocusCount: number;
  }];
  exit: [];
}>();

const uiHidden = ref(false);
const uiHideTimer = ref<ReturnType<typeof setTimeout> | null>(null);
const audioPlayerRef = ref<InstanceType<typeof AudioPlayer> | null>(null);
const isCompleted = ref(false);
const completedDuration = ref(0);
const localRemainingSeconds = ref(0);
const localTimerInterval = ref<ReturnType<typeof setInterval> | null>(null);
const lastSyncTime = ref<number>(0);
const isInitialized = ref(false);
const hasStarted = ref(false);

const MOUSE_IDLE_TIME = 8000;

const isRunning = computed(() => props.timerState?.status === 'running');
const isPaused = computed(() => props.timerState?.status === 'paused');
const isIdle = computed(() => !props.timerState || props.timerState.status === 'idle');

const currentPhase = computed((): PomodoroPhase => {
  return props.timerState?.phase || 'idle';
});

const isFocusPhase = computed(() => currentPhase.value === 'focus');

const restMode = computed(() => settingsStore.pomodoroRestMode);

const showDanmaku = computed(() => {
  return settingsStore.isDanmakuEnabled &&
      (isRunning.value || isPaused.value) &&
      isFocusPhase.value &&
      !isCompleted.value;
});

const globalCompletedFocusCount = computed(() =>
    props.completedFocusCount || 0
);

const nextRestType = computed((): 'short' | 'long' => {
  const count = globalCompletedFocusCount.value;
  const interval = props.timerState?.focus_count_before_long_break
      || settingsStore.pomodoroLongBreakInterval;

  if ((count + 1) % interval === 0) {
    return 'long';
  }
  return 'short';
});

const nextRestDuration = computed(() => {
  const type = nextRestType.value;
  if (type === 'long') {
    return props.timerState?.long_break_duration
        || settingsStore.longBreakSeconds;
  }
  return props.timerState?.short_break_duration
      || settingsStore.shortBreakSeconds;
});

const progressPercent = computed(() => {
  if (!props.timerState) return 0;
  const total = props.timerState.total_seconds || 1;
  const remaining = isInitialized.value ? localRemainingSeconds.value : total;
  return Math.min(1, Math.max(0, (total - remaining) / total));
});

const typeOption = computed(() =>
    POMODORO_TYPE_OPTIONS.find(opt => opt.value === props.config.type)
);
const typeColor = computed(() => typeOption.value?.color || '#409EFF');

const icons: Record<PomodoroType, any> = {
  study: Reading, sport: Basketball, meditation: Moon, other: More,
};
const typeIcon = computed(() => icons[props.config.type] || More);

// 计算当前音乐源
const currentMusicSrc = computed(() => {
  if (props.config.type === 'other') return '';

  if (props.config.use_default_music) {
    console.log('Default music URL:', (props.config.type));
    console.log("Url:  ",DEFAULT_MUSIC_CONFIG[props.config.type]?.url || '')
    return DEFAULT_MUSIC_CONFIG[props.config.type]?.url || '';
  }

  return props.config.music_url || '';
});

// 是否应该显示音频播放器
const shouldShowAudioPlayer = computed(() => {
  // 在 shouldShowAudioPlayer computed 中添加
  console.log('shouldShowAudioPlayer:', musicStore.currentConfigId, props.config.id, currentMusicSrc.value);
  return musicStore.currentConfigId === props.config.id && !!currentMusicSrc.value;
});

// 是否应该自动播放
const shouldAutoPlay = computed(() => {
  return musicStore.isPlaying && isRunning.value;
});

const totalSeconds = computed(() => {
  if (props.timerState?.current_phase_duration) {
    return props.timerState.current_phase_duration;
  }
  return (props.config?.duration || 25) * 60;
});

const circumference = 2 * Math.PI * 190;

const strokeOffset = computed(() => {
  const progress = (totalSeconds.value - localRemainingSeconds.value) / totalSeconds.value;
  return circumference - (progress * circumference);
});

const timeDigits = computed(() => {
  let remaining = isCompleted.value ? 0 : (isInitialized.value ? Math.max(0, Math.ceil(localRemainingSeconds.value)) : totalSeconds.value);
  const minutes = Math.floor(remaining / 60);
  const seconds = remaining % 60;
  const milliseconds = Math.floor((localRemainingSeconds.value % 1) * 100);
  return {
    minutes: minutes.toString().padStart(2, '0'),
    seconds: seconds.toString().padStart(2, '0'),
    milliseconds: milliseconds.toString().padStart(2, '0'),
  };
});

const statusText = computed(() => {
  if (isCompleted.value) return '已完成';
  if (!isFocusPhase.value) return '休息中';
  if (isRunning.value) return '专注中';
  if (isPaused.value) return '已暂停';
  return '准备';
});

const statusClass = computed(() => {
  if (isCompleted.value) return 'status-completed';
  if (isRunning.value) return 'status-running';
  if (isPaused.value) return 'status-paused';
  return 'status-idle';
});

const currentSession = computed(() => props.currentSession || 1);

const particleStyle = (n: number) => ({
  left: `${Math.random() * 100}%`,
  animationDelay: `${Math.random() * 5}s`,
  animationDuration: `${10 + Math.random() * 10}s`,
  opacity: 0.3 + Math.random() * 0.4,
});

const onMilestone = (milestone: number) => {
  console.log(`达成里程碑: ${milestone}%`);
};

const onAudioPlay = () => {
  console.log('Focus: Audio playing');
};

const onAudioPause = () => {
  console.log('Focus: Audio paused');
};

const onAudioError = (error: Error) => {
  console.error('Focus: Audio error', error);
};

const initializeTime = () => {
  if (props.timerState?.remaining_seconds !== undefined && props.timerState.remaining_seconds >= 0) {
    localRemainingSeconds.value = props.timerState.remaining_seconds;
    isInitialized.value = true;
    return;
  }

  if (props.config.id) {
    const saved = localStorage.getItem(`pomodoro_${props.config.id}_remaining`);
    if (saved) {
      const parsed = parseFloat(saved);
      if (!isNaN(parsed) && parsed >= 0) {
        localRemainingSeconds.value = parsed;
        isInitialized.value = true;
        return;
      }
    }
  }

  localRemainingSeconds.value = totalSeconds.value;
  isInitialized.value = true;
};

const startLocalTimer = () => {
  if (localTimerInterval.value) return;
  lastSyncTime.value = Date.now();
  localTimerInterval.value = setInterval(() => {
    const now = Date.now();
    const delta = (now - lastSyncTime.value) / 1000;
    lastSyncTime.value = now;
    if (localRemainingSeconds.value > 0) {
      localRemainingSeconds.value = Math.max(0, localRemainingSeconds.value - delta);
      if (localRemainingSeconds.value <= 0.1 && !isCompleted.value && isRunning.value) {
        handleAutoComplete();
      }
    }
  }, 50);
};

const stopLocalTimer = () => {
  if (localTimerInterval.value) {
    clearInterval(localTimerInterval.value);
    localTimerInterval.value = null;
  }
};

const handleAutoComplete = async () => {
  stopLocalTimer();
  isCompleted.value = true;

  if (settingsStore.pomodoroRestMode === 'silent') {
    musicStore.stopMusic();
  } else {
    musicStore.pauseMusic();
  }

  let actualElapsed: number;

  if (props.timerState && props.timerState.total_seconds > 0) {
    actualElapsed = Math.floor(props.timerState.total_seconds - localRemainingSeconds.value);
  } else {
    actualElapsed = Math.floor(totalSeconds.value - localRemainingSeconds.value);
  }

  if (actualElapsed < 5) {
    actualElapsed = props.timerState?.total_seconds || totalSeconds.value;
    if (actualElapsed < 5) {
      emit('exit');
      return;
    }
  }

  completedDuration.value = Math.floor(actualElapsed / 60);
  localRemainingSeconds.value = 0;

  if (props.config.id) {
    localStorage.removeItem(`pomodoro_${props.config.id}_remaining`);
  }

  try {
    const record = await pomodoroService.completeTimer(props.config.id!, actualElapsed);
    ElMessage.success({message: `🎉 「${props.config.name}」专注完成！`, duration: 2000});

    const restType = nextRestType.value;
    const restDuration = nextRestDuration.value;
    const newCompletedCount = globalCompletedFocusCount.value + 1;

    if (restMode.value === 'silent') {
      setTimeout(() => {
        emit('complete', {
          record,
          restType,
          restDuration,
          completedFocusCount: newCompletedCount,
        });
      }, 1500);
    } else if (settingsStore.pomodoroAutoStartBreak) {
      setTimeout(() => handleCompleteAndRest(), 3000);
    }
  } catch (e) {
    ElMessage.warning('专注已完成！记录保存稍后同步');
    if (restMode.value === 'silent') {
      setTimeout(() => {
        emit('complete', {
          record: null,
          restType: nextRestType.value,
          restDuration: nextRestDuration.value,
          completedFocusCount: globalCompletedFocusCount.value + 1,
        });
      }, 1500);
    }
  }
};

const handleCompleteAndRest = () => {
  stopLocalTimer();
  emit('complete', {
    record: null,
    restType: nextRestType.value,
    restDuration: nextRestDuration.value,
    completedFocusCount: globalCompletedFocusCount.value + 1,
  });
};

const handleMouseMove = () => showUI();
const handleClick = () => showUI();

const showUI = () => {
  uiHidden.value = false;
  resetUiHideTimer();
};

const resetUiHideTimer = () => {
  if (uiHideTimer.value) clearTimeout(uiHideTimer.value);
  if (isRunning.value && !isCompleted.value) {
    uiHideTimer.value = setTimeout(() => {
      uiHidden.value = true;
    }, MOUSE_IDLE_TIME);
  }
};

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') {
    e.preventDefault();
    handleExit();
  } else if (e.key === ' ') {
    e.preventDefault();
    if (isRunning.value) handlePause();
    else if (isPaused.value) handleResume();
    else if (isIdle.value) handleStart();
    else if (isCompleted.value) handleCompleteAndRest();
  }
};

const handleStart = () => {
  if (hasStarted.value) return;
  hasStarted.value = true;
  initializeTime();

  musicStore.startMusic({
    id: props.config.id!,
    type: props.config.type,
    useDefaultMusic: props.config.use_default_music,
    musicUrl: props.config.music_url
  });

  emit('start');
  startLocalTimer();
  resetUiHideTimer();
};

const handlePause = () => {
  stopLocalTimer();
  musicStore.pauseMusic();

  if (props.config.id) {
    localStorage.setItem(`pomodoro_${props.config.id}_remaining`, localRemainingSeconds.value.toString());
  }
  emit('pause');
};

const handleResume = () => {
  if (props.config.id) localStorage.removeItem(`pomodoro_${props.config.id}_remaining`);
  lastSyncTime.value = Date.now();

  musicStore.resumeMusic();

  emit('resume');
};

const handleStop = async () => {
  stopLocalTimer();
  musicStore.stopMusic();

  const actualElapsed = Math.floor(totalSeconds.value - localRemainingSeconds.value);

  if (props.config.id) {
    localStorage.removeItem(`pomodoro_${props.config.id}_remaining`);
  }

  if (actualElapsed > 5) {
    try {
      await pomodoroService.interruptTimer(props.config.id!);
      ElMessage.info(`专注结束，记录了 ${Math.floor(actualElapsed / 60)} 分钟`);
    } catch (e) {
      console.error('保存中断记录失败:', e);
    }
  } else {
    ElMessage.info('专注时间太短，未保存记录');
  }
  emit('end', actualElapsed);
};

const handleExit = () => {
  stopLocalTimer();

  if (!props.timerState || props.timerState.status === 'completed') {
    musicStore.stopMusic();
  }

  if (!isCompleted.value && props.config.id && localRemainingSeconds.value > 0) {
    localStorage.setItem(`pomodoro_${props.config.id}_remaining`, localRemainingSeconds.value.toString());
  }

  emit('exit');
};

onMounted(() => {
  document.addEventListener('keydown', handleKeydown);
  initializeTime();
  if (isRunning.value) {
    startLocalTimer();
    resetUiHideTimer();
  }
});

onUnmounted(() => {
  document.removeEventListener('keydown', handleKeydown);
  if (uiHideTimer.value) clearTimeout(uiHideTimer.value);
  stopLocalTimer();
});

watch(() => props.visible, (visible) => {
  if (visible) {
    hasStarted.value = false;
    isInitialized.value = false;
    isCompleted.value = false;
    initializeTime();
    if (props.timerState?.status === 'running') {
      startLocalTimer();
      resetUiHideTimer();
    }
  } else {
    stopLocalTimer();
    if (uiHideTimer.value) clearTimeout(uiHideTimer.value);
  }
}, {immediate: true});

watch(() => props.timerState, (newState, oldState) => {
  if (!newState) return;
  if (newState.status === 'running') {
    const drift = Math.abs(localRemainingSeconds.value - newState.remaining_seconds);
    if (!isInitialized.value || drift > 2) {
      localRemainingSeconds.value = newState.remaining_seconds;
      isInitialized.value = true;
    }
    startLocalTimer();
    resetUiHideTimer();
  } else if (newState.status === 'paused') {
    stopLocalTimer();
    if (newState.remaining_seconds !== undefined) {
      localRemainingSeconds.value = newState.remaining_seconds;
    }
    if (props.config.id) {
      localStorage.setItem(`pomodoro_${props.config.id}_remaining`, localRemainingSeconds.value.toString());
    }
  } else if (newState.status === 'idle') {
    stopLocalTimer();
  }
}, {immediate: true, deep: true});

// 同步全局音乐状态到 AudioPlayer
watch(() => musicStore.isPlaying, (playing) => {
  if (!audioPlayerRef.value) return;

  if (playing && isRunning.value) {
    audioPlayerRef.value.play();
  } else {
    audioPlayerRef.value.pause();
  }
});
</script>

<style scoped>
@import '@/styles/pomodoro/pomodoro-focus.css';
</style>