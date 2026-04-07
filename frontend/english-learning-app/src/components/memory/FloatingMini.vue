<!-- src/components/memory/FloatingMini.vue -->
<template>
  <Teleport to="body">
    <Transition name="float">
      <div
          v-if="visible"
          class="floating-mini"
          :class="{ 'collapsed': isCollapsed }"
          :style="positionStyle"
          @mousedown="startDrag"
      >
        <!-- 拖拽手柄 -->
        <div class="drag-handle">
          <el-icon class="drag-icon"><Rank /></el-icon>
          <span class="mini-title">记忆复习</span>
          <div class="mini-actions">
            <el-icon class="action-icon" @click.stop="toggleCollapse">
              <ArrowUp v-if="!isCollapsed" /><ArrowDown v-else />
            </el-icon>
            <el-icon class="action-icon close" @click.stop="close">
              <Close />
            </el-icon>
          </div>
        </div>

        <!-- 展开内容 -->
        <div v-show="!isCollapsed" class="mini-content">
          <ReviewSession
              mini-mode
              @close="close"
              @new-session="handleNewSession"
          />
        </div>

        <!-- 折叠时显示简略信息 -->
        <div v-show="isCollapsed" class="collapsed-hint" @click="toggleCollapse">
          <el-badge :value="dueCount" v-if="dueCount > 0">
            <el-icon><Document /></el-icon>
          </el-badge>
          <span v-else>
            <el-icon><Check /></el-icon>
          </span>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { Rank, ArrowUp, ArrowDown, Close, Document, Check } from '@element-plus/icons-vue';
import { useMemoryStore } from '@/stores/memory/useMemoryStore';
import ReviewSession from './ReviewSession.vue';

const memoryStore = useMemoryStore();

// 位置状态（默认右下角）
const posX = ref(window.innerWidth - 340);
const posY = ref(window.innerHeight - 420);
const isDragging = ref(false);
const isCollapsed = ref(false);
const dragOffset = ref({ x: 0, y: 0 });

const visible = computed(() => memoryStore.miniWindow.visible);
const dueCount = computed(() => memoryStore.dueTodayCount);

const positionStyle = computed(() => ({
  left: `${posX.value}px`,
  top: `${posY.value}px`,
}));

// 拖拽逻辑
function startDrag(e: MouseEvent) {
  if ((e.target as HTMLElement).closest('.mini-content')) return;

  isDragging.value = true;
  dragOffset.value = {
    x: e.clientX - posX.value,
    y: e.clientY - posY.value,
  };

  document.addEventListener('mousemove', onDrag);
  document.addEventListener('mouseup', stopDrag);
}

function onDrag(e: MouseEvent) {
  if (!isDragging.value) return;

  posX.value = Math.max(0, Math.min(window.innerWidth - 340, e.clientX - dragOffset.value.x));
  posY.value = Math.max(0, Math.min(window.innerHeight - (isCollapsed.value ? 60 : 420), e.clientY - dragOffset.value.y));
}

function stopDrag() {
  isDragging.value = false;
  document.removeEventListener('mousemove', onDrag);
  document.removeEventListener('mouseup', stopDrag);
}

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value;
}

function close() {
  memoryStore.toggleMiniWindow(false);
}

function handleNewSession() {
  // 在Mini模式下重新开始
  memoryStore.startSession();
}

// 生命周期
onMounted(() => {
  // 尝试恢复位置
  const saved = localStorage.getItem('mini_window_pos');
  if (saved) {
    const { x, y } = JSON.parse(saved);
    posX.value = x;
    posY.value = y;
  }
});

onUnmounted(() => {
  localStorage.setItem('mini_window_pos', JSON.stringify({
    x: posX.value,
    y: posY.value,
  }));
});
</script>

<style scoped>
.floating-mini {
  position: fixed;
  width: 320px;
  background: white;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.15);
  z-index: 9999;
  user-select: none;
  overflow: hidden;
}

.floating-mini.collapsed {
  width: 60px;
  height: 60px;
  border-radius: 30px;
}

.drag-handle {
  display: flex;
  align-items: center;
  padding: 8px 12px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  cursor: move;
  gap: 8px;
}

.drag-icon {
  font-size: 14px;
  opacity: 0.8;
}

.mini-title {
  flex: 1;
  font-size: 13px;
  font-weight: 600;
}

.mini-actions {
  display: flex;
  gap: 8px;
}

.action-icon {
  font-size: 14px;
  cursor: pointer;
  opacity: 0.8;
  transition: opacity 0.2s;
}

.action-icon:hover {
  opacity: 1;
}

.action-icon.close:hover {
  color: #fee2e2;
}

.mini-content {
  height: 360px;
  overflow: hidden;
}

.collapsed-hint {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 36px;
  color: #667eea;
  font-size: 20px;
  cursor: pointer;
}

/* 动画 */
.float-enter-active,
.float-leave-active {
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}

.float-enter-from,
.float-leave-to {
  opacity: 0;
  transform: scale(0.9) translateY(20px);
}
</style>