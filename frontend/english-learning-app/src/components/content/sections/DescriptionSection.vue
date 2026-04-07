<!-- src/components/content/sections/DescriptionSection.vue -->
<template>
  <div class="description-section">
    <h4>计划描述</h4>
    <p>{{ content }}</p>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  content: string;
}>();
</script>

<style scoped>
.description-section {
  margin-top: 20px;
  padding: 16px;
  background: #f5f7fa;
  border-radius: 8px;
}

.description-section h4 {
  margin: 0 0 8px 0;
  color: #606266;
}

.description-section p {
  margin: 0;
  color: #303133;
  line-height: 1.6;
}
</style>