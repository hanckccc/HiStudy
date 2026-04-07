<!-- src/components/content/EmptyState.vue -->
<template>
  <div class="empty-state">
    <el-empty description="从左侧选择节点开始学习">
      <template #image>
        <el-icon :size="60" color="#909399"><Document /></el-icon>
      </template>
    </el-empty>
  </div>
</template>

<script setup lang="ts">
import { Document } from '@element-plus/icons-vue';
</script>

<style scoped>
.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  min-height: 400px;
}
</style>