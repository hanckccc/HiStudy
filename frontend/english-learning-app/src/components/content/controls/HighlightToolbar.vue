<!-- src/components/content/controls/HighlightToolbar.vue -->
<template>
  <div class="highlight-toolbar">
    <span class="toolbar-label">🖍️ 标记模式：</span>
    <div class="color-palette">
      <button
          v-for="color in colors"
          :key="color.value"
          class="color-option"
          :class="{ active: modelValue === color.value }"
          @click="$emit('update:modelValue', color.value)"
          :title="color.label"
      >
        <span class="color-dot" :style="{ background: color.color }"></span>
        <span class="color-label">{{ color.label }}</span>
      </button>
      <button
          class="color-option disable-btn"
          :class="{ active: modelValue === null }"
          @click="$emit('update:modelValue', null)"
      >
        <span class="color-dot" style="background: #ccc;"></span>
        <span class="color-label">关闭</span>
      </button>
    </div>
    <span v-if="modelValue" class="mode-hint">
      已启用：选中文字即可标记
    </span>
  </div>
</template>

<script setup lang="ts">
import type { HighlightColor } from '@/api/types';

defineProps<{
  modelValue: HighlightColor | null;
  stats: Record<string, number>;
}>();

defineEmits<{
  'update:modelValue': [value: HighlightColor | null];
}>();

const colors = [
  { value: 'yellow' as const, color: '#ffc107', label: '基础' },
  { value: 'green' as const, color: '#4caf50', label: '进阶' },
  { value: 'red' as const, color: '#f44336', label: '难点' },
  { value: 'blue' as const, color: '#2196f3', label: '自定义' },
];
</script>

<style scoped>
.highlight-toolbar {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 12px 20px;
  background: linear-gradient(135deg, #f5f7fa 0%, #e4e7ed 100%);
  border-bottom: 1px solid #dcdfe6;
  margin: -20px -20px 20px -20px;
  flex-wrap: wrap;
}

.toolbar-label {
  font-size: 14px;
  color: #606266;
  font-weight: 500;
}

.color-palette {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.color-option {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: 2px solid transparent;
  border-radius: 20px;
  background: white;
  cursor: pointer;
  transition: all 0.2s;
  font-size: 13px;
}

.color-option:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0,0,0,0.15);
}

.color-option.active {
  border-color: #409eff;
  box-shadow: 0 0 0 3px rgba(64, 158, 255, 0.2);
}

.color-dot {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid white;
  box-shadow: 0 0 0 1px rgba(0,0,0,0.1);
}

.mode-hint {
  font-size: 12px;
  color: #409eff;
  background: rgba(64, 158, 255, 0.1);
  padding: 6px 14px;
  border-radius: 12px;
}
</style>