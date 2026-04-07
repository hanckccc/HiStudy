<!-- src/components/content/controls/ExportDropdown.vue -->
<template>
  <el-dropdown @command="$emit('export', $event)">
    <el-button size="small">
      <el-icon><Download /></el-icon>
      导出
    </el-button>
    <template #dropdown>
      <el-dropdown-menu>
        <el-dropdown-item command="markdown">Markdown (.md)</el-dropdown-item>
        <el-dropdown-item command="txt">文本 (.txt)</el-dropdown-item>
        <el-dropdown-item command="word">Word (.docx)</el-dropdown-item>
        <el-dropdown-item command="pdf">PDF (.pdf)</el-dropdown-item>
      </el-dropdown-menu>
    </template>
  </el-dropdown>
</template>

<script setup lang="ts">
import { Download } from '@element-plus/icons-vue';

defineEmits<{
  'export': [format: 'markdown' | 'txt' | 'word' | 'pdf'];
}>();
</script>