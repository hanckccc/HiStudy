<!-- src/components/pomodoro/DanmakuLayer.vue -->
<template>
  <div class="danmaku-container" :class="{ 'focus-mode': mode === 'focus', 'rest-mode': mode === 'rest' }">
    <!-- 背景氛围粒子 -->
    <div class="ambient-layer">
      <div
          v-for="n in particleCount"
          :key="`p-${n}`"
          class="ambient-particle"
          :style="ambientStyle(n)"
      ></div>
    </div>

    <!-- 主弹幕轨道 - 快速 -->
    <div class="danmaku-track track-fast">
      <TransitionGroup name="danmaku-slide">
        <div
            v-for="item in fastTrackItems"
            :key="item.id"
            class="danmaku-item"
            :class="[item.type, item.size]"
            :style="item.style"
        >
          <span class="item-icon">{{ item.icon }}</span>
          <span class="item-text">{{ item.text }}</span>
        </div>
      </TransitionGroup>
    </div>

    <!-- 主弹幕轨道 - 中速 -->
    <div class="danmaku-track track-normal">
      <TransitionGroup name="danmaku-slide-slow">
        <div
            v-for="item in normalTrackItems"
            :key="item.id"
            class="danmaku-item"
            :class="[item.type, item.size]"
            :style="item.style"
        >
          <span class="item-icon">{{ item.icon }}</span>
          <span class="item-text">{{ item.text }}</span>
        </div>
      </TransitionGroup>
    </div>

    <!-- 主弹幕轨道 - 慢速 -->
    <div class="danmaku-track track-slow">
      <TransitionGroup name="danmaku-slide-slower">
        <div
            v-for="item in slowTrackItems"
            :key="item.id"
            class="danmaku-item"
            :class="[item.type, item.size]"
            :style="item.style"
        >
          <span class="item-icon">{{ item.icon }}</span>
          <span class="item-text">{{ item.text }}</span>
        </div>
      </TransitionGroup>
    </div>

    <!-- 顶部激励横幅 -->
    <Transition name="fade-up">
      <div v-if="currentBanner" class="motivation-banner" :key="currentBanner.text">
        <div class="banner-glow" :class="mode"></div>
        <span class="banner-icon">{{ currentBanner.icon }}</span>
        <span class="banner-text">{{ currentBanner.text }}</span>
      </div>
    </Transition>

    <!-- 底部状态提示 -->
    <div class="status-tips">
      <TransitionGroup name="tip-fade">
        <div
            v-for="tip in activeTips"
            :key="tip.id"
            class="status-tip"
            :class="tip.type"
        >
          <span class="tip-pulse"></span>
          <span class="tip-text">{{ tip.text }}</span>
        </div>
      </TransitionGroup>
    </div>

    <!-- 进度里程碑标记 -->
    <div class="milestone-markers">
      <div
          v-for="milestone in visibleMilestones"
          :key="milestone"
          class="milestone-marker"
          :class="{ 'achieved': progress * 100 >= milestone }"
          :style="{ left: `${milestone}%` }"
      >
        <div class="marker-line"></div>
        <div class="marker-label">{{ milestone }}%</div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';

interface DanmakuItem {
  id: string;
  text: string;
  icon: string;
  type: 'focus' | 'encourage' | 'rest' | 'breath' | 'time' | 'milestone';
  size: 'normal' | 'large' | 'small';
  style: Record<string, string>;
}

interface StatusTip {
  id: string;
  text: string;
  type: 'info' | 'success' | 'warning' | 'milestone';
}

interface Banner {
  text: string;
  icon: string;
}

const props = defineProps<{
  enabled: boolean;
  mode: 'focus' | 'rest';
  remainingSeconds: number;
  totalSeconds: number;
  progress: number; // 0-1
}>();

const emit = defineEmits<{
  milestone: [percent: number];
}>();

// 内容库
const focusContents = [
  { text: '保持专注，你正在进步', icon: '🎯', type: 'focus' },
  { text: '深呼吸，保持节奏', icon: '🫁', type: 'breath' },
  { text: '每一分钟都很珍贵', icon: '⏱️', type: 'time' },
  { text: '排除杂念，专注当下', icon: '🧘', type: 'focus' },
  { text: '你比自己想象的更强大', icon: '💪', type: 'encourage' },
  { text: '心流状态正在形成', icon: '🌊', type: 'focus' },
  { text: '坚持下去，别放弃', icon: '🔥', type: 'encourage' },
  { text: '注意力是稀缺资源，珍惜它', icon: '💎', type: 'focus' },
  { text: '慢慢来，比较快', icon: '🐢', type: 'encourage' },
  { text: '专注是一种超能力', icon: '🦸', type: 'encourage' },
  { text: '此刻，世界只有你和目标', icon: '🌍', type: 'focus' },
  { text: '质量 > 数量', icon: '✨', type: 'focus' },
  { text: '再坚持一下，你可以的', icon: '⛽', type: 'encourage' },
  { text: '专注时间 +1', icon: '⏳', type: 'time' },
  { text: '保持这个节奏', icon: '🎵', type: 'focus' },
];

const restContents = [
  { text: '起来活动一下，喝口水', icon: '🚰', type: 'rest' },
  { text: '看看远处，放松眼睛', icon: '👀', type: 'rest' },
  { text: '深呼吸，放松肩膀', icon: '🧘', type: 'breath' },
  { text: '站起来伸展一下', icon: '🤸', type: 'rest' },
  { text: '闭目养神片刻', icon: '😌', type: 'rest' },
  { text: '走动一下，活动筋骨', icon: '🚶', type: 'rest' },
  { text: '做个眼保健操', icon: '👁️', type: 'rest' },
  { text: '喝杯水，补充水分', icon: '💧', type: 'rest' },
  { text: '让大脑休息一下', icon: '🧠', type: 'rest' },
  { text: '欣赏一下窗外的风景', icon: '🪟', type: 'rest' },
  { text: '做做颈部运动', icon: '🦒', type: 'rest' },
  { text: '放松眼部肌肉', icon: '👁️‍🗨️', type: 'rest' },
];

const focusBanners: Banner[] = [
  { text: '专注时刻', icon: '🎯' },
  { text: '心流进行中', icon: '🌊' },
  { text: '深度工作', icon: '💼' },
  { text: '全力以赴', icon: '🔥' },
  { text: '沉浸当下', icon: '🧘' },
  { text: '效率模式', icon: '⚡' },
];

const restBanners: Banner[] = [
  { text: '休息时刻', icon: '☕' },
  { text: '放松身心', icon: '🧘' },
  { text: '充电中', icon: '🔋' },
  { text: '恢复精力', icon: '💪' },
];

// 响应式数据
const fastTrackItems = ref<DanmakuItem[]>([]);
const normalTrackItems = ref<DanmakuItem[]>([]);
const slowTrackItems = ref<DanmakuItem[]>([]);
const currentBanner = ref<Banner | null>(null);
const activeTips = ref<StatusTip[]>([]);
const achievedMilestones = ref<Set<number>>(new Set());
const particleCount = 15;

let timers: ReturnType<typeof setInterval>[] = [];
let itemIdCounter = 0;

// 计算属性
const visibleMilestones = computed(() => [25, 50, 75]);

// 生成氛围粒子样式
const ambientStyle = (n: number) => ({
  left: `${Math.random() * 100}%`,
  top: `${Math.random() * 100}%`,
  animationDelay: `${Math.random() * 5}s`,
  animationDuration: `${15 + Math.random() * 20}s`,
  opacity: 0.05 + Math.random() * 0.1,
  transform: `scale(${0.5 + Math.random()})`,
});

// 创建弹幕项
const createDanmakuItem = (track: 'fast' | 'normal' | 'slow'): DanmakuItem => {
  const contents = props.mode === 'focus' ? focusContents : restContents;
  const content = contents[Math.floor(Math.random() * contents.length)];
  const id = `dm-${++itemIdCounter}-${Date.now()}`;

  // 根据轨道设置速度和样式
  const speedMap = { fast: 8 + Math.random() * 4, normal: 12 + Math.random() * 6, slow: 18 + Math.random() * 8 };
  const topMap = {
    fast: 15 + Math.random() * 25,
    normal: 45 + Math.random() * 25,
    slow: 75 + Math.random() * 15
  };
  const sizeMap = { fast: 'small', normal: 'normal', slow: Math.random() > 0.7 ? 'large' : 'normal' };

  return {
    id,
    text: content.text,
    icon: content.icon,
    type: content.type as any,
    size: sizeMap[track] as any,
    style: {
      animationDuration: `${speedMap[track]}s`,
      top: `${topMap[track]}%`,
    },
  };
};

// 添加弹幕到轨道
const addToTrack = (track: 'fast' | 'normal' | 'slow') => {
  const item = createDanmakuItem(track);
  const target = track === 'fast' ? fastTrackItems : track === 'normal' ? normalTrackItems : slowTrackItems;

  target.value.push(item);

  // 动画结束后移除
  const duration = parseFloat(item.style.animationDuration) * 1000;
  setTimeout(() => {
    const idx = target.value.findIndex(i => i.id === item.id);
    if (idx > -1) target.value.splice(idx, 1);
  }, duration);
};

// 更新横幅
const updateBanner = () => {
  const banners = props.mode === 'focus' ? focusBanners : restBanners;
  currentBanner.value = banners[Math.floor(Math.random() * banners.length)];
};

// 添加状态提示
const addStatusTip = (text: string, type: StatusTip['type'] = 'info') => {
  const id = `tip-${Date.now()}-${Math.random()}`;

  activeTips.value.push({ id, text, type });

  setTimeout(() => {
    const idx = activeTips.value.findIndex(t => t.id === id);
    if (idx > -1) activeTips.value.splice(idx, 1);
  }, 5000);
};

// 检查里程碑
const checkMilestones = () => {
  const currentProgress = props.progress * 100;
  const milestones = [25, 50, 75];

  milestones.forEach(m => {
    if (currentProgress >= m && !achievedMilestones.value.has(m)) {
      achievedMilestones.value.add(m);
      emit('milestone', m);

      // 添加里程碑提示
      addStatusTip(`🎉 已完成 ${m}%！`, 'milestone');

      // 添加特殊弹幕
      const specialItem: DanmakuItem = {
        id: `milestone-${Date.now()}`,
        text: `${m}% 里程碑达成！`,
        icon: '🏆',
        type: 'milestone',
        size: 'large',
        style: {
          animationDuration: '10s',
          top: '50%',
          color: '#FFD700',
        },
      };
      normalTrackItems.value.push(specialItem);
      setTimeout(() => {
        const idx = normalTrackItems.value.findIndex(i => i.id === specialItem.id);
        if (idx > -1) normalTrackItems.value.splice(idx, 1);
      }, 10000);
    }
  });
};

// 启动弹幕系统
const startDanmaku = () => {
  if (!props.enabled) return;

  // 立即显示一些弹幕
  setTimeout(() => addToTrack('fast'), 500);
  setTimeout(() => addToTrack('normal'), 1000);
  setTimeout(() => addToTrack('slow'), 1500);

  // 定期添加弹幕
  timers.push(setInterval(() => addToTrack('fast'), 3500));
  timers.push(setInterval(() => addToTrack('normal'), 5500));
  timers.push(setInterval(() => addToTrack('slow'), 8000));

  // 更新横幅
  updateBanner();
  timers.push(setInterval(updateBanner, 12000));

  // 定期状态提示
  timers.push(setInterval(() => {
    const tips = props.mode === 'focus'
        ? ['保持专注', '心流时间+1', '状态不错', '继续加油']
        : ['休息是为了更好的出发', '让大脑充充电', '放松身心', '恢复精力中'];
    addStatusTip(tips[Math.floor(Math.random() * tips.length)], 'info');
  }, 25000));

  // 检查里程碑
  timers.push(setInterval(checkMilestones, 1000));
};

// 停止弹幕
const stopDanmaku = () => {
  timers.forEach(t => clearInterval(t));
  timers = [];
  fastTrackItems.value = [];
  normalTrackItems.value = [];
  slowTrackItems.value = [];
  activeTips.value = [];
  currentBanner.value = null;
};

// 监听变化
watch(() => props.enabled, (enabled) => {
  if (enabled) startDanmaku();
  else stopDanmaku();
});

watch(() => props.mode, () => {
  stopDanmaku();
  achievedMilestones.value.clear();
  if (props.enabled) {
    setTimeout(startDanmaku, 300);
  }
});

// 监听进度
watch(() => props.progress, checkMilestones);

onMounted(() => {
  if (props.enabled) startDanmaku();
});

onUnmounted(() => {
  stopDanmaku();
});
</script>

<style scoped>
@import '@/styles/pomodoro/danmaku-layer.css';
</style>