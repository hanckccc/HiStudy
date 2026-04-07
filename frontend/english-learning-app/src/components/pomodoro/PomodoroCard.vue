<!-- PomodoroCard.vue - 右上角撕开效果 -->
<template>
  <div
      class="pomodoro-card"
      :class="{
      'is-dragging': isDragging,
      'has-active-timer': hasActiveTimer,
      'is-hovered': isHovered,
      'corner-peeled': showPeel
    }"
      :style="{ '--type-color': typeColor }"
      @mouseenter="isHovered = true"
      @mouseleave="handleMouseLeave"
  >
    <!-- 撕开效果的角落层 - 右上角 -->
    <div class="corner-peel-container" @click.stop="handlePeelClick">
      <!-- 底层（撕开后的背面 - 红色警告色） -->
      <div class="peel-back">
        <div class="peel-pattern"></div>
        <div class="peel-texture"></div>
      </div>

      <!-- 删除按钮（从撕口跳出，带弹性动画） -->
      <Transition name="pop-out">
        <button
            type="button"
            v-if="showPeel"
            class="delete-btn-peeled"
            @click.stop="openDeleteConfirm"
        >
          <div class="btn-bg">
            <el-icon><Delete /></el-icon>
          </div>
          <div class="btn-ring"></div>
        </button>
      </Transition>

      <!-- 顶层（可撕开的角 - 带3D效果） -->
      <div class="peel-front" :class="{ 'peeled': showPeel }">
        <!-- 锯齿边缘 SVG -->
        <svg class="tear-edge" viewBox="0 0 80 80" preserveAspectRatio="none">
          <path d="M0,0 L80,0 L80,80 Z" fill="none" />
          <path
              class="tear-path"
              d="M80,80 Q75,75 80,70 Q75,65 80,60 Q75,55 80,50 Q75,45 80,40 Q75,35 80,30 Q75,25 80,20 Q75,15 80,10 Q75,5 80,0 L0,0 L0,5 Q5,5 10,0 Q15,5 20,0 Q25,5 30,0 Q35,5 40,0 Q45,5 50,0 Q55,5 60,0 Q65,5 70,0 Q75,5 80,0 Z"
          />
        </svg>

        <div class="peel-content">
          <div class="peel-hint">
            <el-icon><Scissor /></el-icon>
            <span class="hint-text">撕开</span>
          </div>
        </div>

        <!-- 3D 阴影 -->
        <div class="peel-shadow"></div>
        <div class="peel-fold-shadow"></div>
      </div>
    </div>

    <!-- ===== 嵌入卡片内部的删除确认层 ===== -->
    <Transition name="delete-confirm-slide">
      <div v-if="showDeleteConfirm" class="delete-confirm-overlay" @click.stop>
        <div class="delete-confirm-content">
          <div class="delete-icon-wrapper">
            <div class="delete-icon-bg">
              <el-icon :size="32" color="#ff4757"><Delete /></el-icon>
            </div>
            <div class="delete-icon-ring"></div>
          </div>

          <div class="delete-text">
            <h4>确认删除</h4>
            <p>确定要删除「{{ config.name }}」吗？</p>
          </div>
          <div class="delete-actions">
            <button
                type="button"
                class="btn-cancel-inline"
                @click.stop="cancelDelete"
                :disabled="deleting"
            >
              取消
            </button>
            <button
                type="button"
                class="btn-delete-inline"
                @click.stop="executeDelete"
                :disabled="deleting"
            >
              <span v-if="deleting" class="btn-spinner"></span>
              <span v-else>删除</span>
            </button>
          </div>
        </div>
      </div>
    </Transition>

    <!-- 动态背景层 -->
    <div class="card-bg-effects">
      <div class="gradient-orb" :style="{ background: typeColor }"></div>
      <div class="glass-shine"></div>
    </div>

    <!-- 活跃状态脉冲动画 -->
    <div v-if="hasActiveTimer" class="active-pulse-ring" :style="{ borderColor: typeColor }"></div>

    <!-- 头部 -->
    <div class="card-header">
      <div class="type-icon" :style="{
        background: `linear-gradient(135deg, ${typeColor}20 0%, ${typeColor}40 100%)`,
        color: typeColor,
        boxShadow: `0 4px 15px ${typeColor}30`
      }">
        <el-icon :size="24">
          <component :is="typeIcon" />
        </el-icon>
      </div>

      <div class="title-section">
        <h4 class="pomodoro-name">{{ config.name }}</h4>
        <div class="type-badge" :style="{
          background: `${typeColor}15`,
          color: typeColor,
          border: `1px solid ${typeColor}30`
        }">
          <span class="pulse-dot" v-if="hasActiveTimer"></span>
          {{ typeLabel }}
        </div>
      </div>
    </div>

    <!-- 中部：配置详情 -->
    <div class="config-section">
      <div class="config-grid">
        <div class="config-item" v-for="(item, index) in configItems" :key="index">
          <div class="item-icon-wrapper" :style="{
            background: `linear-gradient(135deg, ${item.color}15 0%, ${item.color}25 100%)`,
            color: item.color
          }">
            <el-icon :size="18">
              <component :is="item.icon" />
            </el-icon>
          </div>
          <div class="item-content">
            <span class="item-value" :style="{ color: item.color }">
              {{ item.value }}<small>{{ item.unit }}</small>
            </span>
            <span class="item-label">{{ item.label }}</span>
          </div>
        </div>
      </div>
    </div>

    <!-- 统计条 -->
    <div v-if="todayCount > 0" class="stats-bar">
      <div class="stats-track">
        <div
            class="stats-fill"
            :style="{
            width: `${Math.min(todayCount * 20, 100)}%`,
            background: `linear-gradient(90deg, ${typeColor} 0%, ${typeColor}80 100%)`
          }"
        ></div>
      </div>
      <span class="stats-text">今日已完成 {{ todayCount }} 个番茄</span>
    </div>

    <!-- 底部 -->
    <div class="card-footer">
      <div class="footer-status">
        <Transition name="status-fade" mode="out-in">
          <div v-if="hasActiveTimer" class="status-active">
            <span class="breathing-dot"></span>
            <span>专注进行中</span>
          </div>
        </Transition>
      </div>

      <button
          type="button"
          class="focus-btn"
          :class="{ 'is-active': hasActiveTimer }"
          :style="{
          background: hasActiveTimer
            ? 'linear-gradient(135deg, #67c23a 0%, #5daf34 100%)'
            : `linear-gradient(135deg, ${typeColor} 0%, ${typeColor}dd 100%)`
        }"
          @click="enterFocus"
          :disabled="showDeleteConfirm"
      >
        <span class="btn-content">
          <el-icon :size="18">
            <FullScreen v-if="!hasActiveTimer" />
            <VideoPlay v-else />
          </el-icon>
          <span>{{ hasActiveTimer ? '继续专注' : '开始专注' }}</span>
        </span>
        <div class="btn-shine"></div>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import {
  Delete,
  Scissor,
  Timer,
  Coffee,
  Headset,
  Mute,
  FullScreen,
  VideoPlay,
  TrendCharts,
  Reading,
  Moon,
  Basketball,
  MoreFilled
} from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';
import { pomodoroService } from '@/api/service/pomodoroService';
import type { PomodoroConfig, PomodoroTimerState, PomodoroType } from '@/api/types';

// 类型配置
const POMODORO_TYPE_OPTIONS = [
  { value: 'study', label: '学习', color: '#409EFF', icon: 'Reading' },
  { value: 'sport', label: '运动', color: '#67C23A', icon: 'Basketball' },
  { value: 'meditation', label: '冥想', color: '#9C27B0', icon: 'Moon' },
  { value: 'other', label: '其他', color: '#909399', icon: 'MoreFilled' },
] as const;

const props = defineProps<{
  config: PomodoroConfig;
  timerState?: PomodoroTimerState | null;
  isDragging?: boolean;
  todayCount?: number;
  mini?: boolean;  // 新增：紧凑模式
}>();

const emit = defineEmits<{
  deleted: [id: number];
}>();

const isHovered = ref(false);
const showPeel = ref(false);
const showDeleteConfirm = ref(false);
const deleting = ref(false);

const typeOption = computed(() =>
    POMODORO_TYPE_OPTIONS.find(opt => opt.value === props.config.type)
);

const typeColor = computed(() => typeOption.value?.color || '#409EFF');

const iconMap: Record<string, any> = {
  Reading, Basketball, Moon, MoreFilled,
  Timer, Coffee, Headset, Mute,
  TrendCharts, Delete, FullScreen, VideoPlay, Scissor
};

const typeIcon = computed(() => {
  const iconName = typeOption.value?.icon || 'Timer';
  return iconMap[iconName] || Timer;
});

const typeLabel = computed(() => typeOption.value?.label || '未知');

const hasActiveTimer = computed(() => {
  return props.timerState?.status === 'running' || props.timerState?.status === 'paused';
});

const hasMusic = computed(() => props.config.type !== 'other');
const musicColor = computed(() => {
  if (!hasMusic.value) return '#909399';
  return props.config.use_default_music ? typeColor.value : '#E6A23C';
});

const configItems = computed(() => [
  {
    icon: Timer,
    color: typeColor.value,
    value: props.config.duration,
    unit: '分钟',
    label: '专注时长'
  },
  {
    icon: Coffee,
    color: '#67C23A',
    value: props.config.break_duration,
    unit: '分钟',
    label: '休息时长'
  },
  {
    icon: hasMusic.value ? Headset : Mute,
    color: musicColor.value,
    value: hasMusic.value ? (props.config.use_default_music ? '默认' : '自定义') : '静音',
    unit: '',
    label: hasMusic.value ? (props.config.use_default_music ? '背景音乐' : '用户上传') : '无音乐'
  },
  {
    icon: TrendCharts,
    color: '#67c23a',
    value: props.todayCount || 0,
    unit: '次',
    label: '今日完成'
  }
].filter(item => item.label !== '今日完成' || props.todayCount));

// 点击撕开角落
const handlePeelClick = () => {
  if (hasActiveTimer.value) {
    ElMessage.warning('请先停止正在进行的专注计时');
    return;
  }
  showPeel.value = !showPeel.value;
};

// 鼠标离开卡片时自动合上
const handleMouseLeave = () => {
  isHovered.value = false;
  setTimeout(() => {
    if (!showDeleteConfirm.value) {
      showPeel.value = false;
    }
  }, 500);
};

// 打开删除确认（嵌入卡片）
const openDeleteConfirm = () => {
  showDeleteConfirm.value = true;
  showPeel.value = false; // 合上撕角
};

// 取消删除
const cancelDelete = () => {
  showDeleteConfirm.value = false;
};

// 执行删除
const executeDelete = async () => {
  if (!props.config.id) return;

  deleting.value = true;
  try {
    await pomodoroService.delete(props.config.id);
    showDeleteConfirm.value = false;
    emit('deleted', props.config.id);
    ElMessage.success('番茄钟已删除');
  } catch (error: any) {
    console.error('删除失败:', error);
    ElMessage.error(error.message || '删除失败，请重试');
  } finally {
    deleting.value = false;
  }
};

const enterFocus = () => {
  if (showDeleteConfirm.value) return;
  window.dispatchEvent(new CustomEvent('enter-focus-mode', {
    detail: props.config
  }));
};
</script>

<style scoped>
@import '@/styles/pomodoro/pomodoro-card.css';
</style>