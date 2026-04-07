<!-- src/components/content/controls/ViewModeToggle.vue -->
<template>
  <el-radio-group
      :model-value="modelValue"
      @update:model-value="$emit('update:modelValue', $event)"
      size="small"
  >
    <el-radio-button label="edit">编辑</el-radio-button>
    <el-radio-button label="read">阅读</el-radio-button>
    <el-radio-button label="cloze">🔒 挖空</el-radio-button>
  </el-radio-group>
</template>

<script setup lang="ts">
defineProps<{
  modelValue: 'edit' | 'read' | 'cloze';
}>();

defineEmits<{
  'update:modelValue': [value: 'edit' | 'read' | 'cloze'];
}>();
</script>