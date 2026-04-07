<!-- src/components/pomodoro/PomodoroGlobalTimer.vue -->
<template>
  <Teleport to="body">
    <PomodoroFocus
        v-if="focusVisible && currentConfig"
        :visible="focusVisible"
        :config="currentConfig"
        :timer-state="currentTimerState"
        :current-session="currentSession"
        :completed-focus-count="globalCompletedFocusCount"
        @start="onFocusStart"
        @pause="onFocusPause"
        @resume="onFocusResume"
        @stop="onFocusStop"
        @end="onFocusEnd"
        @complete="onFocusComplete"
        @exit="onFocusExit"
    />

    <PomodoroRestView
        v-if="restVisible"
        :rest-type="currentRestType"
        :duration="currentRestDuration"
        :completed-focus-count="globalCompletedFocusCount"
        :focus-count-before-long-break="settingsStore.pomodoroLongBreakInterval"
        :danmaku-enabled="settingsStore.pomodoroDanmakuEnabled"
        :auto-start-next="settingsStore.pomodoroAutoStartFocus"
        @skip="onRestSkip"
        @start-next="onRestStartNext"
        @end="onRestEnd"
    />
  </Teleport>

  <!-- 全局悬浮计时器列表（Mini番茄钟） -->
  <div class="global-timer-container">
    <TransitionGroup name="timer-float">
      <div
          v-for="timer in activeTimers"
          :key="timer.config_id"
          class="floating-timer"
          :class="{
          'running': timer.status === 'running',
          'paused': timer.status === 'paused',
          'rest': timer.phase === 'shortBreak' || timer.phase === 'longBreak',
          'hovered': hoveredTimer === timer.config_id
        }"
          :style="{ '--type-color': timer.config.type ? getTypeColor(timer.config.type) : '#409EFF' }"
          @mouseenter="hoveredTimer = timer.config_id"
          @mouseleave="hoveredTimer = null"
          @click="enterFocus(timer)"
      >
        <!-- CSS 动画背景 - 替代 Lottie -->
        <div class="timer-bg-effects">
          <div v-if="timer.status === 'running'" class="pulse-rings">
            <div class="pulse-ring ring-1"></div>
            <div class="pulse-ring ring-2"></div>
            <div class="pulse-ring ring-3"></div>
          </div>
          <div class="gradient-orb" :style="{ background: getTypeColor(timer.config.type) }"></div>
        </div>

        <div class="timer-content">
          <div class="timer-icon">
            <span v-if="timer.status === 'running'" class="pulse-dot"></span>
            <span class="tomato">{{ isRestPhase(timer.phase) ? '☕' : '🍅' }}</span>
          </div>

          <div class="timer-info">
            <div class="timer-time">{{ formatTime(timer.remaining) }}</div>
            <div class="timer-name">{{ timer.config_name }}</div>
            <div v-if="isRestPhase(timer.phase)" class="timer-phase">
              {{ timer.phase === 'longBreak' ? '长休息' : '短休息' }}
            </div>
          </div>

          <div class="timer-progress">
            <div
                class="progress-bar"
                :style="{ width: `${(1 - timer.remaining / timer.total) * 100}%` }"
            ></div>
          </div>
        </div>

        <!-- 悬停控制 -->
        <div class="hover-controls" @click.stop>
          <button
              v-if="timer.status === 'running'"
              @click="pauseTimer(timer.config_id)"
              class="ctrl-btn pause"
              title="暂停"
          >
            <el-icon><VideoPause /></el-icon>
          </button>
          <button
              v-else
              @click="resumeTimer(timer.config_id)"
              class="ctrl-btn resume"
              title="继续"
          >
            <el-icon><VideoPlay /></el-icon>
          </button>
          <button
              @click="stopTimer(timer.config_id)"
              class="ctrl-btn stop"
              title="结束"
          >
            <el-icon><CircleClose /></el-icon>
          </button>
        </div>
      </div>
    </TransitionGroup>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { VideoPlay, VideoPause, CircleClose } from '@element-plus/icons-vue';
import type { PomodoroConfig,
  PomodoroStatus,
  PomodoroTimerState,
  PomodoroType,
  PomodoroPhase,
  BreakType } from '@/api/types';
import { pomodoroService } from '@/api/service/pomodoroService';
import { ElMessage } from 'element-plus';
import { POMODORO_TYPE_OPTIONS } from '@/constants/musicConfig';
import { useSettingsStore } from '@/stores/settingsStore';
import PomodoroFocus from '@/components/pomodoro/PomodoroFocus.vue';
import PomodoroRestView from '@/components/pomodoro/PomodoroRestView.vue';
import { useMusicStore } from '@/stores/musicStore';

interface TimerData {
  config_id: number;
  config_name: string;
  config: PomodoroConfig;
  status: PomodoroStatus;
  phase: PomodoroPhase;
  remaining: number;
  total: number;
  started_at: number;
  paused_at?: number;
  interval_id?: ReturnType<typeof setInterval>;
  completed_focus_count: number;
}

const settingsStore = useSettingsStore();

const timers = ref<Map<number, TimerData>>(new Map());
const focusVisible = ref(false);
const restVisible = ref(false);
const currentConfig = ref<PomodoroConfig | null>(null);
const currentConfigId = ref<number | null>(null);
const currentTimerState = ref<PomodoroTimerState | null>(null);
const globalCompletedFocusCount = ref(0);
const currentSession = ref(1);
const hoveredTimer = ref<number | null>(null);
const currentRestType = ref<'short' | 'long'>('short');
const currentRestDuration = ref(300);
const STORAGE_KEY = 'pomodoro_global_timers_v3';
const musicStore = useMusicStore();

const activeTimers = computed(() =>
    Array.from(timers.value.values())
        .filter(t => t.status !== 'completed' && t.remaining > 0)
        .sort((a, b) => b.started_at - a.started_at)
);

const isRestPhase = (phase: PomodoroPhase): boolean => {
  return phase === 'shortBreak' || phase === 'longBreak';
};

const calculateNextRest = (completedCount: number): { type: 'short' | 'long'; duration: number } => {
  const interval = settingsStore.pomodoroLongBreakInterval;
  const nextCount = completedCount + 1;

  if (nextCount % interval === 0) {
    return {
      type: 'long',
      duration: settingsStore.pomodoroLongBreakDuration * 60
    };
  }
  return {
    type: 'short',
    duration: settingsStore.pomodoroShortBreakDuration * 60
  };
};

const getTypeColor = (type: PomodoroType) =>
    POMODORO_TYPE_OPTIONS.find(opt => opt.value === type)?.color || '#409EFF';

const startLocalTick = (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || timer.interval_id) return;

  timer.interval_id = setInterval(() => {
    if (timer.status === 'running' && timer.remaining > 0) {
      timer.remaining--;
      saveToStorage();
      if (timer.remaining <= 0) {
        completePhase(configId);
      }
    }
  }, 1000);
};

const stopLocalTick = (configId: number) => {
  const timer = timers.value.get(configId);
  if (timer?.interval_id) {
    clearInterval(timer.interval_id);
    timer.interval_id = undefined;
  }
};

const completePhase = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer) return;

  stopLocalTick(configId);

  if (timer.phase === 'focus') {
    // 专注完成，根据设置决定是否继续播放
    if (settingsStore.pomodoroRestMode === 'silent') {
      musicStore.stopMusic();
    }

    timer.completed_focus_count++;
    globalCompletedFocusCount.value = timer.completed_focus_count;

    const rest = calculateNextRest(timer.completed_focus_count);
    currentRestType.value = rest.type;
    currentRestDuration.value = rest.duration;

    const elapsed = Math.floor(timer.total - timer.remaining);
    const actualDuration = elapsed > 5 ? elapsed : timer.total;

    try {
      await pomodoroService.completeTimer(configId, actualDuration);
    } catch (e) {
      console.error('保存专注记录失败:', e);
    }

    focusVisible.value = false;

    setTimeout(() => {
      restVisible.value = true;
      if (settingsStore.pomodoroRestMode === 'silent') {
        startRestPhase(configId, rest.type, rest.duration, true);
      } else if (settingsStore.pomodoroRestMode === 'auto' && settingsStore.pomodoroAutoStartBreak) {
        startRestPhase(configId, rest.type, rest.duration, false);
      }
    }, 500);

    ElMessage.success(`🎉 专注完成！准备${rest.type === 'long' ? '长休息' : '短休息'}`);
  } else {
    timer.status = 'completed';
    timers.value.delete(configId);
    saveToStorage();

    restVisible.value = false;

    if (settingsStore.pomodoroAutoStartFocus && currentConfig.value) {
      setTimeout(() => {
        startTimer(currentConfig.value!, true);
      }, 500);
    } else {
      currentConfig.value = null;
      currentConfigId.value = null;
    }

    ElMessage.success('☕ 休息结束！准备好开始新的专注了吗？');
  }
};

const onFocusEnd = async (actualDuration: number) => {
  if (currentConfigId.value) {
    stopLocalTick(currentConfigId.value);
    timers.value.delete(currentConfigId.value);
    saveToStorage();

    focusVisible.value = false;
    currentConfig.value = null;
    currentConfigId.value = null;
    currentTimerState.value = null;
  }
};

const startRestPhase = (configId: number, type: 'short' | 'long', duration: number, silent: boolean) => {
  const existing = timers.value.get(configId);
  const timer: TimerData = {
    config_id: configId,
    config_name: existing?.config_name || '休息',
    config: existing?.config || {} as PomodoroConfig,
    status: 'running',
    phase: type === 'short' ? 'shortBreak' : 'longBreak',
    remaining: duration,
    total: duration,
    started_at: Date.now(),
    completed_focus_count: existing?.completed_focus_count || globalCompletedFocusCount.value,
  };

  timers.value.set(configId, timer);

  if (!silent) startLocalTick(configId);
  saveToStorage();

  pomodoroService.startBreak(configId, type, duration).catch(console.error);
};

const skipBreak = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || !isRestPhase(timer.phase)) return;

  stopLocalTick(configId);

  try {
    await pomodoroService.skipBreak(configId);
  } catch (e) {
    console.error('跳过休息失败:', e);
  }

  timer.status = 'completed';
  timers.value.delete(configId);
  saveToStorage();
  restVisible.value = false;

  if (currentConfig.value) {
    setTimeout(() => startTimer(currentConfig.value!, true), 300);
  }
};

const startTimer = async (config: PomodoroConfig, forceNew: boolean = false) => {
  const configId = config.id!;
  if (!configId || !config.name) {
    ElMessage.error('配置信息不完整');
    return;
  }

  if (timers.value.has(configId) && forceNew) {
    const existing = timers.value.get(configId)!;
    stopLocalTick(configId);
    timers.value.delete(configId);
  }

  if (timers.value.has(configId) && !forceNew) {
    const existing = timers.value.get(configId)!;
    if (isRestPhase(existing.phase)) {
      restVisible.value = true;
      currentRestType.value = existing.phase === 'longBreak' ? 'long' : 'short';
      currentRestDuration.value = existing.remaining;
      currentConfig.value = existing.config;
      currentConfigId.value = configId;
    } else {
      enterFocus(existing);
    }
    return;
  }

  try {
    const state = await pomodoroService.startTimer(configId, forceNew);

    // 启动全局音乐
    musicStore.startMusic({
      id: configId,
      type: config.type,
      useDefaultMusic: config.use_default_music,
      musicUrl: config.music_url,
    });

    const timer: TimerData = {
      config_id: configId,
      config_name: config.name,
      config,
      status: 'running',
      phase: 'focus',
      remaining: state.remaining_seconds,
      total: state.total_seconds || config.duration * 60 || 1500,
      started_at: Date.now(),
      completed_focus_count: state.completed_focus_count || globalCompletedFocusCount.value,
    };

    timers.value.set(configId, timer);
    startLocalTick(configId);
    saveToStorage();

    currentConfig.value = config;
    currentConfigId.value = configId;
    currentTimerState.value = state;
    focusVisible.value = true;
    restVisible.value = false;

  } catch (e) {
    ElMessage.error('启动失败');
  }
};

const pauseTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || timer.status !== 'running') return;

  try {
    await pomodoroService.pauseTimer(configId);
    stopLocalTick(configId);
    timer.status = 'paused';
    timer.paused_at = Date.now();
    saveToStorage();

    musicStore.pauseMusic(); //暂停音乐

    if (currentConfigId.value === configId) {
      currentTimerState.value = {
        ...currentTimerState.value,
        status: 'paused',
        remaining_seconds: timer.remaining,
      } as PomodoroTimerState;
    }
  } catch (e) {
    ElMessage.error('暂停失败');
  }
};

const resumeTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || timer.status !== 'paused') return;

  try {
    await pomodoroService.resumeTimer(configId);
    timer.status = 'running';
    timer.paused_at = undefined;
    startLocalTick(configId);
    saveToStorage();

    musicStore.resumeMusic();

    if (currentConfigId.value === configId) {
      currentTimerState.value = {
        ...currentTimerState.value,
        status: 'running',
      } as PomodoroTimerState;
    }
  } catch (e) {
    ElMessage.error('恢复失败');
  }
};

const stopTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer) return;

  stopLocalTick(configId);

  musicStore.stopMusic();

  if (timer.phase === 'focus') {
    const elapsed = Math.floor(timer.total - timer.remaining);
    if (elapsed > 5) {
      try {
        await pomodoroService.interruptTimer(configId);
        ElMessage.info(`专注中断，记录了 ${Math.floor(elapsed / 60)} 分钟`);
      } catch (e) {
        console.error('保存中断记录失败:', e);
      }
    }
  }

  timers.value.delete(configId);
  saveToStorage();

  if (currentConfigId.value === configId) {
    focusVisible.value = false;
    restVisible.value = false;
    currentConfig.value = null;
    currentConfigId.value = null;
  }
};

const enterFocus = (timer: TimerData) => {
  if (!timer?.config) {
    ElMessage.error('计时器数据不完整');
    return;
  }

  if (isRestPhase(timer.phase)) {
    currentConfig.value = timer.config;
    currentConfigId.value = timer.config_id;
    currentRestType.value = timer.phase === 'longBreak' ? 'long' : 'short';
    currentRestDuration.value = timer.remaining;
    restVisible.value = true;
    focusVisible.value = false;
    return;
  }

  if (focusVisible.value && currentConfigId.value === timer.config_id) return;

  if (focusVisible.value && currentConfigId.value !== timer.config_id) {
    focusVisible.value = false;
    setTimeout(() => {
      currentConfig.value = timer.config;
      currentConfigId.value = timer.config_id;
      currentTimerState.value = createTimerState(timer);
      focusVisible.value = true;
    }, 100);
    return;
  }

  currentConfig.value = timer.config;
  currentConfigId.value = timer.config_id;
  currentTimerState.value = createTimerState(timer);
  focusVisible.value = true;
  restVisible.value = false;
};

const createTimerState = (timer: TimerData): PomodoroTimerState => <PomodoroTimerState>({
  config_id: timer.config_id,
  status: timer.status,
  remaining_seconds: timer.remaining,
  total_seconds: timer.total,
  phase: timer.phase,
  completed_focus_count: timer.completed_focus_count,
  short_break_duration: settingsStore.shortBreakSeconds,
  long_break_duration: settingsStore.longBreakSeconds,
  focus_count_before_long_break: settingsStore.pomodoroLongBreakInterval,
  current_phase_duration: timer.total,
});

const onFocusStart = () => {
  const timer = currentConfigId.value ? timers.value.get(currentConfigId.value) : null;
  if (timer && timer.phase === 'focus') {
    timer.status = 'running';
    startLocalTick(timer.config_id);
    saveToStorage();
  }
};

const onFocusPause = () => {
  if (currentConfigId.value) pauseTimer(currentConfigId.value);
};

const onFocusResume = () => {
  if (currentConfigId.value) resumeTimer(currentConfigId.value);
};

const onFocusStop = () => {
  if (currentConfigId.value) {
    const timer = timers.value.get(currentConfigId.value);
    if (timer) {
      timer.status = 'paused';
      timer.paused_at = Date.now();
      saveToStorage();
    }
    focusVisible.value = false;
  }
};

const onFocusComplete = (data: {
  record: any;
  restType: 'short' | 'long';
  restDuration: number;
  completedFocusCount: number;
}) => {
  globalCompletedFocusCount.value = data.completedFocusCount;
  currentRestType.value = data.restType;
  currentRestDuration.value = data.restDuration;
  focusVisible.value = false;

  setTimeout(() => {
    restVisible.value = true;
    startRestPhase(
        currentConfigId.value!,
        data.restType,
        data.restDuration,
        false
    );
  }, 300);
};

const onFocusExit = () => {
  focusVisible.value = false;
};

const onRestSkip = () => {
  if (currentConfigId.value) skipBreak(currentConfigId.value);
};

const onRestStartNext = () => {
  restVisible.value = false;

  if (currentConfigId.value) {
    const timer = timers.value.get(currentConfigId.value);
    if (timer) {
      timer.status = 'completed';
      timers.value.delete(currentConfigId.value);
      saveToStorage();
    }
  }

  setTimeout(() => {
    if (currentConfig.value) {
      currentSession.value++;
      startTimer(currentConfig.value, true);
    }
  }, 300);
};

const onRestEnd = () => {
  restVisible.value = false;

  if (currentConfigId.value) {
    timers.value.delete(currentConfigId.value);
    saveToStorage();
  }

  currentConfig.value = null;
  currentConfigId.value = null;
};

const saveToStorage = () => {
  try {
    const data = Array.from(timers.value.values()).map(t => ({
      config_id: t.config_id,
      config_name: t.config_name,
      config: t.config,
      status: t.status,
      phase: t.phase,
      remaining: t.remaining,
      total: t.total,
      started_at: t.started_at,
      paused_at: t.paused_at,
      completed_focus_count: t.completed_focus_count,
    }));
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  } catch (e) {
    console.error('保存失败:', e);
  }
};

const loadFromStorage = async () => {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (!saved) return;

  try {
    const data = JSON.parse(saved);
    if (!Array.isArray(data)) throw new Error('数据格式错误');

    const now = Date.now();
    for (const item of data) {
      if (!item.config_id || typeof item.remaining !== 'number') continue;

      let elapsed = 0;
      if (item.status === 'running' && item.started_at) {
        elapsed = Math.floor((now - item.started_at) / 1000);
      } else if (item.paused_at && item.started_at) {
        elapsed = Math.floor((item.paused_at - item.started_at) / 1000);
      }

      const remaining = Math.max(0, item.remaining - elapsed);
      if (remaining <= 0 && item.status === 'running') continue;

      const timer: TimerData = {
        config_id: item.config_id,
        config_name: item.config_name || '未命名',
        config: item.config,
        status: item.status,
        phase: item.phase || 'focus',
        remaining,
        total: item.total || 1500,
        started_at: item.started_at || now,
        paused_at: item.paused_at,
        completed_focus_count: item.completed_focus_count || 0,
      };

      timers.value.set(item.config_id, timer);
      globalCompletedFocusCount.value = Math.max(globalCompletedFocusCount.value, timer.completed_focus_count);

      if (timer.status === 'running') startLocalTick(item.config_id);
    }
  } catch (e) {
    localStorage.removeItem(STORAGE_KEY);
  }
};

const formatTime = (seconds: number) => {
  if (typeof seconds !== 'number' || isNaN(seconds) || seconds < 0) return '00:00';
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  return `${mins}:${secs.toString().padStart(2, '0')}`;
};

const handleStartPomodoro = (e: CustomEvent<PomodoroConfig>) => {
  const config = e.detail;
  if (!config?.id) return;
  startTimer(config, true);
};

const handleEnterFocus = (e: CustomEvent<PomodoroConfig>) => {
  const config = e.detail;
  if (!config?.id) return;

  const existing = timers.value.get(config.id);
  if (existing) {
    enterFocus(existing);
  } else {
    pomodoroService.getTimerState(config.id).then(state => {
      if (state && state.status !== 'completed' && state.remaining_seconds > 0) {
        const timer: TimerData = {
          config_id: config.id!,
          config_name: config.name,
          config,
          status: state.status,
          phase: state.phase || 'focus',
          remaining: state.remaining_seconds,
          total: state.total_seconds || config.duration * 60 || 1500,
          started_at: Date.now() - (state.total_seconds - state.remaining_seconds) * 1000,
          paused_at: state.paused_at ? Date.now() : undefined,
          completed_focus_count: state.completed_focus_count || 0,
        };
        timers.value.set(config.id!, timer);
        globalCompletedFocusCount.value = Math.max(globalCompletedFocusCount.value, timer.completed_focus_count);
        if (state.status === 'running') startLocalTick(config.id!);
        saveToStorage();
        enterFocus(timer);
      } else {
        startTimer(config, true);
      }
    }).catch(() => startTimer(config, true));
  }
};

onMounted(() => {
  loadFromStorage();
  const saveInterval = setInterval(saveToStorage, 5000);
  window.addEventListener('start-pomodoro', handleStartPomodoro as EventListener);
  window.addEventListener('enter-focus-mode', handleEnterFocus as EventListener);

  onUnmounted(() => {
    clearInterval(saveInterval);
    window.removeEventListener('start-pomodoro', handleStartPomodoro as EventListener);
    window.removeEventListener('enter-focus-mode', handleEnterFocus as EventListener);
    timers.value.forEach(t => stopLocalTick(t.config_id));
  });
});

defineExpose({
  startTimer,
  pauseTimer,
  resumeTimer,
  stopTimer,
  skipBreak,
  activeTimers: timers,
});
</script>

<style scoped>
@import "@/styles/pomodoro/pomodoro-global-timer.css";
</style>