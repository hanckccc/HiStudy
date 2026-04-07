<!-- src/components/content/panels/HighlightStatsPanel.vue -->
<template>
  <div v-if="hasHighlights" class="highlights-summary">
    <h4>🎯 重难点统计</h4>
    <div class="stats-row">
      <el-tag type="warning">基础 {{ stats.yellow }} 个</el-tag>
      <el-tag type="success">进阶 {{ stats.green }} 个</el-tag>
      <el-tag type="danger">难点 {{ stats.red }} 个</el-tag>
      <el-tag type="info">自定义 {{ stats.blue }} 个</el-tag>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
  stats: Record<string, number>;
}>();

const hasHighlights = computed(() => {
  return Object.values(props.stats).some(count => count > 0);
});
</script>

<style scoped>
.highlights-summary {
  margin-top: 24px;
  padding: 16px;
  background: #f5f7fa;
  border-radius: 8px;
}

.highlights-summary h4 {
  margin: 0 0 12px 0;
  color: #303133;
}

.stats-row {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}
</style>