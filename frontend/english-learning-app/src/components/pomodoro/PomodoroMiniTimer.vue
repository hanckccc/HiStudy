<!-- PomodoroMiniTimer.vue - 使用 AudioPlayer 组件改造 -->
<template>
  <Teleport to="body">
    <Transition name="mini-bounce">
      <div
          v-if="visible"
          class="mini-timer-pro"
          :class="{
          'running': isRunning,
          'paused': isPaused,
          'compact': isCompact
        }"
          :style="{ '--type-color': typeColor }"
          @click="enterFocus"
          @mouseenter="isCompact = false"
          @mouseleave="isCompact = true"
      >
        <!-- CSS 动态背景 -->
        <div class="mini-bg">
          <div class="mini-aurora"></div>
          <div v-if="isRunning" class="mini-particles">
            <span v-for="n in 5" :key="n" class="particle"></span>
          </div>
        </div>

        <!-- CSS 动画图标 -->
        <div class="mini-icon-container">
          <div v-if="isRunning" class="css-running-icon">
            <div class="running-ring ring-1"></div>
            <div class="running-ring ring-2"></div>
            <div class="running-core">🍅</div>
          </div>
          <div v-else-if="isPaused" class="css-paused-icon">
            <div class="paused-symbol">⏸</div>
            <div class="paused-pulse"></div>
          </div>
          <span v-else class="mini-icon-static">🍅</span>
        </div>

        <!-- 时间显示 -->
        <div class="mini-display">
          <div class="mini-time">{{ displayTime }}</div>
          <div class="mini-label" v-if="!isCompact">{{ config.name }}</div>
        </div>

        <!-- 进度环 -->
        <svg class="mini-ring" :width="60" :height="60" v-if="isRunning">
          <circle
              cx="30"
              cy="30"
              r="28"
              fill="none"
              stroke="rgba(255,255,255,0.2)"
              stroke-width="2"
          />
          <circle
              cx="30"
              cy="30"
              r="28"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              :stroke-dasharray="175.9"
              :stroke-dashoffset="175.9 - (progress * 175.9)"
              transform="rotate(-90 30 30)"
              class="progress-circle"
          />
        </svg>

        <!-- 控制按钮 -->
        <div class="mini-controls" @click.stop>
          <button
              v-if="isRunning"
              @click="pause"
              class="micro-btn pause"
          >
            <el-icon><VideoPause /></el-icon>
          </button>
          <button
              v-else-if="isPaused"
              @click="resume"
              class="micro-btn resume"
          >
            <el-icon><VideoPlay /></el-icon>
          </button>
          <button
              @click="stop"
              class="micro-btn stop"
          >
            <el-icon><CircleClose /></el-icon>
          </button>
        </div>

        <!-- 使用 AudioPlayer 组件播放音乐（隐藏） -->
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
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import { VideoPlay, VideoPause, CircleClose } from '@element-plus/icons-vue';
import type { PomodoroConfig, PomodoroTimerState } from '@/api/types';
import { pomodoroService } from '@/api/service/pomodoroService';
import { POMODORO_TYPE_OPTIONS, DEFAULT_MUSIC_CONFIG } from '@/constants/musicConfig';
import { useMusicStore } from '@/stores/musicStore';
import { ElMessage } from 'element-plus';
import AudioPlayer from '@/components/audio/AudioPlayer.vue';

const props = defineProps<{
  config: PomodoroConfig;
  initialState?: PomodoroTimerState | null;
}>();

const emit = defineEmits<{
  'enter-focus': [config: PomodoroConfig];
  'state-change': [state: PomodoroTimerState | null];
  'stopped': [configId: number];
}>();

const musicStore = useMusicStore();
const timerState = ref<PomodoroTimerState | null>(props.initialState || null);
const localRemaining = ref(props.initialState?.remaining_seconds || (props.config.duration * 60));
const timerInterval = ref<ReturnType<typeof setInterval> | null>(null);
const isCompact = ref(true);
const audioPlayerRef = ref<InstanceType<typeof AudioPlayer> | null>(null);
const audioPlaying = ref(false);

const typeColor = computed(() =>
    POMODORO_TYPE_OPTIONS.find(opt => opt.value === props.config.type)?.color || '#409EFF'
);

const isRunning = computed(() => timerState.value?.status === 'running');
const isPaused = computed(() => timerState.value?.status === 'paused');
const visible = computed(() => timerState.value !== null && timerState.value.status !== 'completed');

// 计算当前音乐源
const currentMusicSrc = computed(() => {
  if (props.config.type === 'other') return '';

  if (props.config.use_default_music) {
    return DEFAULT_MUSIC_CONFIG[props.config.type]?.url || '';
  }

  return props.config.music_url || '';
});

// 是否应该显示音频播放器
const shouldShowAudioPlayer = computed(() => {
  // 只有当前激活的计时器才显示
  return musicStore.currentConfigId === props.config.id && !!currentMusicSrc.value;
});

// 是否应该自动播放
const shouldAutoPlay = computed(() => {
  return musicStore.isPlaying && isRunning.value;
});

const displayTime = computed(() => {
  const mins = Math.floor(localRemaining.value / 60);
  const secs = Math.floor(localRemaining.value % 60);
  return `${mins}:${secs.toString().padStart(2, '0')}`;
});

const progress = computed(() => {
  const total = props.config.duration * 60;
  return 1 - (localRemaining.value / total);
});

// 音频事件处理
const onAudioPlay = () => {
  audioPlaying.value = true;
};

const onAudioPause = () => {
  audioPlaying.value = false;
};

const onAudioError = (error: Error) => {
  console.error('MiniTimer audio error:', error);
};

// 同步全局音乐状态到 AudioPlayer
watch(() => musicStore.isPlaying, (playing) => {
  if (!audioPlayerRef.value) return;

  if (playing && isRunning.value) {
    audioPlayerRef.value.play();
  } else {
    audioPlayerRef.value.pause();
  }
});

// 监听运行状态变化，自动播放/暂停音乐
watch(isRunning, (running) => {
  if (!audioPlayerRef.value) return;

  if (running && musicStore.isPlaying) {
    audioPlayerRef.value.play();
  } else {
    audioPlayerRef.value.pause();
  }
});

const startLocalTimer = () => {
  if (timerInterval.value) return;
  timerInterval.value = setInterval(() => {
    if (localRemaining.value > 0) {
      localRemaining.value--;
    } else {
      complete();
    }
  }, 1000);
};

const stopLocalTimer = () => {
  if (timerInterval.value) {
    clearInterval(timerInterval.value);
    timerInterval.value = null;
  }
};

const enterFocus = () => emit('enter-focus', props.config);

const pause = async () => {
  try {
    const state = await pomodoroService.pauseTimer(props.config.id!);
    timerState.value = state;
    stopLocalTimer();
    musicStore.pauseMusic();
    emit('state-change', state);
  } catch (e) {
    ElMessage.error('暂停失败');
  }
};

const resume = async () => {
  try {
    const state = await pomodoroService.resumeTimer(props.config.id!);
    timerState.value = state;
    startLocalTimer();
    musicStore.resumeMusic();
    emit('state-change', state);
  } catch (e) {
    ElMessage.error('恢复失败');
  }
};

const stop = async () => {
  stopLocalTimer();
  musicStore.stopMusic();

  const configId = props.config.id!;
  const elapsed = Math.floor((props.config.duration * 60) - localRemaining.value);

  try {
    if (elapsed > 5) {
      await pomodoroService.interruptTimer(configId);
      ElMessage.info(`专注中断，记录了 ${Math.floor(elapsed / 60)} 分钟`);
    } else {
      ElMessage.info('专注时间太短，未保存记录');
    }
  } catch (e) {
    console.error('中断番茄钟失败:', e);
    ElMessage.error('中断失败，但本地状态已清除');
  } finally {
    timerState.value = null;
    localRemaining.value = 0;
    localStorage.removeItem(`pomodoro_mini_${configId}`);
    localStorage.removeItem(`pomodoro_${configId}_remaining`);
    emit('stopped', configId);
    emit('state-change', null);
  }
};

const complete = async () => {
  stopLocalTimer();
  musicStore.stopMusic();

  try {
    await pomodoroService.completeTimer(props.config.id!, props.config.duration * 60);
    timerState.value = null;
    localStorage.removeItem(`pomodoro_mini_${props.config.id}`);
    emit('state-change', null);
  } catch (e) {
    console.error('完成番茄钟失败:', e);
  }
};

const saveState = () => {
  if (timerState.value && props.config.id) {
    localStorage.setItem(`pomodoro_mini_${props.config.id}`, JSON.stringify({
      state: timerState.value,
      remaining: localRemaining.value,
      timestamp: Date.now()
    }));
  }
};

const loadState = () => {
  const saved = localStorage.getItem(`pomodoro_mini_${props.config.id}`);
  if (saved) {
    try {
      const data = JSON.parse(saved);
      const elapsed = Math.floor((Date.now() - data.timestamp) / 1000);
      localRemaining.value = Math.max(0, data.remaining - elapsed);

      if (localRemaining.value > 0) {
        timerState.value = data.state;

        // 恢复时注册到全局音乐状态
        if (data.state.status === 'running' || data.state.status === 'paused') {
          musicStore.startMusic({
            id: props.config.id!,
            type: props.config.type,
            useDefaultMusic: props.config.use_default_music,
            musicUrl: props.config.music_url,
          });

          if (data.state.status === 'running') {
            startLocalTimer();
          }
        }
        return true;
      }
    } catch (e) {
      console.error('加载状态失败:', e);
    }
  }
  return false;
};

onMounted(() => {
  console.log('MiniTimer mounted, config:', {
    id: props.config.id,
    name: props.config.name,
    type: props.config.type,
    useDefaultMusic: props.config.use_default_music,
    use_default_music: (props.config as any).use_default_music,
    musicUrl: props.config.music_url,
    music_url: (props.config as any).music_url,
  });

  if (!props.initialState) {
    const loaded = loadState();
    console.log('MiniTimer: loadState result =', loaded);
  } else if (isRunning.value) {
    console.log('MiniTimer: initialState is running, starting music');
    // 确保传入正确的参数
    musicStore.startMusic({
      id: props.config.id!,
      type: props.config.type,
      useDefaultMusic: props.config.use_default_music,
      musicUrl: props.config.music_url,
    });
    startLocalTimer();
  }

  window.addEventListener('beforeunload', saveState);
});

onUnmounted(() => {
  stopLocalTimer();
  saveState();
  window.removeEventListener('beforeunload', saveState);
});
</script>

<style scoped>
@import "@/styles/pomodoro/pomodoro-mini-timer.css";
</style>