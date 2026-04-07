<!-- src/components/pomodoro/CelebrationDanmaku.vue -->
<template>
  <div class="celebration-container" :class="{ 'fading': isFading }">
    <!-- 金色弹幕雨 -->
    <div class="rain-layer">
      <div
          v-for="item in rainItems"
          :key="item.id"
          class="rain-item"
          :class="item.type"
          :style="item.style"
      >
        {{ item.text }}
      </div>
    </div>

    <!-- 中心庆祝文字 -->
    <div class="center-text">
      <Transition name="scale-in">
        <div v-if="showCenter" class="center-content">
          <div class="center-glow"></div>
          <div class="center-emoji">🎉</div>
          <div class="center-title">专注完成</div>
          <div class="center-subtitle">太棒了！</div>
        </div>
      </Transition>
    </div>

    <!-- 飘落的彩带 -->
    <div class="confetti-layer">
      <div
          v-for="n in confettiCount"
          :key="`c-${n}`"
          class="confetti"
          :style="confettiStyle(n)"
      ></div>
    </div>

    <!-- 闪烁的星星 -->
    <div class="stars-layer">
      <div
          v-for="n in starCount"
          :key="`s-${n}`"
          class="star"
          :style="starStyle(n)"
      >✦</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';

const props = defineProps<{
  duration?: number;
}>();

const rainItems = ref<Array<{
  id: string;
  text: string;
  type: 'gold' | 'sparkle' | 'emoji';
  style: Record<string, string>;
}>>([]);

const showCenter = ref(false);
const isFading = ref(false);
const confettiCount = 30;
const starCount = 20;

let timers: ReturnType<typeof setTimeout>[] = [];
let itemIdCounter = 0;

const celebrationTexts = [
  '🎉 太棒了！',
  '✨ 专注完成！',
  '🔥 继续保持！',
  '💪 你很棒！',
  '🌟 效率MAX',
  '🏆 又一个番茄！',
  '⭐ 状态极佳！',
  '💎 专注达人',
  '🚀 势不可挡',
  '🎯 目标达成',
];

const emojis = ['🎉', '✨', '🔥', '💪', '🌟', '🏆', '⭐', '🎊', '🥳', '👏'];

const generateRain = () => {
  for (let i = 0; i < 5; i++) {
    setTimeout(() => {
      const isEmoji = Math.random() > 0.6;
      const id = `rain-${++itemIdCounter}-${Date.now()}`;

      const item = {
        id,
        text: isEmoji
            ? emojis[Math.floor(Math.random() * emojis.length)]
            : celebrationTexts[Math.floor(Math.random() * celebrationTexts.length)],
        type: isEmoji ? 'emoji' : Math.random() > 0.5 ? 'gold' : 'sparkle',
        style: {
          left: `${10 + Math.random() * 80}%`,
          top: `${10 + Math.random() * 60}%`,
          animationDelay: `${Math.random() * 0.5}s`,
          animationDuration: `${2 + Math.random() * 2}s`,
          fontSize: isEmoji ? `${30 + Math.random() * 20}px` : `${16 + Math.random() * 12}px`,
        },
      };

      rainItems.value.push(item);

      setTimeout(() => {
        const idx = rainItems.value.findIndex(r => r.id === item.id);
        if (idx > -1) rainItems.value.splice(idx, 1);
      }, 4000);
    }, i * 200);
  }
};

const confettiStyle = (n: number) => {
  const colors = ['#FFD700', '#FF6B6B', '#4ECDC4', '#45B7D1', '#96CEB4', '#FFEAA7'];
  return {
    left: `${Math.random() * 100}%`,
    backgroundColor: colors[Math.floor(Math.random() * colors.length)],
    animationDelay: `${Math.random() * 2}s`,
    animationDuration: `${3 + Math.random() * 2}s`,
    transform: `rotate(${Math.random() * 360}deg)`,
  };
};

const starStyle = (n: number) => ({
  left: `${Math.random() * 100}%`,
  top: `${Math.random() * 100}%`,
  animationDelay: `${Math.random() * 2}s`,
  fontSize: `${10 + Math.random() * 20}px`,
  opacity: 0.3 + Math.random() * 0.7,
});

onMounted(() => {
  generateRain();
  const rainInterval = setInterval(generateRain, 1500);
  timers.push(setTimeout(() => clearInterval(rainInterval), props.duration || 3000));

  timers.push(setTimeout(() => {
    showCenter.value = true;
  }, 300));

  timers.push(setTimeout(() => {
    isFading.value = true;
  }, (props.duration || 3000) - 500));
});

onUnmounted(() => {
  timers.forEach(t => clearTimeout(t));
});
</script>

<style scoped>
@import "@/styles/pomodoro/celebration-danmaku.css";
</style>