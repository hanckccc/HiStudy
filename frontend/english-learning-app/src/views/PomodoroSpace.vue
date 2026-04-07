<!-- src/views/PomodoroSpace.vue -->
<template>
  <div class="pomodoro-space" :class="{ 'eye-care': settingsStore.eyeCareMode }">
    <!-- 左侧：学习计划列表 -->
    <aside class="plan-sidebar">
      <div class="sidebar-header">
        <h3>📚 学习计划</h3>
        <el-input
            v-model="searchQuery"
            placeholder="搜索计划"
            prefix-icon="Search"
            clearable
            size="small"
        />
      </div>

      <div class="plan-list">
        <div
            v-for="plan in filteredPlans"
            :key="plan.id"
            class="plan-item"
            :class="{ active: selectedPlan?.id === plan.id }"
            @click="selectPlan(plan)"
        >
          <div class="plan-icon">
            <el-icon :size="20"><Document /></el-icon>
          </div>
          <div class="plan-info">
            <span class="plan-name">{{ plan.planName }}</span>
            <span class="plan-meta">
              {{ plan.taskType }} · {{ plan.frequency }}
            </span>
          </div>
          <el-badge
              v-if="getPlanPomodoroCount(plan.id!)"
              :value="getPlanPomodoroCount(plan.id!)"
              class="pomodoro-badge"
          />
        </div>

        <el-empty v-if="filteredPlans.length === 0" description="暂无计划" :image-size="60" />
      </div>
    </aside>

    <!-- 中间：番茄钟展示 -->
    <main class="pomodoro-main">
      <template v-if="selectedPlan">
        <div class="main-header">
          <div class="plan-title">
            <h2>{{ selectedPlan.name }}</h2>
            <el-tag size="small" effect="plain">{{ selectedPlan.taskType }}</el-tag>
          </div>
          <div class="header-stats">
            <div class="stat-item">
              <span class="stat-value">{{ todayCompleted }}</span>
              <span class="stat-label">今日完成</span>
            </div>
            <div class="stat-item">
              <span class="stat-value">{{ totalFocusTime }}</span>
              <span class="stat-label">专注时长(分)</span>
            </div>
          </div>
        </div>

        <div class="pomodoro-grid">
          <PomodoroCard
              v-for="pomodoro in planPomodoros"
              :key="pomodoro.id"
              :config="pomodoro"
              :timer-state="timerStates.get(pomodoro.id!)"
              :can-edit="false"
              @start="handleStart"
              @pause="handlePause"
              @resume="handleResume"
              @stop="handleStop"
              @deleted="handleDelete"
              @enter-focus="enterFocusMode"
          />

          <!-- 添加按钮 -->
          <div
              v-if="canAddMore"
              class="add-pomodoro-card"
              @click="showCreateDialog = true"
          >
            <el-icon :size="32"><Plus /></el-icon>
            <span>添加番茄钟</span>
            <small>还可添加 {{ remainingSlots }} 个</small>
          </div>
        </div>
      </template>

      <el-empty v-else description="选择一个学习计划开始专注" :image-size="120">
        <template #description>
          <p>在左侧选择一个学习计划</p>
          <p class="empty-tip">或创建新的番茄钟配置</p>
        </template>
      </el-empty>
    </main>

    <!-- 创建对话框 -->
    <el-dialog
        v-model="showCreateDialog"
        title="新建番茄钟"
        width="600px"
        destroy-on-close
    >
      <PomodoroForm
          v-if="selectedPlan"
          :plan-id="selectedPlan.id!"
          @submit="handleCreate"
          @cancel="showCreateDialog = false"
      />
    </el-dialog>
    <!-- 专注模式弹窗 -->
    <PomodoroFocus
        :visible="focusModeVisible"
        :config="focusModeConfig!"
        :timer-state="focusModeTimerState"
        @start="handleFocusStart"
        @pause="handleFocusPause"
        @resume="handleFocusResume"
        @stop="handleFocusStop"
        @exit="exitFocusMode"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { Document, Plus, Search } from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';
import { useSettingsStore } from '@/stores/settingsStore';
import { pomodoroService } from '@/api/service/pomodoroService';
import { planService } from '@/api/service/planService';
import type { PomodoroConfig, PomodoroTimerState, PlanTemplate, CreatePomodoroRequest } from '@/api/types';
import { MAX_POMODORO_PER_PLAN } from '@/constants/musicConfig';
import PomodoroCard from '@/components/pomodoro/PomodoroCard.vue';
import PomodoroForm from '@/components/pomodoro/PomodoroForm.vue';
import PomodoroFocus from '@/components/pomodoro/PomodoroFocus.vue';

const settingsStore = useSettingsStore();

// 状态
const plans = ref<PlanTemplate[]>([]);
const selectedPlan = ref<PlanTemplate | null>(null);
const planPomodoros = ref<PomodoroConfig[]>([]);
const allPomodoros = ref<Map<number, PomodoroConfig[]>>(new Map());
const timerStates = ref<Map<number, PomodoroTimerState>>(new Map());
const searchQuery = ref('');
const showCreateDialog = ref(false);
const loading = ref(false);
const todayCompleted = ref(0);
const totalFocusTime = ref(0);

// 专注模式状态
const focusModeVisible = ref(false);
const focusModeConfig = ref<PomodoroConfig | null>(null);
const focusModeTimerState = computed(() => {
  if (!focusModeConfig.value) return null;
  return timerStates.value.get(focusModeConfig.value.id!);
});

// 进入专注模式
const enterFocusMode = (config: PomodoroConfig) => {
  focusModeConfig.value = config;
  focusModeVisible.value = true;
};

// 退出专注模式
const exitFocusMode = () => {
  focusModeVisible.value = false;
  focusModeConfig.value = null;
};

// 专注模式的事件处理（复用原有逻辑）
const handleFocusStart = async () => {
  if (focusModeConfig.value) {
    await handleStart(focusModeConfig.value.id!);
  }
};

const handleFocusPause = async () => {
  if (focusModeConfig.value) {
    await handlePause(focusModeConfig.value.id!);
  }
};

const handleFocusResume = async () => {
  if (focusModeConfig.value) {
    await handleResume(focusModeConfig.value.id!);
  }
};

const handleFocusStop = async () => {
  if (focusModeConfig.value) {
    await handleStop(focusModeConfig.value.id!);
    // 结束专注后退出全屏
    exitFocusMode();
  }
};

const handleDelete = async (id: number) => {
  // 从当前列表中移除
  const index = planPomodoros.value.findIndex(p => p.id === id);
  if (index > -1) {
    planPomodoros.value.splice(index, 1);
  }

  // 从所有计划缓存中移除
  if (selectedPlan.value) {
    const cached = allPomodoros.value.get(selectedPlan.value.id!);
    if (cached) {
      const filtered = cached.filter(p => p.id !== id);
      allPomodoros.value.set(selectedPlan.value.id!, filtered);
    }
  }

  // 清除计时器状态
  timerStates.value.delete(id);

  // 刷新统计数据
  if (selectedPlan.value) {
    await loadPlanStats(selectedPlan.value.id!);
  }
};
// 定时器
let pollTimer: ReturnType<typeof setInterval> | null = null;

// 计算属性
const filteredPlans = computed(() => {
  if (!searchQuery.value) return plans.value;
  const query = searchQuery.value.toLowerCase();
  return plans.value.filter(p =>
      p.name.toLowerCase().includes(query) ||
      p.taskType.toLowerCase().includes(query)
  );
});

const canAddMore = computed(() => {
  if (!selectedPlan.value) return false;
  const count = planPomodoros.value.length;
  return count < MAX_POMODORO_PER_PLAN;
});

const remainingSlots = computed(() => {
  if (!selectedPlan.value) return 0;
  return MAX_POMODORO_PER_PLAN - planPomodoros.value.length;
});

// 方法
const loadPlans = async () => {
  try {
    const list = await planService.getAll();
    plans.value = list.filter(p => !p.disabled);
    // 预加载所有计划的番茄钟
    for (const plan of plans.value) {
      await loadPlanPomodoros(plan.id!);
    }
  } catch (error) {
    ElMessage.error('加载计划失败');
  }
};

const loadPlanPomodoros = async (planId: number) => {
  try {
    const list = await pomodoroService.getByPlanId(planId);
    allPomodoros.value.set(planId, list);
    if (selectedPlan.value?.id === planId) {
      planPomodoros.value = list.sort((a, b) => a.sortOrder - b.sortOrder);
    }
  } catch (error) {
    console.error('加载番茄钟失败', error);
  }
};

const getPlanPomodoroCount = (planId: number) => {
  return allPomodoros.value.get(planId)?.length || 0;
};

const selectPlan = (plan: PlanTemplate) => {
  selectedPlan.value = plan;
  planPomodoros.value = allPomodoros.value.get(plan.id!) || [];
  // 加载统计数据
  loadPlanStats(plan.id!);
};

const loadPlanStats = async (planId: number) => {
  try {
    // 使用真实的统计 API
    const stats = await pomodoroService.getPlanStats(planId);
    todayCompleted.value = stats.todayCompleted;
    totalFocusTime.value = stats.todayMinutes;
  } catch (error) {
    console.error('加载统计失败:', error);
    // 降级到模拟数据
    todayCompleted.value = 0;
    totalFocusTime.value = 0;
  }
};

// 番茄钟操作
const handleStart = async (id: number) => {
  try {
    const state = await pomodoroService.startTimer(id);
    timerStates.value.set(id, state);
    ElMessage.success('开始专注');
  } catch (error) {
    ElMessage.error('启动失败');
  }
};

const handlePause = async (id: number) => {
  try {
    const state = await pomodoroService.pauseTimer(id);
    timerStates.value.set(id, state);
  } catch (error) {
    ElMessage.error('操作失败');
  }
};

const handleResume = async (id: number) => {
  try {
    const state = await pomodoroService.resumeTimer(id);
    timerStates.value.set(id, state);
  } catch (error) {
    ElMessage.error('操作失败');
  }
};

const handleStop = async (id: number) => {
  try {
    const state = await pomodoroService.stopTimer(id);
    timerStates.value.delete(id);
  } catch (error) {
    ElMessage.error('操作失败');
  }
};

const handleCreate = async (data: CreatePomodoroRequest) => {
  try {
    await pomodoroService.create(data);
    showCreateDialog.value = false;
    await loadPlanPomodoros(data.planId);
    ElMessage.success('创建成功');
  } catch (error) {
    ElMessage.error('创建失败');
  }
};
// 添加今日概览加载
const loadTodayOverview = async () => {
  try {
    const overview = await pomodoroService.getTodayOverview();
    // 可以显示全局今日统计
  } catch (error) {
    console.error('加载今日概览失败:', error);
  }
};
// 轮询
const startPolling = () => {
  if (pollTimer) return;

  pollTimer = setInterval(() => {
    let hasUpdate = false;

    timerStates.value.forEach((state, id) => {
      if (state.status === 'running' && state.remainingSeconds > 0) {
        // 创建新对象触发响应式更新
        const newState = { ...state };
        newState.remainingSeconds--;

        if (newState.remainingSeconds <= 0) {
          newState.remainingSeconds = 0;
          newState.status = 'completed';

          const pomodoro = planPomodoros.value.find(p => p.id === id);
          if (pomodoro) {
            ElMessage.success(`「${pomodoro.name}」完成！休息一下吧`);
          }
        }

        timerStates.value.set(id, newState);
        hasUpdate = true;
      }
    });

    // 强制触发更新（Map 的变更 Vue 可能检测不到）
    if (hasUpdate) {
      timerStates.value = new Map(timerStates.value);
    }
  }, 1000);
};

// 生命周期
onMounted(() => {
  loadPlans();
  loadTodayOverview(); // 新增
  startPolling();
});

onUnmounted(() => {
  if (pollTimer) clearInterval(pollTimer);
});
</script>

<style scoped>
.pomodoro-space {
  display: flex;
  height: 100%;
  background: #f5f7fa;
  overflow: hidden;
}

/* 左侧边栏 */
.plan-sidebar {
  width: 280px;
  background: white;
  border-right: 1px solid var(--el-border-color-lighter);
  display: flex;
  flex-direction: column;
}

.sidebar-header {
  padding: 20px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.sidebar-header h3 {
  margin: 0 0 12px;
  font-size: 18px;
  color: var(--el-text-color-primary);
}

.plan-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.plan-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
  margin-bottom: 4px;
}

.plan-item:hover {
  background: var(--el-fill-color-light);
}

.plan-item.active {
  background: var(--el-color-primary-light-9);
  border-left: 3px solid var(--el-color-primary);
}

.plan-icon {
  width: 40px;
  height: 40px;
  border-radius: 8px;
  background: var(--el-fill-color);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-text-color-secondary);
}

.plan-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.plan-name {
  font-weight: 500;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.plan-meta {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.pomodoro-badge :deep(.el-badge__content) {
  background-color: var(--el-color-success);
}

/* 主内容区 */
.pomodoro-main {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
}

.main-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
  padding-bottom: 20px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.plan-title {
  display: flex;
  align-items: center;
  gap: 12px;
}

.plan-title h2 {
  margin: 0;
  font-size: 24px;
  color: var(--el-text-color-primary);
}

.header-stats {
  display: flex;
  gap: 24px;
}

.stat-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}

.stat-value {
  font-size: 28px;
  font-weight: 700;
  color: var(--el-color-primary);
}

.stat-label {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

/* 番茄钟网格 */
.pomodoro-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 20px;
}

.add-pomodoro-card {
  border: 2px dashed var(--el-border-color);
  border-radius: 12px;
  padding: 24px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  cursor: pointer;
  transition: all 0.3s;
  min-height: 200px;
  color: var(--el-text-color-secondary);
}

.add-pomodoro-card:hover {
  border-color: var(--el-color-primary);
  color: var(--el-color-primary);
  background: var(--el-color-primary-light-9);
}

.empty-tip {
  color: var(--el-text-color-secondary);
  font-size: 14px;
}

/* 护眼模式 */
.pomodoro-space.eye-care {
  filter: sepia(10%) saturate(90%);
}

.pomodoro-space.eye-care .plan-sidebar {
  background: #f5f2e8;
}
</style>