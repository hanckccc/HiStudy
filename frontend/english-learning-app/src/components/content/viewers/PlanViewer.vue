<!-- src/components/content/viewers/PlanViewer.vue -->
<template>
  <div class="plan-cockpit" :class="{ 'eye-care': settingsStore.eyeCareMode }">
    <!-- ==================== 全局悬浮 Mini 窗口 ==================== -->
    <Teleport to="body">
      <FloatingMini v-if="miniMode === 'floating'" />
    </Teleport>

    <!-- ==================== 番茄钟悬浮窗 ==================== -->
    <Teleport to="body">
      <div class="global-timer-container" v-if="activeTimers.length > 0">
        <TransitionGroup name="timer-float">
          <div
              v-for="timer in activeTimers"
              :key="timer.config_id"
              class="floating-timer"
              :class="{
              'running': timer.status === 'running',
              'paused': timer.status === 'paused',
              'rest': isRestPhase(timer.phase),
              'hovered': hoveredTimer === timer.config_id
            }"
              :style="{ '--type-color': getTypeColor(timer.config.type) }"
              @mouseenter="hoveredTimer = timer.config_id"
              @mouseleave="hoveredTimer = null"
              @click="enterFocus(timer)"
          >
            <!-- CSS 动画背景 -->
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
            <div
                class="hover-controls"
                @mousedown.stop.prevent
                @click.stop.prevent
            >
              <button
                  v-if="timer.status === 'running'"
                  @mousedown.stop.prevent="pauseTimer(timer.config_id)"
                  @click.stop.prevent
                  class="ctrl-btn pause"
                  title="暂停"
              >
                <el-icon><VideoPause /></el-icon>
              </button>
              <button
                  v-else
                  @mousedown.stop.prevent="resumeTimer(timer.config_id)"
                  @click.stop.prevent
                  class="ctrl-btn resume"
                  title="继续"
              >
                <el-icon><VideoPlay /></el-icon>
              </button>
              <button
                  @mousedown.stop.prevent="stopTimer(timer.config_id)"
                  @click.stop.prevent
                  class="ctrl-btn stop"
                  title="结束"
              >
                <el-icon><CircleClose /></el-icon>
              </button>
            </div>
          </div>
        </TransitionGroup>
      </div>
    </Teleport>

    <!-- 无效计划节点提示 -->
    <div v-if="!isValidPlan" class="invalid-plan">
      <el-result
          icon="warning"
          title="无法编辑该计划"
          sub-title="该节点缺少必要的计划数据，可能创建时出现问题"
      >
        <template #extra>
          <el-button type="danger" @click="$emit('delete')">删除节点</el-button>
        </template>
      </el-result>
    </div>

    <!-- 主内容 -->
    <template v-else>

      <!-- 顶部标题栏 -->
      <div class="cockpit-header">
        <div class="plan-identity">
          <div class="plan-icon" :style="{ background: typeGradient }">
            <el-icon :size="24"><component :is="typeIcon" /></el-icon>
          </div>
          <div class="plan-titles">
            <h2 class="plan-name">{{ displayData?.planName || node?.name || '未命名计划' }}</h2>
            <div class="plan-tags">
              <el-tag :type="taskTypeTag" effect="light" size="small">
                {{ displayData?.taskType }}
              </el-tag>
              <el-tag type="info" effect="plain" size="small">
                {{ displayData?.planFrequency}}
              </el-tag>
            </div>
          </div>
        </div>

        <div class="header-actions">
          <el-button type="primary" @click="handleEdit">
            <el-icon><Edit /></el-icon>
            <span>编辑计划</span>
          </el-button>
          <el-button
              circle
              title="刷新数据"
              @click="refreshAll"
              :loading="loading"
          >
            <el-icon><Refresh /></el-icon>
          </el-button>
          <el-button type="danger" link @click="$emit('delete')">
            <el-icon><Delete /></el-icon>
          </el-button>
        </div>
      </div>

      <!-- 主内容区：三栏布局 -->
      <div class="cockpit-body">
        <!-- 右侧：番茄钟列表 -->
        <div class="pomodoro-column">
          <div class="section-header">
            <h4>番茄钟</h4>
            <el-button
                v-if="canAddPomodoro"
                type="primary"
                link
                @click="showCreatePomodoro = true"
            >
              <el-icon><Plus /></el-icon>
            </el-button>
          </div>

          <div class="pomodoro-simple-list">
            <div
                v-for="pomo in planPomodoros"
                :key="pomo.id"
                class="pomodoro-simple-item"
                :class="{ 'active': timers.has(pomo.id!) }"
            >
              <div class="pomo-info">
                <div class="pomo-color" :style="{ background: getPomodoroColor(pomo.type) }"></div>
                <div class="pomo-details">
                  <span class="pomo-name">{{ pomo.name }}</span>
                  <span class="pomo-duration">
                    <el-icon><Timer /></el-icon>
                    {{ pomo.duration }}分钟
                  </span>
                </div>
              </div>
              <el-button
                  type="primary"
                  size="small"
                  @click="enterFocusMode(pomo)"
              >
                <el-icon>
                  <VideoPlay v-if="!timers.has(pomo.id!)" />
                  <RefreshRight v-else />
                </el-icon>
                <span>{{ getPomodoroButtonText(pomo.id!) }}</span>
              </el-button>
            </div>

            <div
                v-if="canAddPomodoro"
                class="add-pomodoro-simple"
                @click="showCreatePomodoro = true"
            >
              <el-icon><Plus /></el-icon>
              <span>添加番茄钟</span>
            </div>
          </div>
        </div>
      </div>

      <!-- ==================== 弹窗：创建番茄钟 ==================== -->
      <el-dialog
          v-model="showCreatePomodoro"
          title="新建番茄钟"
          width="600px"
          destroy-on-close
      >
        <PomodoroForm
            v-if="planId"
            :plan-id="planId"
            @submit="handleCreatePomodoro"
            @cancel="showCreatePomodoro = false"
        />
      </el-dialog>

      <!-- ==================== 弹窗：番茄钟专注模式 ==================== -->
      <PomodoroFocus
          :key="focusKey"
          :visible="focusVisible"
          :config="focusConfig"
          :timer-state="focusTimerState"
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

      <!-- ==================== 弹窗：休息视图 ==================== -->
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
    </template>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from 'vue';
import {
  Timer,
  Edit,
  Delete,
  Plus,
  Collection,
  VideoPlay,
  RefreshRight,
  Reading,
  Lightning,
  Basketball,
  Moon,
  MoreFilled,
  Refresh,
  VideoPause,
  CircleClose,
} from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';
import { useSettingsStore } from '@/stores/settingsStore';
import { useMemoryStore } from '@/stores/memory/useMemoryStore';
import { planService } from '@/api/service/planService';
import { pomodoroService } from '@/api/service/pomodoroService';
import { memoryService } from '@/api/service/memoryService';
import type {
  TreeNode,
  PlanTemplate,
  PomodoroConfig,
  PomodoroTimerState,
  PomodoroType,
  PomodoroPhase,
  BreakType,
  MemoryUnit,
  LinkedNoteSummary,
  MemoryDashboardStats,
  PlanPomodoroStats
} from '@/api/types';
import { POMODORO_TYPE_OPTIONS } from '@/constants/musicConfig';

import PomodoroForm from '@/components/pomodoro/PomodoroForm.vue';
import PomodoroFocus from '@/components/pomodoro/PomodoroFocus.vue';
import PomodoroRestView from '@/components/pomodoro/PomodoroRestView.vue';
import { Teleport } from 'vue';
import { useMusicStore } from '@/stores/musicStore';

// ==================== Props & Emits ====================

const props = defineProps<{
  node: TreeNode;
}>();

const emit = defineEmits<{
  'update:node': [node: TreeNode];
  'delete': [];
  'edit-template': [];
  'navigate': [nodeId: number | string];
}>();

// ==================== Stores ====================

const settingsStore = useSettingsStore();
const memoryStore = useMemoryStore();
const musicStore = useMusicStore();

// ==================== 弹窗控制状态 ====================
const miniMode = ref<'floating' | null>(null);

// ==================== 番茄钟核心状态 ====================

interface TimerData {
  config_id: number;
  config_name: string;
  config: PomodoroConfig;
  status: 'idle' | 'running' | 'paused' | 'completed';
  phase: PomodoroPhase;
  remaining: number;
  total: number;
  started_at: number;
  paused_at?: number;
  interval_id?: ReturnType<typeof setInterval>;
  completed_focus_count: number;
}

const timers = ref<Map<number, TimerData>>(new Map());
const hoveredTimer = ref<number | null>(null);
const focusVisible = ref(false);
const restVisible = ref(false);
const focusConfig = ref<PomodoroConfig | null>(null);
const currentConfigId = ref<number | null>(null);
const focusKey = ref(0);
const currentSession = ref(1);
const globalCompletedFocusCount = ref(0);
const currentRestType = ref<'short' | 'long'>('short');
const currentRestDuration = ref(300);
const STORAGE_KEY = 'planviewer_pomodoro_timers_v1';

// ==================== PlanViewer 核心状态 ====================

const loading = ref(false);
const planData = ref<PlanTemplate | null>(null);
const planPomodoros = ref<PomodoroConfig[]>([]);
const planStats = ref<PlanPomodoroStats | null>(null);
const memoryStats = ref<MemoryDashboardStats | null>(null);
const duePreview = ref<MemoryUnit[]>([]);
const showCreatePomodoro = ref(false);


// ==================== 计算属性 ====================

const isValidPlan = computed(() => !!props.node?.refId);
const planId = computed(() => props.node?.refId);

const activeTimers = computed(() =>
    Array.from(timers.value.values())
        .filter(t => t.status !== 'completed' && t.remaining > 0)
        .sort((a, b) => b.started_at - a.started_at)
);

const displayData = computed(() => planData.value || (props.node?.businessData as any) || {});

const taskTypeTag = computed(() => {
  const map: Record<string, string> = {
    reading: 'primary',
    practice: 'success',
    review: 'warning',
    exam: 'danger',
  };
  return map[displayData.value?.taskType] || 'info';
});

const typeIcon = computed(() => {
  const type = displayData.value?.taskType || 'reading';
  const map: Record<string, any> = {
    reading: Reading,
    practice: Collection,
    review: Timer,
    exam: Lightning,
    sport: Basketball,
    meditation: Moon,
  };
  return map[type] || MoreFilled;
});

const typeGradient = computed(() => {
  const type = displayData.value?.taskType || 'reading';
  const gradients: Record<string, string> = {
    reading: 'linear-gradient(135deg, #667eea 0%, #764ba2 100%)',
    practice: 'linear-gradient(135deg, #f093fb 0%, #f5576c 100%)',
    review: 'linear-gradient(135deg, #4facfe 0%, #00f2fe 100%)',
    exam: 'linear-gradient(135deg, #fa709a 0%, #fee140 100%)',
  };
  return gradients[type] || gradients.reading;
});

const canAddPomodoro = computed(() => planPomodoros.value.length < 5);
// ==================== 关键修复：安全的 linkedNotes 计算属性 ====================
const linkedNotes = computed<LinkedNoteSummary[]>(() => {
  // 优先使用 memoryStore.linkedNotes，如果不存在则使用本地状态
  const storeNotes = (memoryStore as any).linkedNotes;
  if (Array.isArray(storeNotes)) {
    return storeNotes.map((note: any) => ({
      nodeId: Number(note.nodeId ?? note.node_id ?? 0),
      nodeName: String(note.nodeName ?? note.node_name ?? note.name ?? '未命名笔记'),
      totalUnits: Number(note.totalUnits ?? note.total_units ?? 0),
      dueUnits: Number(note.dueUnits ?? note.due_units ?? 0),
      masteredRate: Number(note.masteredRate ?? note.mastered_rate ?? 0),
    }));
  }
  // 如果 store 中没有，返回空数组
  return [];
});



const focusTimerState = computed((): PomodoroTimerState | null => {
  if (!currentConfigId.value) return null;
  const timer = timers.value.get(currentConfigId.value);
  if (!timer) return null;

  return {
    total_focus_count: 0,
    config_id: timer.config_id,
    status: timer.status,
    phase: timer.phase,
    remaining_seconds: timer.remaining,
    total_seconds: timer.total,
    started_at: new Date(timer.started_at).toISOString(),
    paused_at: timer.paused_at ? new Date(timer.paused_at).toISOString() : undefined,
    completed_focus_count: timer.completed_focus_count,
    short_break_duration: settingsStore.shortBreakSeconds,
    long_break_duration: settingsStore.longBreakSeconds,
    focus_count_before_long_break: settingsStore.pomodoroLongBreakInterval,
    current_phase_duration: timer.total
  };
});
// ==================== 数据加载方法 ====================

async function loadPlanData() {
  const pid = planId.value;
  if (!pid) {
    console.warn('[PlanViewer] loadPlanData: 无 planId');
    return;
  }

  loading.value = true;
  try {
    console.log('[PlanViewer] 开始加载计划数据, planId:', pid);

    // 初始化基础数据
    planData.value = null;
    planPomodoros.value = [];
    duePreview.value = [];

    // 并行加载所有数据
    const results = await Promise.allSettled([
      planService.getById(pid).catch(e => {
        console.error('[PlanViewer] 获取计划失败:', e);
        return null;
      }),
      pomodoroService.getByPlanId(pid).catch(e => {
        console.error('[PlanViewer] 获取番茄钟失败:', e);
        return [];
      }),
      pomodoroService.getPlanStats(pid).catch(e => {
        console.error('[PlanViewer] 获取统计失败:', e);
        return null;
      }),
      memoryService.getDashboardStats(pid).catch(e => {
        console.error('[PlanViewer] 获取记忆统计失败:', e);
        return null;
      }),
      memoryService.getLinkedNotes(pid).catch(e => {
        console.error('[PlanViewer] 获取关联笔记失败:', e);
        return [];
      }),
    ]);

    console.log('[PlanViewer] 所有请求完成，结果状态:', results.map(r => r.status));

    // 安全地处理每个结果
    if (results[0].status === 'fulfilled' && results[0].value) {
      planData.value = results[0].value;
    }

    if (results[1].status === 'fulfilled') {
      const pomos = results[1].value;
      if (Array.isArray(pomos)) {
        planPomodoros.value = pomos.sort((a: any, b: any) => (a.sort_order || 0) - (b.sort_order || 0));
      } else {
        planPomodoros.value = [];
      }
    } else {
      planPomodoros.value = [];
    }

    if (results[2].status === 'fulfilled' && results[2].value) {
      planStats.value = results[2].value;
    }

    if (results[3].status === 'fulfilled' && results[3].value) {
      memoryStats.value = results[3].value;
    }

    // 关键修复：处理关联笔记数据
    if (results[4].status === 'fulfilled') {
      const rawNotes = results[4].value || [];
      console.log('[PlanViewer] 关联笔记原始数据:', rawNotes.length, '条');

      // 转换数据格式并存储到本地（因为 memoryStore 可能没有 linkedNotes）
      const convertedNotes = rawNotes.map((note: any) => ({
        nodeId: Number(note.nodeId ?? note.node_id ?? 0),
        nodeName: String(note.nodeName ?? note.node_name ?? note.name ?? '未命名笔记'),
        totalUnits: Number(note.totalUnits ?? note.total_units ?? 0),
        dueUnits: Number(note.dueUnits ?? note.due_units ?? 0),
        masteredRate: Number(note.masteredRate ?? note.mastered_rate ?? 0),
      }));

      // 如果 memoryStore 有 linkedNotes，更新它
      if ((memoryStore as any).linkedNotes !== undefined) {
        (memoryStore as any).linkedNotes = convertedNotes;
      }
    }

    // 加载待复习预览
    await loadDuePreview();

    console.log('[PlanViewer] 数据加载完成:', {
      planData: !!planData.value,
      pomodoros: planPomodoros.value.length,
      linkedNotes: linkedNotes.value.length,
      duePreview: duePreview.value.length
    });

  } catch (error) {
    console.error('[PlanViewer] 加载计划数据失败:', error);
    planPomodoros.value = [];
    duePreview.value = [];
    ElMessage.error('加载计划数据失败: ' + (error as Error).message);
  } finally {
    loading.value = false;
  }
}

async function loadDuePreview() {
  const pid = planId.value;
  if (!pid) {
    duePreview.value = [];
    return;
  }

  try {
    const units = await memoryService.getDueUnits(pid, undefined, 5);
    if (Array.isArray(units)) {
      duePreview.value = units;
      console.log('[PlanViewer] 待复习预览加载成功:', units.length);
    } else {
      duePreview.value = [];
    }
  } catch (e) {
    console.error('[PlanViewer] 加载待复习预览失败:', e);
    duePreview.value = [];
  }
}

async function refreshAll() {
  await loadPlanData();
  ElMessage.success('数据已刷新');
}



// ==================== 工具方法 ====================

function handleEdit() {
  emit('edit-template');
}


// ==================== 番茄钟方法 ====================

const isRestPhase = (phase: PomodoroPhase): boolean => {
  return phase === 'shortBreak' || phase === 'longBreak';
};

const getTypeColor = (type: PomodoroType): string =>
    POMODORO_TYPE_OPTIONS.find(opt => opt.value === type)?.color || '#409EFF';

const getPomodoroColor = (type: string): string => {
  const colors: Record<string, string> = {
    study: '#409EFF',
    sport: '#67C23A',
    meditation: '#9C27B0',
    other: '#909399',
  };
  return colors[type] || colors.other;
};

const getPomodoroButtonText = (id: number): string => {
  const timer = timers.value.get(id);
  if (!timer) return '开始';
  if (timer.status === 'paused') return '继续';
  if (timer.status === 'running') return '进行中';
  return '开始';
};

const formatTime = (seconds: number): string => {
  if (typeof seconds !== 'number' || isNaN(seconds) || seconds < 0) return '00:00';
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  return `${mins}:${secs.toString().padStart(2, '0')}`;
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
    timer.completed_focus_count++;
    globalCompletedFocusCount.value = timer.completed_focus_count;

    if (settingsStore.pomodoroRestMode === 'silent') {
      musicStore.stopMusic();
    } else {
      musicStore.pauseMusic();
    }

    const rest = calculateNextRest(timer.completed_focus_count);
    currentRestType.value = rest.type;
    currentRestDuration.value = rest.duration;

    const elapsed = Math.floor(timer.total - timer.remaining);
    if (elapsed > 5) {
      try {
        await pomodoroService.completeTimer(configId, elapsed);
      } catch (e) {
        console.error('保存专注记录失败:', e);
      }
    }

    focusVisible.value = false;

    timer.phase = rest.type === 'short' ? 'shortBreak' : 'longBreak';
    timer.status = 'running';
    timer.remaining = rest.duration;
    timer.total = rest.duration;
    timer.started_at = Date.now();

    setTimeout(() => {
      restVisible.value = true;
      startLocalTick(configId);
    }, 500);

    ElMessage.success(`🎉 专注完成！${rest.type === 'long' ? '长休息' : '短休息'}开始`);
  } else {
    timer.status = 'completed';
    timers.value.delete(configId);
    saveToStorage();

    restVisible.value = false;

    if (settingsStore.pomodoroAutoStartFocus && focusConfig.value) {
      setTimeout(() => {
        startTimer(focusConfig.value!, true);
      }, 500);
    } else {
      currentConfigId.value = null;
      focusConfig.value = null;
    }

    ElMessage.success('☕ 休息结束！准备好开始新的专注了吗？');
  }
};

const startTimer = async (config: PomodoroConfig, forceNew: boolean = false) => {
  const configId = config.id!;
  if (!configId || !config.name) {
    ElMessage.error('配置信息不完整');
    return;
  }

  if (forceNew && timers.value.has(configId)) {
    const existing = timers.value.get(configId)!;
    stopLocalTick(configId);
    timers.value.delete(configId);
  }

  if (timers.value.has(configId) && !forceNew) {
    const existing = timers.value.get(configId)!;
    if (isRestPhase(existing.phase)) {
      currentRestType.value = existing.phase === 'longBreak' ? 'long' : 'short';
      currentRestDuration.value = existing.remaining;
      restVisible.value = true;
      focusVisible.value = false;
    } else {
      enterFocus(existing);
    }
    return;
  }

  try {
    const state = await pomodoroService.startTimer(configId, forceNew);

    const focusSeconds = config.duration * 60;
    const timer: TimerData = {
      config_id: configId,
      config_name: config.name,
      config,
      status: 'running',
      phase: 'focus',
      remaining: state.remaining_seconds || focusSeconds,
      total: state.total_seconds || focusSeconds,
      started_at: Date.now(),
      completed_focus_count: state.completed_focus_count || globalCompletedFocusCount.value,
    };

    timers.value.set(configId, timer);
    startLocalTick(configId);
    saveToStorage();

    if (config.type !== 'other') {
      musicStore.startMusic({
        id: configId,
        type: config.type,
        useDefaultMusic: config.use_default_music,
        musicUrl: config.music_url,
      });
    }

    focusConfig.value = config;
    currentConfigId.value = configId;
    currentSession.value = timer.completed_focus_count + 1;
    focusVisible.value = true;
    restVisible.value = false;

  } catch (e) {
    ElMessage.error('启动番茄钟失败');
    console.error(e);
  }
};

const pauseTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || timer.status !== 'running') return;

  try {
    stopLocalTick(configId);
    await pomodoroService.pauseTimer(configId);

    timer.status = 'paused';
    timer.paused_at = Date.now();
    saveToStorage();
    musicStore.pauseMusic();

    hoveredTimer.value = null;
  } catch (e) {
    console.error('[PlanViewer] Pause failed:', e);
    ElMessage.error('暂停失败');
    if (timer.status === 'running') {
      startLocalTick(configId);
    }
  }
};

const resumeTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer || timer.status !== 'paused') return;

  try {
    await pomodoroService.resumeTimer(configId);

    timer.status = 'running';
    timer.paused_at = undefined;
    timer.started_at = Date.now();
    startLocalTick(configId);
    saveToStorage();
    musicStore.resumeMusic();

    hoveredTimer.value = null;
  } catch (e) {
    console.error('[PlanViewer] Resume failed:', e);
    ElMessage.error('恢复失败');
  }
};

const stopTimer = async (configId: number) => {
  const timer = timers.value.get(configId);
  if (!timer) return;

  stopLocalTick(configId);
  musicStore.stopMusic();

  const elapsed = Math.floor(timer.total - timer.remaining);

  if (timer.phase === 'focus' && elapsed > 5) {
    try {
      await pomodoroService.interruptTimer(configId);
      ElMessage.info(`专注中断，记录了 ${Math.floor(elapsed / 60)} 分钟`);
    } catch (e) {
      console.error('[PlanViewer] Interrupt record failed:', e);
    }
  } else if (timer.phase === 'focus') {
    ElMessage.info('专注时间太短，未保存记录');
  }

  timers.value.delete(configId);
  saveToStorage();

  if (currentConfigId.value === configId) {
    focusVisible.value = false;
    restVisible.value = false;
    currentConfigId.value = null;
    focusConfig.value = null;
  }

  hoveredTimer.value = null;
};

const enterFocus = (timer: TimerData) => {
  if (!timer?.config) {
    ElMessage.error('计时器数据不完整');
    return;
  }

  if (isRestPhase(timer.phase)) {
    currentConfigId.value = timer.config_id;
    focusConfig.value = timer.config;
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
      focusConfig.value = timer.config;
      currentConfigId.value = timer.config_id;
      currentSession.value = timer.completed_focus_count + 1;
      focusVisible.value = true;
      restVisible.value = false;
    }, 100);
    return;
  }

  focusConfig.value = timer.config;
  currentConfigId.value = timer.config_id;
  currentSession.value = timer.completed_focus_count + 1;
  focusVisible.value = true;
  restVisible.value = false;
};

const enterFocusMode = (config: PomodoroConfig) => {
  const existing = timers.value.get(config.id!);
  if (existing) {
    enterFocus(existing);
  } else {
    startTimer(config, true);
  }
};

const onFocusStart = () => {
  const timer = currentConfigId.value ? timers.value.get(currentConfigId.value) : null;
  if (timer && timer.phase === 'focus') {
    timer.status = 'running';
    startLocalTick(timer.config_id);
  }
};

const onFocusPause = () => {
  if (currentConfigId.value) pauseTimer(currentConfigId.value);
};

const onFocusResume = () => {
  if (currentConfigId.value) resumeTimer(currentConfigId.value);
};

const onFocusStop = () => {
  if (currentConfigId.value) stopTimer(currentConfigId.value);
};

const onFocusEnd = (actualDuration: number) => {
  if (currentConfigId.value) {
    stopTimer(currentConfigId.value);
  }
};

const onFocusComplete = (data: {
  record: any;
  restType: 'short' | 'long';
  restDuration: number;
  completedFocusCount: number;
}) => {
  const configId = currentConfigId.value;
  if (!configId) return;

  const timer = timers.value.get(configId);
  if (!timer) return;

  globalCompletedFocusCount.value = data.completedFocusCount;
  timer.completed_focus_count = data.completedFocusCount;
  timer.remaining = 0;
  completePhase(configId);
};

const onFocusExit = () => {
  focusVisible.value = false;
};

const onRestSkip = () => {
  const configId = currentConfigId.value;
  if (!configId) return;

  const timer = timers.value.get(configId);
  if (!timer || !isRestPhase(timer.phase)) return;

  stopLocalTick(configId);
  timer.status = 'completed';
  timers.value.delete(configId);
  saveToStorage();

  restVisible.value = false;

  if (settingsStore.pomodoroAutoStartFocus && focusConfig.value) {
    setTimeout(() => {
      startTimer(focusConfig.value!, true);
    }, 300);
  } else {
    currentConfigId.value = null;
  }

  ElMessage.info('已跳过休息');
};

const onRestStartNext = () => {
  const configId = currentConfigId.value;
  if (!configId) return;

  const timer = timers.value.get(configId);
  if (!timer) return;

  stopLocalTick(configId);
  timer.status = 'completed';
  timers.value.delete(configId);
  saveToStorage();

  restVisible.value = false;

  setTimeout(() => {
    if (focusConfig.value) {
      startTimer(focusConfig.value, true);
    }
  }, 300);
};

const onRestEnd = () => {
  const configId = currentConfigId.value;
  if (!configId) return;

  stopLocalTick(configId);
  timers.value.delete(configId);
  saveToStorage();

  restVisible.value = false;
  currentConfigId.value = null;
  focusConfig.value = null;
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
    console.error('保存番茄钟状态失败:', e);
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

      if (remaining <= 0 && item.status === 'running') {
        continue;
      }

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

      if (timer.status === 'running') {
        startLocalTick(item.config_id);

        if (timer.config && timer.config.type !== 'other') {
          musicStore.startMusic({
            id: item.config_id,
            type: timer.config.type,
            useDefaultMusic: timer.config.use_default_music,
            musicUrl: timer.config.music_url,
          });
        }
      }
    }
  } catch (e) {
    console.error('加载番茄钟状态失败:', e);
    localStorage.removeItem(STORAGE_KEY);
  }
};

async function handleCreatePomodoro(data: any) {
  try {
    await pomodoroService.create(data);
    showCreatePomodoro.value = false;
    await loadPlanData();
    ElMessage.success('创建成功');
  } catch (error) {
    ElMessage.error('创建失败');
  }
}

// ==================== 生命周期 ====================

let saveInterval: ReturnType<typeof setInterval>;

onMounted(() => {
  loadFromStorage();

  saveInterval = setInterval(saveToStorage, 5000);

  if (props.node?.refId) {
    loadPlanData();
  }

  window.addEventListener('beforeunload', saveToStorage);
});

onUnmounted(() => {
  clearInterval(saveInterval);
  window.removeEventListener('beforeunload', saveToStorage);
  timers.value.forEach(t => stopLocalTick(t.config_id));
});

watch(() => props.node?.id, (newId, oldId) => {
  if (newId && newId !== oldId) {
    planData.value = null;
    planPomodoros.value = [];
    duePreview.value = [];

    if (props.node?.refId) {
      loadPlanData();
    }
  }
}, { immediate: true });
</script>

<style scoped>
.plan-cockpit {
  display: flex;
  flex-direction: column;
  gap: 20px;
  padding: 24px;
  background: var(--bg-primary, #f5f7fa);
  min-height: 100%;
}

.plan-cockpit.eye-care {
  --bg-primary: #e8e4d9;
  --bg-secondary: #f5f2e8;
  --text-primary: #4a4a3a;
  --text-secondary: #6b6b5a;
}

/* ===== 全局悬浮计时器样式 ===== */
.global-timer-container {
  position: fixed;
  top: 80px;
  right: 20px;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  gap: 12px;
  pointer-events: none;
}

.global-timer-container > * {
  pointer-events: auto;
}

.floating-timer {
  position: relative;
  width: 280px;
  padding: 16px;
  background: rgba(255, 255, 255, 0.95);
  border-radius: 16px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.12);
  cursor: pointer;
  overflow: hidden;
  transition: all 0.3s ease;
  backdrop-filter: blur(10px);
  border: 1px solid rgba(255, 255, 255, 0.2);
}

.floating-timer:hover {
  transform: translateY(-4px) scale(1.02);
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.15);
}

.floating-timer.running {
  background: linear-gradient(135deg, rgba(255,255,255,0.95) 0%, rgba(236,245,255,0.95) 100%);
  border-left: 4px solid var(--type-color, #409EFF);
}

.floating-timer.rest {
  background: linear-gradient(135deg, rgba(255,255,255,0.95) 0%, rgba(240,253,244,0.95) 100%);
  border-left: 4px solid #10b981;
}

.timer-bg-effects {
  position: absolute;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
}

.pulse-rings {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
}

.pulse-ring {
  position: absolute;
  width: 100%;
  height: 100%;
  border: 2px solid var(--type-color);
  border-radius: 16px;
  opacity: 0;
  animation: pulse-ring 2s ease-out infinite;
}

.pulse-ring.ring-2 { animation-delay: 0.5s; }
.pulse-ring.ring-3 { animation-delay: 1s; }

@keyframes pulse-ring {
  0% { transform: scale(1); opacity: 0.5; }
  100% { transform: scale(1.2); opacity: 0; }
}

.gradient-orb {
  position: absolute;
  width: 60px;
  height: 60px;
  border-radius: 50%;
  filter: blur(20px);
  opacity: 0.3;
  top: -20px;
  right: -20px;
}

.timer-content {
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  z-index: 1;
}

.timer-icon {
  position: relative;
  width: 48px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 24px;
}

.pulse-dot {
  position: absolute;
  width: 8px;
  height: 8px;
  background: #10b981;
  border-radius: 50%;
  top: 4px;
  right: 4px;
  animation: pulse-dot 1.5s ease-in-out infinite;
}

@keyframes pulse-dot {
  0%, 100% { opacity: 1; transform: scale(1); }
  50% { opacity: 0.5; transform: scale(0.8); }
}

.timer-info {
  flex: 1;
  min-width: 0;
}

.timer-time {
  font-size: 24px;
  font-weight: 700;
  color: var(--text-primary, #1f2937);
  font-family: 'SF Mono', monospace;
  line-height: 1;
}

.timer-name {
  font-size: 13px;
  color: var(--text-secondary, #6b7280);
  margin-top: 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.timer-phase {
  font-size: 11px;
  color: #10b981;
  margin-top: 2px;
  font-weight: 500;
}

.timer-progress {
  position: absolute;
  bottom: 0;
  left: 0;
  right: 0;
  height: 3px;
  background: rgba(0,0,0,0.05);
  border-radius: 0 0 16px 16px;
  overflow: hidden;
}

.progress-bar {
  height: 100%;
  background: var(--type-color, #409EFF);
  transition: width 1s linear;
}

.hover-controls {
  position: absolute;
  top: 50%;
  right: 12px;
  transform: translateY(-50%) translateX(10px);
  display: flex;
  gap: 8px;
  opacity: 0;
  transition: all 0.3s ease;
  z-index: 10;
  pointer-events: auto;
}

.floating-timer.hovered .hover-controls {
  opacity: 1;
  transform: translateY(-50%) translateX(0);
}

.ctrl-btn {
  width: 36px;
  height: 36px;
  border-radius: 8px;
  border: none;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.2s;
  background: white;
  box-shadow: 0 2px 8px rgba(0,0,0,0.15);
  pointer-events: auto;
  -webkit-tap-highlight-color: transparent;
}

.ctrl-btn:active {
  transform: scale(0.95);
}

.ctrl-btn.pause { color: #e6a23c; }
.ctrl-btn.pause:hover { background: #fdf6ec; }

.ctrl-btn.resume { color: #67c23a; }
.ctrl-btn.resume:hover { background: #f0f9eb; }

.ctrl-btn.stop { color: #f56c6c; }
.ctrl-btn.stop:hover { background: #fef0f0; }

/* 动画 */
.timer-float-enter-active,
.timer-float-leave-active {
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
}

.timer-float-enter-from {
  opacity: 0;
  transform: translateX(100px) scale(0.8);
}

.timer-float-leave-to {
  opacity: 0;
  transform: translateX(-100px) scale(0.8);
}

/* ===== PlanViewer 样式 ===== */
.invalid-plan {
  background: white;
  border-radius: 12px;
  padding: 40px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.1);
}

.cockpit-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  background: var(--bg-secondary, white);
  border-radius: 12px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.06);
}

.plan-identity {
  display: flex;
  align-items: center;
  gap: 12px;
}

.plan-icon {
  width: 48px;
  height: 48px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.plan-titles {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.plan-name {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--text-primary, #1f2937);
}

.plan-tags {
  display: flex;
  gap: 6px;
}

.due-badge {
  animation: pulse 2s infinite;
}

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.8; }
}

.header-actions {
  display: flex;
  gap: 8px;
}

.cockpit-body {
  flex: 1;                    /* 新增：占据剩余空间 */
  display: flex;
  flex-direction: column;     /* 改为纵向 */
  padding: 0 24px 24px;       /* 调整内边距 */
}

.stats-column {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.stat-card {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px;
  background: var(--bg-secondary, white);
  border-radius: 10px;
  cursor: pointer;
  transition: all 0.2s;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.04);
}

.stat-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
}

.stat-icon {
  width: 36px;
  height: 36px;
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 16px;
  flex-shrink: 0;
}

.stat-content {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}

.stat-number {
  font-size: 20px;
  font-weight: 700;
  color: var(--text-primary, #1f2937);
  line-height: 1;
}

.stat-label {
  font-size: 11px;
  color: var(--text-secondary, #6b7280);
  margin-top: 2px;
}

.stat-detail {
  font-size: 10px;
  color: var(--text-secondary);
  text-align: right;
}

.stat-action {
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
  border-radius: 6px;
  font-size: 12px;
}

.stat-card.urgent .stat-number {
  color: #f56c6c;
  animation: pulse 1.5s infinite;
}

.link-notes-card {
  border: 2px dashed var(--el-border-color);
}

.link-notes-card:hover {
  border-color: #7c3aed;
  background: #f2f0ff;
}

.memory-column {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.memory-preview-section,
.linked-notes-section {
  background: var(--bg-secondary, white);
  border-radius: 12px;
  padding: 16px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.06);
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.section-header h4 {
  margin: 0;
  font-size: 14px;
  color: var(--text-primary);
}

.preview-cards {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.preview-card {
  padding: 12px;
  background: var(--bg-primary, #f5f7fa);
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
  border-left: 3px solid transparent;
}

.preview-card:hover {
  background: var(--el-fill-color-light);
  transform: translateX(4px);
}

.preview-card.status-new { border-left-color: #909399; }
.preview-card.status-learning { border-left-color: #e6a23c; }
.preview-card.status-review { border-left-color: #67c23a; }
.preview-card.status-lapsed { border-left-color: #f56c6c; }

.preview-cloze {
  font-size: 13px;
  color: var(--text-primary);
  margin-bottom: 6px;
  line-height: 1.4;
}

.preview-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.interval {
  font-size: 11px;
  color: var(--text-secondary);
}

.more-indicator {
  text-align: center;
  color: var(--text-secondary);
  font-size: 12px;
  padding: 6px;
}

.memory-empty {
  padding: 20px 0;
}

.empty-tip {
  color: var(--text-secondary);
  font-size: 12px;
  margin-top: 8px;
}

.notes-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.note-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 12px;
  background: var(--bg-primary, #f5f7fa);
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
}

.note-item:hover {
  background: var(--el-fill-color-light);
}

.note-info {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--text-primary);
  font-size: 13px;
}

.note-name {
  max-width: 150px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.note-stats {
  display: flex;
  align-items: center;
  gap: 8px;
}

.note-due {
  font-size: 11px;
  color: var(--text-secondary);
}

.note-due.has-due {
  color: #e6a23c;
  font-weight: 600;
}

.mastery-bar {
  width: 40px;
}

.notes-empty {
  padding: 10px 0;
}

.pomodoro-column {
  flex: 1;                    /* 新增：填满父容器 */
  display: flex;
  flex-direction: column;     /* 新增：内部纵向布局 */
  background: var(--bg-secondary, white);
  border-radius: 12px;
  padding: 16px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.06);
}

.pomodoro-simple-list {
  flex: 1;                    /* 新增：填满父容器 */
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));  /* 自动列数 */
  grid-auto-rows: minmax(150px, 1fr);  /* 行高自适应填满 */
  gap: 16px;
  overflow-y: auto;             /* 超出可滚动 */
  flex-direction: column;
}

.pomodoro-simple-item {
  display: flex;
  flex-direction: column;
  height: 100%;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  background: var(--bg-primary, #f5f7fa);
  border-radius: 8px;
  transition: all 0.2s;
  border: 1px solid transparent;
}

.pomodoro-simple-item:hover {
  background: var(--el-fill-color-light);
  border-color: var(--el-border-color);
}

.pomodoro-simple-item.active {
  background: #ecf5ff;
  border-color: #409eff;
}

.pomo-info {
  display: flex;
  align-items: center;
  gap: 10px;
  flex: 1;
  min-width: 0;
}

.pomo-color {
  width: 4px;
  height: 32px;
  border-radius: 2px;
  flex-shrink: 0;
}

.pomo-details {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.pomo-name {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.pomo-duration {
  font-size: 11px;
  color: var(--text-secondary);
  display: flex;
  align-items: center;
  gap: 4px;
}

.add-pomodoro-simple {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 12px;
  border: 2px dashed var(--el-border-color);
  border-radius: 8px;
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.add-pomodoro-simple:hover {
  border-color: var(--el-color-primary);
  color: var(--el-color-primary);
  background: var(--el-color-primary-light-9);
}

.link-dialog-content {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.dialog-hint {
  color: var(--text-secondary);
  font-size: 14px;
  margin: 0;
}

.tree-select {
  width: 100%;
}

.preview-info {
  margin-top: 8px;
}

.review-dialog :deep(.el-dialog__body) {
  padding: 0;
  height: 600px;
}

@media (max-width: 1200px) {
  .cockpit-body {
    grid-template-columns: 1fr 1fr;
    grid-template-rows: auto auto;
  }

  .stats-column {
    grid-column: 1;
    grid-row: 1;
    flex-direction: row;
    flex-wrap: wrap;
  }

  .stat-card {
    flex: 1;
    min-width: 120px;
  }

  .memory-column {
    grid-column: 1 / -1;
    grid-row: 2;
  }

  .pomodoro-column {
    grid-column: 2;
    grid-row: 1;
  }

  .global-timer-container {
    top: auto;
    bottom: 20px;
    right: 20px;
  }
}

@media (max-width: 768px) {
  .cockpit-body {
    grid-template-columns: 1fr;
  }

  .stats-column,
  .pomodoro-column {
    grid-column: 1;
  }

  .cockpit-header {
    flex-direction: column;
    gap: 12px;
    align-items: flex-start;
  }

  .header-actions {
    width: 100%;
    justify-content: flex-end;
  }

  .floating-timer {
    width: 260px;
    padding: 12px;
  }
}

/* 控制按钮区域不触发父元素点击 */
.hover-controls::before {
  content: '';
  position: absolute;
  inset: -10px;
  z-index: -1;
}
</style>