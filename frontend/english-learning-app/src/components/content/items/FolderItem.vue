<!-- src/components/content/items/FolderItem.vue -->
<template>
  <div class="folder-item">
    <span class="icon">{{ getIcon(node.nodeType) }}</span>
    <span class="name">{{ node.name }}</span>
    <span v-if="node.highlightsData?.length" class="badge">
      {{ node.highlightsData.length }} 重点
    </span>
  </div>
</template>

<script setup lang="ts">
import type { TreeNode } from '@/api/types';

defineProps<{
  node: TreeNode;
}>();

function getIcon(type: string) {
  const icons: Record<string, string> = {
    folder: '📁',
    template: '📋',
    note: '📝',
  };
  return icons[type] || '📄';
}
</script>

<style scoped>
.folder-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 24px;
  background: #f5f7fa;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
}

.folder-item:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0,0,0,0.1);
}

.folder-item .icon {
  font-size: 36px;
  margin-bottom: 8px;
}

.folder-item .name {
  font-size: 14px;
  color: #303133;
  text-align: center;
}

.folder-item .badge {
  margin-top: 4px;
  font-size: 11px;
  color: #909399;
  background: white;
  padding: 2px 8px;
  border-radius: 10px;
}
</style>