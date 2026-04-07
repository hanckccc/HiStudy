<!-- src/components/tree/TreeSidebar.vue -->
<template>
  <aside class="sidebar" :class="{ collapsed: isCollapsed }">
    <!-- 收缩按钮 -->
    <button
        class="collapse-btn"
        @click="toggleCollapse"
        :title="isCollapsed ? '展开' : '收起'"
    >
      <el-icon>
        <ArrowLeft v-if="!isCollapsed" />
        <ArrowRight v-else />
      </el-icon>
    </button>

    <!-- 头部区域 -->
    <div class="sidebar-header">
      <div class="header-bg"></div>
      <div class="header-content">
        <div class="logo-wrapper">
          <span class="logo-icon">🌳</span>
          <transition name="slide-fade">
            <div v-show="!isCollapsed" class="logo-text">
              <h2>知识树</h2>
              <p>学习积累站</p>
            </div>
          </transition>
        </div>
      </div>
    </div>

    <!-- 操作按钮区 - 重新设计 -->
    <div class="sidebar-actions">
      <el-dropdown @command="$emit('add-command', $event)" trigger="click" placement="right-start">
        <button class="action-btn primary" :class="{ collapsed: isCollapsed }">
          <div class="btn-content">
            <span class="btn-icon">+</span>
            <transition name="fade">
              <span v-show="!isCollapsed" class="btn-text">新建</span>
            </transition>
          </div>
          <el-icon v-show="!isCollapsed" class="btn-arrow"><ArrowDown /></el-icon>
        </button>
        <template #dropdown>
          <el-dropdown-menu class="custom-dropdown">
            <el-dropdown-item command="folder">
              <span class="item-icon">📁</span>
              <span>文件夹</span>
            </el-dropdown-item>
            <el-dropdown-item command="template">
              <span class="item-icon">📋</span>
              <span>学习计划</span>
            </el-dropdown-item>
            <el-dropdown-item command="note">
              <span class="item-icon">📝</span>
              <span>普通笔记</span>
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
    </div>

    <!-- 树形容器 -->
    <div class="tree-container" v-loading="loading">
      <div v-if="nodes.length === 0 && !loading" class="empty-state">
        <div class="empty-icon">📂</div>
        <transition name="fade">
          <p v-show="!isCollapsed">点击上方"新建"开始</p>
        </transition>
      </div>

      <div v-else class="tree-list" :class="{ collapsed: isCollapsed }">
        <TreeNode
            v-for="node in nodes"
            :key="node.id"
            :node="node"
            :active-id="activeId"
            :collapsed="isCollapsed"
            @select="$emit('select', $event)"
            @toggle="$emit('toggle', $event)"
        />
      </div>
    </div>

    <!-- 底部信息 -->
    <div class="sidebar-footer">
      <div class="footer-content" :class="{ collapsed: isCollapsed }">
        <el-icon><Monitor /></el-icon>
        <transition name="fade">
          <span v-show="!isCollapsed">{{ isTauriEnv ? '桌面模式' : '网页模式' }}</span>
        </transition>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { ArrowLeft, ArrowRight, ArrowDown, Monitor } from '@element-plus/icons-vue';
import TreeNode from '@/components/tree/TreeNode.vue';
import type { TreeNode as TreeNodeType } from '@/stores/treeStore';
import { useSettingsStore } from '@/stores/settingsStore';

defineProps<{
  nodes: TreeNodeType[];
  activeId: string | number;
  loading: boolean;
}>();

defineEmits<{
  'select': [node: TreeNodeType];
  'toggle': [node: TreeNodeType];
  'add-command': [command: string];
}>();

const settingsStore = useSettingsStore();
const isCollapsed = ref(false);
const isTauriEnv = ref(false);

onMounted(() => {
  isTauriEnv.value = !!(window as any).__TAURI__;
  isCollapsed.value = settingsStore.sidebarCollapsed;
});

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value;
  settingsStore.setSidebarCollapsed(isCollapsed.value);
}
</script>

<style scoped>
/* ========== 基础布局 ========== */
.sidebar {
  --sidebar-width: 260px;
  --sidebar-collapsed-width: 68px;
  --primary-gradient: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  --glass-bg: rgba(255, 255, 255, 0.85);

  position: relative;
  width: var(--sidebar-width);
  min-width: var(--sidebar-width);
  height: 100%;
  background: linear-gradient(180deg, #f8fafc 0%, #f1f5f9 100%);
  backdrop-filter: blur(20px);
  border-right: 1px solid rgba(226, 232, 240, 0.8);
  display: flex;
  flex-direction: column;
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  box-shadow:
      4px 0 24px rgba(0, 0, 0, 0.04),
      inset -1px 0 0 rgba(255, 255, 255, 0.6);
  overflow: hidden;
}

.sidebar.collapsed {
  width: var(--sidebar-collapsed-width);
  min-width: var(--sidebar-collapsed-width);
}

/* ========== 收缩按钮 ========== */
.collapse-btn {
  position: absolute;
  right: -12px;
  top: 50%;
  transform: translateY(-50%);
  width: 24px;
  height: 48px;
  background: white;
  border: 1px solid #e2e8f0;
  border-radius: 0 12px 12px 0;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  z-index: 100;
  box-shadow: 2px 0 8px rgba(0, 0, 0, 0.08);
  transition: all 0.3s ease;
  color: #64748b;
}

.collapse-btn:hover {
  background: #667eea;
  border-color: #667eea;
  color: white;
  transform: translateY(-50%) scale(1.05);
  box-shadow: 4px 0 16px rgba(102, 126, 234, 0.3);
}

/* ========== 头部区域 ========== */
.sidebar-header {
  position: relative;
  padding: 20px;
  overflow: hidden;
  flex-shrink: 0;
}

.header-bg {
  position: absolute;
  inset: 0;
  background: var(--primary-gradient);
  opacity: 0.95;
  clip-path: polygon(0 0, 100% 0, 100% 85%, 0 100%);
}

.header-content {
  position: relative;
  z-index: 1;
}

.logo-wrapper {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo-icon {
  font-size: 32px;
  filter: drop-shadow(0 4px 6px rgba(0, 0, 0, 0.1));
  animation: float 3s ease-in-out infinite;
  flex-shrink: 0;
}

@keyframes float {
  0%, 100% { transform: translateY(0) rotate(0deg); }
  50% { transform: translateY(-4px) rotate(2deg); }
}

.logo-text {
  color: white;
}

.logo-text h2 {
  margin: 0;
  font-size: 18px;
  font-weight: 700;
  letter-spacing: -0.5px;
  text-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
}

.logo-text p {
  margin: 4px 0 0 0;
  font-size: 11px;
  opacity: 0.9;
  font-weight: 500;
}

/* 折叠状态下的头部 */
.sidebar.collapsed .sidebar-header {
  padding: 16px 12px;
}

.sidebar.collapsed .logo-icon {
  font-size: 28px;
}

/* ========== 操作按钮区 - 重新设计 ========== */
.sidebar-actions {
  padding: 12px 16px;
  border-bottom: 1px solid rgba(226, 232, 240, 0.8);
  flex-shrink: 0;
}

.action-btn {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  border: none;
  border-radius: 10px;
  background: white;
  color: #475569;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  box-shadow:
      0 1px 3px rgba(0, 0, 0, 0.1),
      0 4px 6px rgba(0, 0, 0, 0.05);
}

.action-btn:hover {
  transform: translateY(-2px);
  box-shadow:
      0 4px 12px rgba(102, 126, 234, 0.25),
      0 2px 4px rgba(0, 0, 0, 0.05);
  color: #667eea;
}

.action-btn.primary {
  background: var(--primary-gradient);
  color: white;
  box-shadow:
      0 4px 14px rgba(102, 126, 234, 0.4),
      0 2px 4px rgba(0, 0, 0, 0.1);
}

.action-btn.primary:hover {
  box-shadow:
      0 6px 20px rgba(102, 126, 234, 0.5),
      0 2px 4px rgba(0, 0, 0, 0.1);
  transform: translateY(-2px);
}

.btn-content {
  display: flex;
  align-items: center;
  gap: 8px;
}

.btn-icon {
  font-size: 20px;
  font-weight: 700;
  line-height: 1;
}

.btn-text {
  font-size: 14px;
}

.btn-arrow {
  font-size: 12px;
  transition: transform 0.3s;
}

.action-btn:hover .btn-arrow {
  transform: translateY(2px);
}

/* 折叠状态下的按钮 */
.action-btn.collapsed {
  padding: 12px;
  justify-content: center;
  border-radius: 12px;
}

.action-btn.collapsed .btn-icon {
  font-size: 24px;
}

/* ========== 树形容器 ========== */
.tree-container {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 8px;
  position: relative;
  min-height: 0;
}

/* 自定义滚动条 */
.tree-container::-webkit-scrollbar {
  width: 4px;
}

.tree-container::-webkit-scrollbar-track {
  background: transparent;
}

.tree-container::-webkit-scrollbar-thumb {
  background: rgba(148, 163, 184, 0.3);
  border-radius: 2px;
}

.tree-container::-webkit-scrollbar-thumb:hover {
  background: rgba(148, 163, 184, 0.5);
}

/* 空状态 */
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 40px 20px;
  color: #94a3b8;
  text-align: center;
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 12px;
  opacity: 0.5;
}

.empty-state p {
  margin: 0;
  font-size: 13px;
  line-height: 1.5;
}

/* 树列表 */
.tree-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tree-list.collapsed {
  align-items: center;
  padding: 4px;
}

/* ========== 底部信息 ========== */
.sidebar-footer {
  padding: 12px 16px;
  border-top: 1px solid rgba(226, 232, 240, 0.8);
  background: rgba(248, 250, 252, 0.8);
  flex-shrink: 0;
}

.footer-content {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  color: #64748b;
  font-size: 12px;
  font-weight: 500;
  padding: 8px;
  border-radius: 8px;
  transition: all 0.3s;
}

.footer-content:hover {
  background: rgba(102, 126, 234, 0.1);
  color: #667eea;
}

.footer-content.collapsed {
  padding: 8px;
}

.footer-content .el-icon {
  font-size: 16px;
}

/* ========== 自定义下拉菜单 ========== */
:deep(.custom-dropdown) {
  background: rgba(255, 255, 255, 0.98);
  backdrop-filter: blur(20px);
  border: 1px solid rgba(226, 232, 240, 0.8);
  border-radius: 12px;
  padding: 8px;
  box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 10px 10px -5px rgba(0, 0, 0, 0.04);
  min-width: 160px;
}

:deep(.custom-dropdown .el-dropdown-menu__item) {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  border-radius: 8px;
  color: #475569;
  font-weight: 500;
  transition: all 0.2s;
}

:deep(.custom-dropdown .el-dropdown-menu__item:hover) {
  background: linear-gradient(135deg, #f0f9ff 0%, #e0f2fe 100%);
  color: #0284c7;
  transform: translateX(4px);
}

.item-icon {
  font-size: 18px;
}

/* ========== 过渡动画 ========== */
.fade-enter-active,
.fade-leave-active {
  transition: all 0.25s cubic-bezier(0.4, 0, 0.2, 1);
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateX(-10px);
}

.slide-fade-enter-active,
.slide-fade-leave-active {
  transition: all 0.3s ease;
}

.slide-fade-enter-from,
.slide-fade-leave-to {
  opacity: 0;
  transform: translateX(-20px);
}

/* ========== 响应式设计 ========== */
@media (max-width: 768px) {
  .sidebar {
    position: fixed;
    left: 0;
    top: 0;
    bottom: 0;
    z-index: 1000;
    transform: translateX(0);
  }

  .sidebar.collapsed {
    transform: translateX(calc(var(--sidebar-collapsed-width) - 100%));
  }

  .collapse-btn {
    right: -12px;
  }

  .sidebar.collapsed .collapse-btn {
    right: -36px;
    background: #667eea;
    color: white;
    border-color: #667eea;
  }
}
</style>