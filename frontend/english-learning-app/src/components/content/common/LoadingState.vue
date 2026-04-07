<!-- src/components/content/common/LoadingState.vue -->
<template>
  <div class="loading-state">
    <el-icon class="is-loading"><Loading /></el-icon>
    {{ message }}
  </div>
</template>

<script setup lang="ts">
import { Loading } from '@element-plus/icons-vue';

defineProps<{
  message: string;
}>();
</script>

<style scoped>
.loading-state {
  padding: 20px;
  text-align: center;
  color: #909399;
}

.loading-state .el-icon {
  margin-right: 8px;
}
</style>