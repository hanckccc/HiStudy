<!-- PomodoroForm.vue - 优化对话框布局版本 -->
<template>
  <el-form
      ref="formRef"
      :model="form"
      :rules="rules"
      label-position="top"
      class="pomodoro-form-dialog"
  >
    <!-- 顶部标题区 - 简化 -->
    <div class="dialog-header">
      <div class="header-icon" :style="{ '--type-color': currentTypeColor }">
        <div class="icon-bg">
          <el-icon :size="24"><component :is="typeIcon" /></el-icon>
        </div>
      </div>
      <div class="header-text">
        <h3>{{ isEdit ? '编辑番茄钟' : '创建新番茄钟' }}</h3>
      </div>
    </div>

    <!-- 主内容区 - 改为单栏布局 -->
    <div class="dialog-body">
      <!-- 第一组：名称和类型 -->
      <div class="form-row">
        <el-form-item label="番茄钟名称" prop="name" class="flex-2">
          <el-input
              v-model="form.name"
              placeholder="给你的专注时光起个名字..."
              maxlength="20"
              show-word-limit
              size="large"
          >
            <template #prefix>
              <el-icon><EditPen /></el-icon>
            </template>
          </el-input>
        </el-form-item>

        <el-form-item label="专注类型" prop="type" class="flex-1">
          <div class="type-compact">
            <div
                v-for="opt in typeOptions"
                :key="opt.value"
                class="type-option"
                :class="{ active: form.type === opt.value }"
                :style="{ '--type-color': opt.color }"
                @click="form.type = opt.value"
                :title="opt.label"
            >
              <el-icon :size="18" :color="form.type === opt.value ? opt.color : '#909399'">
                <component :is="opt.icon" />
              </el-icon>
            </div>
          </div>
        </el-form-item>
      </div>

      <!-- 第二组：时间设置 - 水平排列 -->
      <div class="form-row time-row">
        <div class="time-block focus-block">
          <div class="block-header">
            <div class="block-icon" :style="{ background: currentTypeColor }">
              <el-icon :size="16" color="white"><Timer /></el-icon>
            </div>
            <span>专注时长</span>
          </div>
          <div class="time-value" :style="{ color: currentTypeColor }">
            {{ form.duration }}<small>分钟</small>
          </div>
          <el-slider
              v-model="form.duration"
              :min="5"
              :max="60"
              :step="5"
              :show-tooltip="false"
              :style="{ '--el-slider-main-bg-color': currentTypeColor }"
          />
          <div class="time-presets">
            <button
                v-for="preset in [15, 25, 45, 60]"
                :key="preset"
                type="button"
                class="preset-tag"
                :class="{ active: form.duration === preset }"
                @click="form.duration = preset"
            >
              {{ preset }}
            </button>
          </div>
        </div>

        <div class="time-block break-block">
          <div class="block-header">
            <div class="block-icon" style="background: #10b981;">
              <el-icon :size="16" color="white"><Coffee /></el-icon>
            </div>
            <span>休息时长</span>
          </div>
          <div class="time-value" style="color: #10b981;">
            {{ form.breakDuration }}<small>分钟</small>
          </div>
          <el-slider
              v-model="form.breakDuration"
              :min="1"
              :max="15"
              :step="1"
              :show-tooltip="false"
              style="--el-slider-main-bg-color: #10b981"
          />
          <div class="time-presets">
            <button
                v-for="preset in [5, 10, 15]"
                :key="preset"
                type="button"
                class="preset-tag"
                :class="{ active: form.breakDuration === preset }"
                @click="form.breakDuration = preset"
            >
              {{ preset }}
            </button>
          </div>
        </div>
      </div>

      <!-- 第三组：音乐设置 -->
      <div class="music-section">
        <div class="section-label">背景音乐</div>
        <div class="music-toggle">
          <div
              class="toggle-option"
              :class="{ active: form.useDefaultMusic }"
              @click="form.useDefaultMusic = true"
          >
            <div class="option-icon">
              <div class="mini-waves" :class="{ animate: form.useDefaultMusic }">
                <span v-for="n in 3" :key="n"></span>
              </div>
            </div>
            <div class="option-info">
              <span class="option-title">推荐音乐</span>
              <span class="option-desc">{{ typeLabel }}场景</span>
            </div>
          </div>

          <div
              class="toggle-option"
              :class="{ active: !form.useDefaultMusic }"
              @click="form.useDefaultMusic = false"
          >
            <div class="option-icon">
              <el-icon :size="20"><Upload /></el-icon>
            </div>
            <div class="option-info">
              <span class="option-title">自定义</span>
              <span class="option-desc">上传文件</span>
            </div>
          </div>
        </div>

        <!-- 推荐音乐预览 -->
        <Transition name="fade-height">
          <div v-if="form.useDefaultMusic && form.type !== 'other'" class="music-preview-compact">
            <div class="preview-row">
              <div class="preview-badge" :style="{ background: `${currentTypeColor}15`, color: currentTypeColor }">
                <el-icon :size="16"><component :is="typeIcon" /></el-icon>
              </div>
              <div class="preview-name">{{ defaultMusicName }}</div>
              <AudioPlayer :src="defaultMusicUrl" mini />
            </div>
          </div>
        </Transition>

        <!-- 自定义上传 -->
        <Transition name="fade-height">
          <div v-if="!form.useDefaultMusic" class="upload-compact">
            <div
                class="upload-area"
                :class="{ 'has-file': form.musicUrl }"
                @dragover.prevent
                @drop.prevent="handleDrop"
                @click="!form.musicUrl && fileInput?.click()"
            >
              <input
                  type="file"
                  ref="fileInput"
                  accept="audio/*"
                  style="display: none"
                  @change="handleFileSelect"
              >

              <template v-if="!form.musicUrl">
                <el-icon :size="24" color="#409EFF"><Upload /></el-icon>
                <span>点击或拖拽上传音频</span>
              </template>

              <template v-else>
                <el-icon :size="20" color="#10b981"><DocumentChecked /></el-icon>
                <span class="file-name">{{ uploadedFileName }}</span>
                <button class="btn-remove" @click.stop="clearMusic">
                  <el-icon :size="14"><Close /></el-icon>
                </button>
              </template>
            </div>
          </div>
        </Transition>
      </div>
    </div>

    <!-- 底部操作 -->
    <div class="dialog-footer">
      <button class="btn-text" @click.prevent="$emit('cancel')">
        取消
      </button>
      <button
          class="btn-primary"
          :style="{
            background: `linear-gradient(135deg, ${currentTypeColor} 0%, ${currentTypeColor}dd 100%)`,
            boxShadow: `0 4px 15px ${currentTypeColor}40`
          }"
          @click.prevent="handleSubmit"
          :disabled="submitting"
      >
        <span v-if="submitting" class="btn-spinner"></span>
        <span v-else>{{ isEdit ? '保存' : '创建' }}</span>
      </button>
    </div>
  </el-form>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import {
  Upload, DocumentChecked, Close, EditPen, Timer, Coffee,
  Reading, Basketball, Moon, MoreFilled, Mute, Headset,
  Delete, TrendCharts, FullScreen, VideoPlay, Scissor
} from '@element-plus/icons-vue';
import { ElMessage } from 'element-plus';
import type { FormInstance, FormRules } from 'element-plus';
import type { PomodoroConfig, PomodoroType, CreatePomodoroRequest } from '@/api/types';
import { POMODORO_TYPE_OPTIONS, DEFAULT_MUSIC_CONFIG, DEFAULT_POMODORO_DURATION, DEFAULT_BREAK_DURATION } from '@/constants/musicConfig';
import AudioPlayer from '@/components/audio/AudioPlayer.vue';

const props = defineProps<{
  planId: number;
  initialData?: PomodoroConfig | null;
  isEdit?: boolean;
}>();

const emit = defineEmits<{
  submit: [data: CreatePomodoroRequest];
  cancel: [];
}>();

const formRef = ref<FormInstance>();
const submitting = ref(false);
const uploadedFileName = ref('');
const fileInput = ref<HTMLInputElement>();

const form = ref({
  name: '',
  type: 'study' as PomodoroType,
  duration: DEFAULT_POMODORO_DURATION,
  breakDuration: DEFAULT_BREAK_DURATION,
  useDefaultMusic: true,
  musicUrl: '',
});

watch(() => props.initialData, (data) => {
  if (data) {
    form.value = {
      name: data.name,
      type: data.type,
      duration: data.duration,
      breakDuration: data.break_duration,
      useDefaultMusic: data.use_default_music,
      musicUrl: data.music_url || '',
    };
    uploadedFileName.value = data.music_url ? data.music_url.split('/').pop() || '自定义音频' : '';
  } else {
    resetForm();
  }
}, { immediate: true });

const typeOptions = POMODORO_TYPE_OPTIONS;
const currentTypeOption = computed(() => typeOptions.find(opt => opt.value === form.value.type));
const currentTypeColor = computed(() => currentTypeOption.value?.color || '#409EFF');
const typeLabel = computed(() => currentTypeOption.value?.label || '学习');

const iconMap: Record<string, any> = {
  Reading, Basketball, Moon, MoreFilled,
  Timer, Coffee, Headset, Mute,
  TrendCharts, Delete, FullScreen, VideoPlay, Scissor
};

const typeIcon = computed(() => {
  const iconName = currentTypeOption.value?.icon || 'Timer';
  return iconMap[iconName] || Timer;
});

const defaultMusicName = computed(() => DEFAULT_MUSIC_CONFIG[form.value.type]?.name || '专注音乐');
const defaultMusicUrl = computed(() => DEFAULT_MUSIC_CONFIG[form.value.type]?.url || '');

const rules: FormRules = {
  name: [
    { required: true, message: '请输入番茄钟名称', trigger: 'blur' },
    { min: 2, max: 20, message: '长度在 2 到 20 个字符', trigger: 'blur' },
  ],
  type: [{ required: true, message: '请选择类型', trigger: 'change' }],
  duration: [{ required: true, message: '请设置专注时长', trigger: 'change' }],
};

const handleFileSelect = (e: Event) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (file) processFile(file);
};

const handleDrop = (e: DragEvent) => {
  const file = e.dataTransfer?.files[0];
  if (file) processFile(file);
};

const processFile = (file: File) => {
  if (!file.type.startsWith('audio/')) {
    ElMessage.error('请上传音频文件');
    return;
  }
  if (file.size / 1024 / 1024 > 10) {
    ElMessage.error('文件大小不能超过 10MB');
    return;
  }
  const url = URL.createObjectURL(file);
  form.value.musicUrl = url;
  uploadedFileName.value = file.name;
  ElMessage.success('音频文件已选择');
};

const clearMusic = () => {
  form.value.musicUrl = '';
  uploadedFileName.value = '';
};

const resetForm = () => {
  form.value = {
    name: '',
    type: 'study',
    duration: DEFAULT_POMODORO_DURATION,
    breakDuration: DEFAULT_BREAK_DURATION,
    useDefaultMusic: true,
    musicUrl: '',
  };
  uploadedFileName.value = '';
};

const handleSubmit = async () => {
  if (!formRef.value) return;
  await formRef.value.validate((valid) => {
    if (valid) {
      submitting.value = true;
      const data: CreatePomodoroRequest = {
        name: form.value.name,
        type: form.value.type,
        duration: form.value.duration,
        breakDuration: form.value.breakDuration,
        useDefaultMusic: form.value.useDefaultMusic,
        musicUrl: form.value.useDefaultMusic ? undefined : form.value.musicUrl,
        planId: props.planId,
      };
      setTimeout(() => {
        submitting.value = false;
        emit('submit', data);
      }, 500);
    }
  });
};
</script>

<style scoped>
@import '@/styles/pomodoro/pomodoro-form.css';
</style>