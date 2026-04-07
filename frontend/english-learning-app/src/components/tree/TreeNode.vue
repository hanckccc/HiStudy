<!-- src/components/tree/TreeNode.vue -->
<template>
  <div class="tree-node" :class="{ collapsed: collapsed }">
    <div
        class="node-content"
        :class="{ active: node.id === activeId, collapsed: collapsed }"
        @click="$emit('select', node)"
        :title="collapsed ? node.name : ''"
    >
      <!-- 展开/折叠图标 -->
      <span
          v-if="node.children && node.children.length > 0"
          class="toggle-icon"
          :class="{ collapsed: node.collapsed }"
          @click.stop="$emit('toggle', node)"
      >
        <el-icon><ArrowRight /></el-icon>
      </span>
      <span v-else class="toggle-placeholder"></span>

      <!-- 节点图标 -->
      <span class="node-icon" :class="node.nodeType">{{ getIcon(node.nodeType) }}</span>

      <!-- 节点名称 -->
      <span v-if="!collapsed" class="node-name">{{ node.name }}</span>

      <!-- 高亮数量徽章 -->
      <span v-if="!collapsed && node.highlightCount" class="highlight-badge">
        {{ node.highlightCount }}
      </span>

      <!-- 折叠状态下的简化徽章 -->
      <span v-if="collapsed && node.highlightCount" class="highlight-dot"></span>
    </div>

    <!-- 子节点 -->
    <div
        v-if="node.children && node.children.length > 0 && !node.collapsed && !collapsed"
        class="node-children"
    >
      <TreeNode
          v-for="child in node.children"
          :key="child.id"
          :node="child"
          :active-id="activeId"
          :collapsed="collapsed"
          @select="$emit('select', $event)"
          @toggle="$emit('toggle', $event)"
      />
    </div>

    <!-- 折叠状态下的 Tooltip 提示 -->
    <el-tooltip
        v-if="collapsed && node.children && node.children.length > 0"
        :content="getChildrenTooltip(node)"
        placement="right"
        :show-after="500"
    >
      <div class="children-hint">
        <span class="hint-dot"></span>
      </div>
    </el-tooltip>
  </div>
</template>

<script setup lang="ts">
import { ArrowRight } from '@element-plus/icons-vue'
import type { TreeNode as TreeNodeType } from '@/stores/treeStore'

defineProps<{
  node: TreeNodeType
  activeId: string | number
  collapsed?: boolean
}>()

defineEmits<{
  'select': [node: TreeNodeType]
  'toggle': [node: TreeNodeType]
}>()

function getIcon(type: string) {
  const icons: Record<string, string> = {
    folder: '📁',
    template: '📋',
    note: '📝'
  }
  return icons[type] || '📄'
}

function getChildrenTooltip(node: TreeNodeType): string {
  const count = node.children?.length || 0
  return `${node.name} (${count} 个子项)`
}
</script>

<style scoped>
.tree-node {
  user-select: none;
  position: relative;
}

.tree-node.collapsed {
  margin: 4px 0;
}

/* 节点内容 */
.node-content {
  display: flex;
  align-items: center;
  padding: 8px 10px;
  margin: 2px 0;
  cursor: pointer;
  border-radius: 8px;
  transition: all 0.25s cubic-bezier(0.4, 0, 0.2, 1);
  position: relative;
  overflow: hidden;
}

.node-content::before {
  content: '';
  position: absolute;
  left: 0;
  top: 50%;
  transform: translateY(-50%);
  width: 3px;
  height: 0;
  background: linear-gradient(180deg, #667eea 0%, #764ba2 100%);
  border-radius: 0 2px 2px 0;
  transition: height 0.3s ease;
}

.node-content:hover {
  background: rgba(102, 126, 234, 0.08);
  transform: translateX(4px);
}

.node-content.active {
  background: linear-gradient(135deg, rgba(102, 126, 234, 0.15) 0%, rgba(118, 75, 162, 0.1) 100%);
  color: #5b21b6;
  font-weight: 600;
}

.node-content.active::before {
  height: 60%;
}

/* 折叠状态下的节点 */
.node-content.collapsed {
  padding: 10px;
  justify-content: center;
  margin: 2px 0;
}

.node-content.collapsed:hover {
  transform: scale(1.1);
  background: rgba(102, 126, 234, 0.12);
}

.node-content.collapsed.active {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
}

/* 展开/折叠图标 */
.toggle-icon {
  width: 18px;
  height: 18px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  margin-right: 4px;
  border-radius: 4px;
  color: #94a3b8;
  flex-shrink: 0;
}

.toggle-icon:hover {
  background: rgba(148, 163, 184, 0.2);
  color: #64748b;
}

.toggle-icon.collapsed {
  transform: rotate(0deg);
}

.toggle-icon:not(.collapsed) {
  transform: rotate(90deg);
}

.toggle-placeholder {
  width: 18px;
  margin-right: 4px;
  flex-shrink: 0;
}

/* 节点图标 */
.node-icon {
  margin-right: 8px;
  font-size: 16px;
  filter: drop-shadow(0 2px 2px rgba(0,0,0,0.05));
  transition: transform 0.2s;
  flex-shrink: 0;
}

.node-content:hover .node-icon {
  transform: scale(1.1);
}

.node-icon.folder {
  filter: drop-shadow(0 2px 4px rgba(251, 191, 36, 0.3));
}

.node-icon.note {
  filter: drop-shadow(0 2px 4px rgba(96, 165, 250, 0.3));
}

.node-icon.template {
  filter: drop-shadow(0 2px 4px rgba(167, 139, 250, 0.3));
}

/* 折叠状态下的图标 */
.node-content.collapsed .node-icon {
  margin: 0;
  font-size: 22px;
  filter: drop-shadow(0 4px 6px rgba(0,0,0,0.1));
}

.node-content.collapsed.active .node-icon {
  filter: drop-shadow(0 4px 8px rgba(0,0,0,0.2));
}

/* 节点名称 */
.node-name {
  flex: 1;
  font-size: 13px;
  color: #475569;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  transition: color 0.2s;
  line-height: 1.4;
}

.node-content:hover .node-name {
  color: #334155;
}

.node-content.active .node-name {
  color: #5b21b6;
}

/* 高亮徽章 */
.highlight-badge {
  background: linear-gradient(135deg, #f87171 0%, #ef4444 100%);
  color: white;
  font-size: 10px;
  padding: 2px 6px;
  border-radius: 10px;
  min-width: 18px;
  text-align: center;
  font-weight: 600;
  box-shadow: 0 2px 4px rgba(239, 68, 68, 0.2);
  flex-shrink: 0;
  margin-left: 4px;
}

/* 折叠状态下的高亮提示点 */
.highlight-dot {
  position: absolute;
  top: 6px;
  right: 6px;
  width: 8px;
  height: 8px;
  background: linear-gradient(135deg, #f87171 0%, #ef4444 100%);
  border-radius: 50%;
  box-shadow: 0 2px 4px rgba(239, 68, 68, 0.3);
  animation: pulse 2s infinite;
}

@keyframes pulse {
  0%, 100% { transform: scale(1); opacity: 1; }
  50% { transform: scale(1.2); opacity: 0.8; }
}

/* 子节点容器 */
.node-children {
  padding-left: 14px;
  position: relative;
  margin-left: 4px;
}

.node-children::before {
  content: '';
  position: absolute;
  left: 6px;
  top: 0;
  bottom: 12px;
  width: 1px;
  background: linear-gradient(180deg, #e2e8f0 0%, transparent 100%);
}

/* 折叠状态下的子节点提示 */
.children-hint {
  position: absolute;
  bottom: 2px;
  right: 2px;
}

.hint-dot {
  display: block;
  width: 6px;
  height: 6px;
  background: #94a3b8;
  border-radius: 50%;
}

/* 递归组件的样式调整 */
:deep(.tree-node) {
  margin: 1px 0;
}
</style>