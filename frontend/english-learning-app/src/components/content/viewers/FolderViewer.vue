<template>
  <div class="folder-viewer">
    <div class="content-card">
      <div class="viewer-header">
        <h3>📁 {{ node.name }}</h3>
        <el-button type="danger" link @click="$emit('delete')">删除</el-button>
      </div>

      <div class="folder-grid">
        <FolderItem
            v-for="child in node.children"
            :key="child.id"
            :node="child"
            @click="$emit('select', child)"
        />

        <EmptyFolder v-if="!node.children?.length" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { TreeNode } from '@/api/types';
import FolderItem from '@/components/content/items/FolderItem.vue';
import EmptyFolder from '@/components/empty/EmptyFolder.vue';

defineProps<{
  node: TreeNode;
}>();

defineEmits<{
  'select': [node: TreeNode];
  'delete': [];
}>();
</script>

<style scoped>
.folder-viewer {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.content-card {
  background: white;
  border-radius: 12px;
  padding: 24px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.1);
  min-height: 400px;
}

.viewer-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
  padding-bottom: 16px;
  border-bottom: 1px solid #ebeef5;
}

.viewer-header h3 {
  margin: 0;
  color: #303133;
  font-size: 18px;
}

.folder-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 16px;
}
</style>