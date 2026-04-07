<template>
  <aside class="highlight-panel">
    <!-- 头部 -->
    <div class="panel-header">
      <h4>🎯 划重点 ({{ highlights.length }})</h4>
      <div class="header-actions">
        <el-button
            v-if="selectedIds.length > 0"
            type="danger"
            link
            size="small"
            @click="batchDelete"
        >
          <el-icon><Delete /></el-icon>
          删除({{ selectedIds.length }})
        </el-button>
        <el-button type="primary" link size="small" :loading="loading" @click="refreshHighlights">
          <el-icon><Refresh /></el-icon>
          刷新
        </el-button>
      </div>
    </div>

    <!-- 高亮列表 -->
    <div class="highlight-list">
      <div
          v-for="h in highlights"
          :key="h.id"
          class="highlight-item"
          :class="['color-' + h.color, { 'selected': selectedIds.includes(h.id) }]"
      >
        <el-checkbox
            :model-value="selectedIds.includes(h.id)"
            @update:model-value="(val: boolean) => toggleSelection(h.id, val)"
            size="small"
        />

        <span class="color-dot" :class="'bg-' + h.color"></span>

        <span class="text" :title="h.text">{{ h.text }}</span>

        <el-button type="danger" link size="small" @click.stop="deleteHighlight(h.id)">
          删除
        </el-button>
      </div>

      <el-empty v-if="highlights.length === 0 && !loading" description="暂无高亮，请在左侧划选文本" />

      <div v-if="loading" class="loading-state">
        <el-icon class="is-loading"><Loading /></el-icon>
        加载中...
      </div>
    </div>

    <!-- 底部统计 -->
    <div class="panel-footer">
      <div class="difficulty-stats">
        <span class="tag yellow">重点 {{ yellowCount }}</span>
        <span class="tag green">掌握 {{ greenCount }}</span>
        <span class="tag red">难点 {{ redCount }}</span>
        <span class="tag blue">疑问 {{ blueCount }}</span>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { Refresh, Delete, Loading } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { memoryService } from '@/api/service/memoryService'
import type { Highlight, HighlightColor } from '@/api/types'

const props = defineProps<{
  nodeId: number | string
}>()

const emit = defineEmits<{
  'highlights-changed': []
}>()

const highlights = ref<Highlight[]>([])
const loading = ref(false)
const selectedIds = ref<number[]>([])

const yellowCount = computed(() => highlights.value.filter(h => h.color === 'yellow').length)
const greenCount = computed(() => highlights.value.filter(h => h.color === 'green').length)
const redCount = computed(() => highlights.value.filter(h => h.color === 'red').length)
const blueCount = computed(() => highlights.value.filter(h => h.color === 'blue').length)

watch(() => props.nodeId, () => {
  selectedIds.value = []
  refreshHighlights()
}, { immediate: true })

async function refreshHighlights() {
  if (!props.nodeId) return
  loading.value = true
  try {
    const nodeId = typeof props.nodeId === 'string' ? parseInt(props.nodeId, 10) : props.nodeId
    highlights.value = await memoryService.getHighlightsByNode(nodeId)
  } catch (error: any) {
    ElMessage.error('加载高亮失败: ' + error.message)
  } finally {
    loading.value = false
  }
}

function toggleSelection(highlightId: number, selected: boolean) {
  if (selected) {
    if (!selectedIds.value.includes(highlightId)) {
      selectedIds.value.push(highlightId)
    }
  } else {
    selectedIds.value = selectedIds.value.filter(id => id !== highlightId)
  }
}

async function deleteHighlight(highlightId: number) {
  try {
    await ElMessageBox.confirm('确定删除这个高亮吗？', '提示', { type: 'warning' })
    await memoryService.deleteHighlight(highlightId)
    highlights.value = highlights.value.filter(h => h.id !== highlightId)
    selectedIds.value = selectedIds.value.filter(id => id !== highlightId)
    emit('highlights-changed')
    ElMessage.success('删除成功')
  } catch (error: any) {
    if (error !== 'cancel') {
      ElMessage.error('删除失败')
    }
  }
}

async function batchDelete() {
  if (selectedIds.value.length === 0) return

  try {
    await ElMessageBox.confirm(
        `确定删除选中的 ${selectedIds.value.length} 个高亮吗？`,
        '提示',
        { type: 'warning' }
    )

    await memoryService.batchDeleteHighlights(selectedIds.value)
    highlights.value = highlights.value.filter(h => !selectedIds.value.includes(h.id))
    emit('highlights-changed')
    selectedIds.value = []
    ElMessage.success('批量删除成功')
  } catch (error: any) {
    if (error !== 'cancel') {
      ElMessage.error('批量删除失败')
    }
  }
}

function addHighlight(highlight: Highlight) {
  highlights.value.unshift(highlight)
}

defineExpose({
  addHighlight,
  refreshHighlights
})
</script>

<style scoped>
.highlight-panel {
  width: 320px;
  background: white;
  border-left: 1px solid #ebeef5;
  display: flex;
  flex-direction: column;
  height: 100%;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  border-bottom: 1px solid #ebeef5;
}

.panel-header h4 {
  margin: 0;
  font-size: 15px;
  color: #303133;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.highlight-list {
  flex: 1;
  overflow-y: auto;
  padding: 12px;
}

.loading-state {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 40px;
  color: #909399;
}

.highlight-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  margin-bottom: 8px;
  background: #f5f7fa;
  border-radius: 6px;
  border-left: 3px solid transparent;
  transition: all 0.2s;
}

.highlight-item:hover {
  background: #e8f4ff;
}

.highlight-item.selected {
  background: rgba(64, 158, 255, 0.1);
}

.highlight-item.color-yellow { border-left-color: #f59e0b; }
.highlight-item.color-green { border-left-color: #10b981; }
.highlight-item.color-red { border-left-color: #ef4444; }
.highlight-item.color-blue { border-left-color: #3b82f6; }

.color-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
}

.bg-yellow { background: #f59e0b; }
.bg-green { background: #10b981; }
.bg-red { background: #ef4444; }
.bg-blue { background: #3b82f6; }

.highlight-item .text {
  flex: 1;
  font-size: 13px;
  color: #303133;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  min-width: 0;
}

.highlight-item .el-button {
  flex-shrink: 0;
  padding: 4px 8px;
}

.panel-footer {
  padding: 16px;
  border-top: 1px solid #ebeef5;
  background: #f8f9fa;
}

.difficulty-stats {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.tag {
  font-size: 11px;
  padding: 4px 10px;
  border-radius: 12px;
}

.tag.yellow { background: #fef3c7; color: #92400e; }
.tag.green { background: #d1fae5; color: #065f46; }
.tag.red { background: #fee2e2; color: #991b1b; }
.tag.blue { background: #dbeafe; color: #1e40af; }
</style>