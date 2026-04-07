<!-- src/components/audio/AudioPlayer.vue -->
<template>
  <div class="audio-player" :class="{ 'is-playing': isPlaying }">
    <!-- 隐藏的原生音频元素 -->
    <audio
        ref="audioRef"
        :src="currentSrc"
        preload="auto"
        loop
        @canplay="onCanPlay"
        @error="onError"
        @ended="onEnded"
    />

    <!-- 播放控制 -->
    <div class="player-controls">
      <el-button
          :type="isPlaying ? 'primary' : 'default'"
          :circle="true"
          size="small"
          @click="togglePlay"
      >
        <el-icon :size="16">
          <VideoPause v-if="isPlaying" />
          <VideoPlay v-else />
        </el-icon>
      </el-button>

      <!-- 音量控制 -->
      <el-dropdown trigger="hover" placement="top">
        <el-button link size="small">
          <el-icon :size="16">
            <Bell v-if="volume > 0" />
            <Mute v-else />
          </el-icon>
        </el-button>
        <template #dropdown>
          <div class="volume-slider">
            <el-slider
                v-model="volume"
                vertical
                height="100px"
                :max="100"
                :min="0"
                @change="onVolumeChange"
            />
          </div>
        </template>
      </el-dropdown>
    </div>

    <!-- 进度显示（可选） -->
    <div v-if="showProgress" class="progress-bar">
      <el-progress
          :percentage="progress"
          :show-text="false"
          :stroke-width="4"
          :color="progressColor"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onUnmounted } from 'vue';
import { VideoPlay, VideoPause, Bell, Mute } from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';

const props = withDefaults(defineProps<{
  src: string;
  autoplay?: boolean;
  showProgress?: boolean;
  progressColor?: string;
  volume?: number;  // 新增
}>(), {
  autoplay: false,
  showProgress: false,
  progressColor: '#409EFF',
  volume: 80,  // 默认80
});

const emit = defineEmits<{
  play: [];
  pause: [];
  ended: [];
  error: [error: Error];
}>();

const audioRef = ref<HTMLAudioElement | null>(null);
const isPlaying = ref(false);
const isReady = ref(false);
const volume = ref(props.volume);
const progress = ref(0);
const currentTime = ref(0);
const duration = ref(0);

const currentSrc = computed(() => props.src);

// 监听音频源变化
watch(() => props.src, (newSrc) => {
  if (newSrc && audioRef.value) {
    audioRef.value.load();
    isReady.value = false;
    progress.value = 0;
    currentTime.value = 0;
  }
}, { immediate: true });

// 监听自动播放
watch(() => props.autoplay, (auto) => {
  if (auto && isReady.value && !isPlaying.value) {
    play();
  }
});

// 监听props.volume变化
watch(() => props.volume, (newVol) => {
  volume.value = newVol;
  if (audioRef.value) {
    audioRef.value.volume = newVol / 100;
  }
});

// 播放控制
const play = async () => {
  if (!audioRef.value || !props.src) return;

  try {
    await audioRef.value.play();
    isPlaying.value = true;
    emit('play');
    startProgressUpdate();
  } catch (error) {
    ElMessage.error('音频播放失败');
    emit('error', error as Error);
  }
};

const pause = () => {
  if (!audioRef.value) return;

  audioRef.value.pause();
  isPlaying.value = false;
  emit('pause');
  stopProgressUpdate();
};

const togglePlay = () => {
  if (isPlaying.value) {
    pause();
  } else {
    play();
  }
};

// 音量控制
const onVolumeChange = (val: number) => {
  if (audioRef.value) {
    audioRef.value.volume = val / 100;
  }
};

// 进度更新
let progressTimer: ReturnType<typeof setInterval> | null = null;

const startProgressUpdate = () => {
  progressTimer = setInterval(() => {
    if (audioRef.value) {
      currentTime.value = audioRef.value.currentTime;
      duration.value = audioRef.value.duration || 0;
      progress.value = duration.value ? (currentTime.value / duration.value) * 100 : 0;
    }
  }, 1000);
};

const stopProgressUpdate = () => {
  if (progressTimer) {
    clearInterval(progressTimer);
    progressTimer = null;
  }
};

// 事件处理
const onCanPlay = () => {
  isReady.value = true;
  if (audioRef.value) {
    audioRef.value.volume = volume.value / 100;
  }
  if (props.autoplay) {
    play();
  }
};

const onError = () => {
  isReady.value = false;
  ElMessage.error('音频加载失败');
  emit('error', new Error('Audio load failed'));
};

const onEnded = () => {
  isPlaying.value = false;
  progress.value = 0;
  stopProgressUpdate();
  emit('ended');
};

// 清理
onUnmounted(() => {
  stopProgressUpdate();
  if (audioRef.value) {
    audioRef.value.pause();
    audioRef.value.src = '';
  }
});

// 暴露方法
defineExpose({
  play,
  pause,
  togglePlay,
  setVolume: (v: number) => {
    volume.value = v;
    onVolumeChange(v);
  },
});
</script>

<style scoped>
.audio-player {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 8px;
  border-radius: 20px;
  background: var(--el-fill-color-light);
  transition: all 0.3s;
}

.audio-player.is-playing {
  background: var(--el-color-primary-light-9);
}

.player-controls {
  display: flex;
  align-items: center;
  gap: 4px;
}

.volume-slider {
  padding: 10px;
  background: white;
  border-radius: 8px;
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
}

.progress-bar {
  width: 60px;
}
</style>