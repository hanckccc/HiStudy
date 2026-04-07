<!-- PomodoroManager.vue - 更新以适配新 Form 样式 -->
<template>
  <div class="pomodoro-manager">
    <div class="manager-header">
      <div class="header-glass">
        <div class="title-section">
          <div class="title-icon css-tomato-icon">
            <div class="tomato-body">🍅</div>
            <div class="tomato-glow"></div>
          </div>
          <div class="title-text">
            <h4>番茄钟配置</h4>
            <span class="subtitle">管理你的专注时光</span>
          </div>
        </div>

        <div class="header-stats">
          <div class="stat-badge" v-if="pomodoroList.length > 0">
            <span class="stat-num">{{ pomodoroList.length }}</span>
            <span class="stat-den">/ 4</span>
          </div>
        </div>
      </div>

      <button
          v-if="canAddMore"
          class="btn-create"
          @click="openCreateDialog"
          :style="{ background: `linear-gradient(135deg, ${accentColor} 0%, ${accentColor}dd 100%)` }"
      >
        <el-icon><Plus /></el-icon>
        <span>新建番茄钟</span>
      </button>
    </div>

    <!-- 番茄钟网格 -->
    <div v-if="pomodoroList.length > 0" class="pomodoro-grid">
      <PomodoroCard
          v-for="(pomodoro, index) in pomodoroList"
          :key="pomodoro.id"
          :config="pomodoro"
          :timer-state="timerStates.get(pomodoro.id!)"
          :can-edit="true"
          :today-count="todayStats.get(pomodoro.id!)"
          @edit="handleEdit"
          @deleted="handleDelete"
          class="grid-item"
          :style="{ animationDelay: `${index * 0.1}s` }"
      />
    </div>

    <!-- 空状态 -->
    <div v-else class="empty-state">
      <div class="empty-icon css-empty-anim">
        <div class="empty-circle">
          <div class="empty-inner">⏱️</div>
        </div>
        <div class="floating-shapes">
          <span v-for="n in 5" :key="n" class="shape"></span>
        </div>
      </div>
      <h3>开始你的第一次专注</h3>
      <p>创建番茄钟，让专注变得简单有趣</p>
      <button
          class="btn-create large"
          @click="openCreateDialog"
          :style="{ background: `linear-gradient(135deg, ${accentColor} 0%, ${accentColor}dd 100%)` }"
      >
        <el-icon><Plus /></el-icon>
        <span>创建第一个番茄钟</span>
      </button>
    </div>

    <!-- 创建/编辑对话框 - 关键修改：适配新 Form 样式 -->
    <el-dialog
        v-model="showCreateDialog"
        :title="null"
        width="560px"
        destroy-on-close
        class="modern-form-dialog"
        :close-on-click-modal="false"
        :show-close="false"
    >
      <PomodoroForm
          :plan-id="planId"
          :is-edit="isEdit"
          :initial-data="editingPomodoro"
          @submit="handleSubmit"
          @cancel="closeDialog"
      />
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { Plus } from '@element-plus/icons-vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import type { PomodoroConfig, PomodoroTimerState, CreatePomodoroRequest } from '@/api/types';
import { pomodoroService } from '@/api/service/pomodoroService';
import { MAX_POMODORO_PER_PLAN } from '@/constants/musicConfig';
import PomodoroCard from '@/components/pomodoro/PomodoroCard.vue';
import PomodoroForm from '@/components/pomodoro/PomodoroForm.vue';

const props = defineProps<{ planId: number }>();

const pomodoroList = ref<PomodoroConfig[]>([]);
const timerStates = ref<Map<number, PomodoroTimerState>>(new Map());
const todayStats = ref<Map<number, number>>(new Map());
const showCreateDialog = ref(false);
const isEdit = ref(false);
const editingPomodoro = ref<PomodoroConfig | null>(null);
const loading = ref(false);
const accentColor = computed(() => '#409EFF');

const canAddMore = computed(() => pomodoroList.value.length < MAX_POMODORO_PER_PLAN);

// 关键方法：打开创建对话框
const openCreateDialog = () => {
  isEdit.value = false;
  editingPomodoro.value = null;
  showCreateDialog.value = true;
};

// 关键方法：关闭对话框
const closeDialog = () => {
  showCreateDialog.value = false;
  // 延迟重置，避免关闭动画时内容闪烁
  setTimeout(() => {
    isEdit.value = false;
    editingPomodoro.value = null;
  }, 300);
};

const loadPomodoros = async () => {
  try {
    loading.value = true;
    const list = await pomodoroService.getByPlanId(props.planId);
    pomodoroList.value = list.sort((a, b) => a.sort_order - b.sort_order);
    await loadTodayStats();
    await loadTimerStates();
  } catch (error) {
    ElMessage.error('加载番茄钟失败');
  } finally {
    loading.value = false;
  }
};

const loadTimerStates = async () => {
  for (const pomodoro of pomodoroList.value) {
    if (!pomodoro.id) continue;
    try {
      const state = await pomodoroService.getTimerState(pomodoro.id);
      if (state && (state.status === 'running' || state.status === 'paused')) {
        timerStates.value.set(pomodoro.id, state);
      }
    } catch (e) {}
  }
};

let pollTimer: ReturnType<typeof setInterval> | null = null;

const startPolling = () => {
  pollTimer = setInterval(async () => {
    for (const [id, state] of timerStates.value) {
      if (state.status === 'running' || state.status === 'paused') {
        try {
          const newState = await pomodoroService.getTimerState(id);
          if (newState) {
            timerStates.value.set(id, newState);
          } else {
            timerStates.value.delete(id);
          }
        } catch (e) {}
      }
    }
  }, 5000);
};

const loadTodayStats = async () => {
  try {
    const stats = await pomodoroService.getPlanStats(props.planId);
    for (const pomodoro of pomodoroList.value) {
      todayStats.value.set(pomodoro.id!, stats.today_completed || 0);
    }
  } catch (error) {}
};

const handleEdit = (pomodoro: PomodoroConfig) => {
  isEdit.value = true;
  editingPomodoro.value = pomodoro;
  showCreateDialog.value = true;
};

const handleDelete = async (id: number) => {
  try {
    await ElMessageBox.confirm('确定要删除这个番茄钟吗？', '确认删除', { type: 'warning' });
    await pomodoroService.delete(id);
    timerStates.value.delete(id);
    await loadPomodoros();
    ElMessage.success('删除成功');
  } catch (error) {
    if (error !== 'cancel') ElMessage.error('删除失败');
  }
};

const handleSubmit = async (data: CreatePomodoroRequest) => {
  try {
    if (isEdit.value && editingPomodoro.value) {
      await pomodoroService.update({ id: editingPomodoro.value.id!, ...data });
      ElMessage.success('更新成功');
    } else {
      await pomodoroService.create(data);
      ElMessage.success('创建成功');
    }
    closeDialog();
    await loadPomodoros();
  } catch (error) {
    ElMessage.error(isEdit.value ? '更新失败' : '创建失败');
  }
};

const handleStateChanged = (e: CustomEvent) => {
  const { configId, state } = e.detail;
  if (state) timerStates.value.set(configId, state);
  else timerStates.value.delete(configId);
  loadTodayStats();
};

onMounted(() => {
  loadPomodoros();
  startPolling();
  window.addEventListener('pomodoro-state-changed', handleStateChanged as EventListener);
});

onUnmounted(() => {
  if (pollTimer) clearInterval(pollTimer);
  window.removeEventListener('pomodoro-state-changed', handleStateChanged as EventListener);
});
</script>

<style scoped>
@import "@/styles/pomodoro/pomodoro-manager.css";
</style>