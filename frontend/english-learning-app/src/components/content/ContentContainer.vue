<template>
  <main class="content-area">
    <PlanViewer
        v-if="node?.nodeType === 'template'"
        :node="node"
        @update:node="$emit('update:node', $event)"
        @delete="$emit('delete')"
        @start-timer="$emit('start-timer')"
        @edit-template="$emit('edit-template')"
    />

    <NoteViewer
        v-else-if="node?.nodeType === 'note'"
        ref="noteViewerRef"
        :node="node"
        @update:node="$emit('update:node', $event)"
        @delete="$emit('delete')"
        @highlight-created="onHighlightCreated"
    />

    <FolderViewer
        v-else-if="node?.nodeType === 'folder'"
        :node="node"
        @select="$emit('select', $event)"
        @delete="$emit('delete')"
    />

    <EmptyState v-else />
  </main>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import type { TreeNode } from '@/api/types';
import PlanViewer from './viewers/PlanViewer.vue';
import NoteViewer from './viewers/NoteViewer.vue';
import FolderViewer from './viewers/FolderViewer.vue';
import EmptyState from './EmptyState.vue';

defineProps<{
  node: TreeNode | null;
}>();

defineEmits<{
  'start-timer': [];
  'edit-template': [];
  'delete': [];
  'select': [node: TreeNode];
  'update:node': [node: TreeNode];
}>();

// ==================== 新增：引用 NoteViewer 实例 ====================
const noteViewerRef = ref<InstanceType<typeof NoteViewer> | null>(null);

/**
 * 高亮创建时的处理
 */
function onHighlightCreated() {
  // 可选：立即刷新或等待用户操作
}

/**
 * 刷新 NoteViewer 的高亮显示
 * 由 TreeSpace 调用，在删除高亮后同步更新
 */
function refreshNoteHighlights() {
  console.log('[ContentContainer] 刷新 NoteViewer 高亮');
  noteViewerRef.value?.refreshHighlights();
}

// ==================== 新增：暴露方法给父组件 ====================
defineExpose({
  refreshNoteHighlights
});
</script>

<style scoped>
.content-area {
  flex: 1;
  overflow: auto;
  padding: 20px;
}
</style>