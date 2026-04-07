<template>
  <main class="content-area">
    <!-- 顶部工具栏：选择颜色模式 -->
    <div v-if="(viewMode === 'read' || viewMode === 'cloze') && node?.type === 'note'" class="highlight-toolbar">
      <span class="toolbar-label">🖍️ 标记模式：</span>
      <div class="color-palette">
        <button
            v-for="color in highlightColors"
            :key="color.value"
            class="color-option"
            :class="{
            active: selectedColor === color.value,
            [`bg-${color.value}`]: true
          }"
            @click="selectColor(color.value)"
            :title="color.label"
        >
          <span class="color-dot" :style="{ background: color.color }"></span>
          <span class="color-label">{{ color.label }}</span>
          <el-icon v-if="selectedColor === color.value" class="check-icon"><Check /></el-icon>
        </button>
        <button
            class="color-option disable-btn"
            :class="{ active: selectedColor === null }"
            @click="selectColor(null)"
        >
          <span class="color-dot" style="background: #ccc;"></span>
          <span class="color-label">关闭</span>
        </button>
      </div>
      <span v-if="selectedColor" class="mode-hint">
        已启用：选中文字即可标记为"{{ getColorLabel(selectedColor) }}"
      </span>
    </div>

    <!-- 学习计划视图 -->
    <div v-if="node?.type === 'template'" class="content-card">
      <div class="content-header">
        <h3>📋 {{ displayData?.planName || node.name }}</h3>
        <div class="header-actions">
          <el-button type="primary" @click="$emit('start-timer')">
            <el-icon><Timer /></el-icon>
            开始计时
          </el-button>
          <el-button @click="$emit('edit-template')">编辑计划</el-button>
          <el-button type="danger" link @click="$emit('delete')">删除</el-button>
        </div>
      </div>

      <!-- 加载状态 -->
      <div v-if="loadingPlan" class="loading-plan">
        <el-icon class="is-loading"><Loading /></el-icon>
        加载计划详情...
      </div>

      <el-descriptions v-else :column="2" border>
        <el-descriptions-item label="任务类型">{{ displayData?.taskType || '-' }}</el-descriptions-item>
        <el-descriptions-item label="计划频率">{{ displayData?.planFrequency || '-' }}</el-descriptions-item>
        <el-descriptions-item label="目标时长">{{ displayData?.targetValue || 30 }} 分钟</el-descriptions-item>
        <el-descriptions-item label="奖励积分">+{{ displayData?.rewardPoints || 0 }}</el-descriptions-item>
      </el-descriptions>

      <div class="description-section" v-if="displayData?.description">
        <h4>计划描述</h4>
        <p>{{ displayData.description }}</p>
      </div>

      <div class="study-records" v-if="studies.length > 0">
        <h4>学习记录</h4>
        <el-timeline>
          <el-timeline-item
              v-for="study in studies"
              :key="study.id"
              :timestamp="study.createdAt"
          >
            {{ study.topic }} - {{ study.duration }}分钟
          </el-timeline-item>
        </el-timeline>
      </div>
    </div>

    <!-- 普通笔记视图 -->
    <div v-else-if="node?.type === 'note'" class="content-card note-card">
      <div class="content-header">
        <h3>📝 {{ node.name }}</h3>
        <div class="header-actions">
          <el-radio-group :model-value="viewMode" @change="$emit('update:viewMode', $event)" size="small">
            <el-radio-button label="edit">编辑</el-radio-button>
            <el-radio-button label="read">阅读</el-radio-button>
            <el-radio-button label="cloze">🔒 挖空</el-radio-button>
          </el-radio-group>
          <el-dropdown @command="handleExportCommand">
            <el-button size="small">
              <el-icon><Download /></el-icon>
              导出
            </el-button>
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item command="markdown">Markdown (.md)</el-dropdown-item>
                <el-dropdown-item command="txt">文本 (.txt)</el-dropdown-item>
                <el-dropdown-item command="word">Word (.docx)</el-dropdown-item>
                <el-dropdown-item command="pdf">PDF (.pdf)</el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
          <el-button @click="$emit('import')">
            <el-icon><Upload /></el-icon>
            导入
          </el-button>
          <el-button type="danger" link @click="$emit('delete')">删除</el-button>
        </div>
      </div>

      <!-- 编辑模式 -->
      <div v-if="viewMode === 'edit'" class="edit-area">
        <el-input
            :model-value="content"
            @update:model-value="$emit('update:content', $event)"
            type="textarea"
            :rows="15"
            placeholder="输入笔记内容..."
        />
        <div class="edit-actions">
          <el-button @click="$emit('update:viewMode', 'read')">取消</el-button>
          <el-button type="primary" @click="$emit('save-content')">保存内容</el-button>
        </div>
      </div>

      <!-- 阅读/挖空模式 - 划词标记功能 -->
      <div
          v-else
          class="preview-area"
          :class="{
          'cloze-mode': viewMode === 'cloze',
          'highlight-mode': selectedColor !== null
        }"
      >
        <div
            ref="textContentRef"
            class="text-content"
            @mousedown="handleMouseDown"
            @mouseup="handleMouseUp"
            v-html="renderedContent"
        ></div>
      </div>

      <!-- 重难点统计 -->
      <div v-if="highlights && highlights.length > 0" class="highlights-summary">
        <h4>🎯 重难点统计</h4>
        <div class="stats-row">
          <el-tag type="warning">基础 {{ easyCount }} 个</el-tag>
          <el-tag type="success">进阶 {{ mediumCount }} 个</el-tag>
          <el-tag type="danger">难点 {{ hardCount }} 个</el-tag>
          <el-tag type="info">自定义 {{ customCount }} 个</el-tag>
        </div>
      </div>
    </div>

    <!-- 文件夹视图 -->
    <div v-else-if="node?.type === 'folder'" class="content-card">
      <div class="content-header">
        <h3>📁 {{ node.name }}</h3>
        <el-button type="danger" link @click="$emit('delete')">删除</el-button>
      </div>
      <div class="folder-grid">
        <div
            v-for="child in node.children"
            :key="child.id"
            class="folder-item"
            @click="$emit('select', child)"
        >
          <span class="icon">{{ getIcon(child.type) }}</span>
          <span class="name">{{ child.name }}</span>
          <span v-if="child.highlightsData?.length" class="badge">
            {{ child.highlightsData.length }} 重点
          </span>
        </div>
        <div v-if="!node.children?.length" class="empty-folder">
          空文件夹，点击"新建"添加内容
        </div>
      </div>
    </div>

    <!-- 空状态 -->
    <div v-else class="empty-state">
      <el-empty description="从左侧选择节点开始学习">
        <template #image>
          <el-icon :size="60" color="#909399"><Document /></el-icon>
        </template>
      </el-empty>
    </div>
  </main>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { Timer, Upload, Download, Document, Loading, Check } from '@element-plus/icons-vue'
import type { TreeNode, Highlight } from '@/stores/treeStore'
import type { StudyItem } from '@/api/study'
import { getPlanByRefId } from '@/api/plan'

const props = defineProps<{
  node: TreeNode | null
  viewMode: 'edit' | 'read' | 'cloze'
  content: string
  studies: StudyItem[]
  highlights?: Highlight[]
}>()

const emit = defineEmits<{
  'update:viewMode': [mode: 'edit' | 'read' | 'cloze']
  'update:content': [content: string]
  'select': [node: TreeNode]
  'start-timer': []
  'edit-template': []
  'delete': []
  'save-content': []
  'import': []
  'export': [format: 'markdown' | 'txt' | 'word' | 'pdf']
  'add-command': [command: string]
  'text-select': [text: string, x: number, y: number]
  'add-highlight': [text: string, color: string]
  'reload': []
}>()

// ==================== 划词标记功能 ====================

const textContentRef = ref<HTMLElement>()
const selectedColor = ref<string | null>(null)
const isSelecting = ref(false)

// 颜色配置
const highlightColors = [
  { value: 'yellow', color: '#ffc107', label: '基础', bgClass: 'bg-yellow' },
  { value: 'green', color: '#4caf50', label: '进阶', bgClass: 'bg-green' },
  { value: 'red', color: '#f44336', label: '难点', bgClass: 'bg-red' },
  { value: 'blue', color: '#2196f3', label: '自定义', bgClass: 'bg-blue' }
]

// 选择颜色
function selectColor(color: string | null) {
  selectedColor.value = color
  // 不禁用全局选择，只在文本区域处理
}

function getColorLabel(color: string): string {
  return highlightColors.find(c => c.value === color)?.label || ''
}

// 鼠标按下 - 开始选择
function handleMouseDown(e: MouseEvent) {
  if (!selectedColor.value) return
  isSelecting.value = true
}

// 鼠标抬起 - 完成选择，执行标记
function handleMouseUp(e: MouseEvent) {
  if (!isSelecting.value || !selectedColor.value) {
    isSelecting.value = false
    return
  }

  isSelecting.value = false

  const selection = window.getSelection()
  const selectedText = selection?.toString().trim()

  if (selectedText && selectedText.length > 0) {
    // 检查选中的文本是否在内容区域内
    const range = selection?.getRangeAt(0)
    if (range && textContentRef.value?.contains(range.commonAncestorContainer)) {
      addHighlight(selectedText, selectedColor.value)
    }

    // 清除选区
    selection?.removeAllRanges()
  }
}

// 添加高亮
function addHighlight(text: string, color: string) {
  // 检查是否已存在
  const exists = props.highlights?.some(h => h.text === text)
  if (exists) {
    return
  }

  // 触发父组件添加高亮
  emit('add-highlight', text, color)
}

// ==================== 原有功能代码 ====================

const loadingPlan = ref(false)
const planData = ref<any>(null)

// 监听节点变化，template 类型时查询 plans 表
watch(() => props.node, async (newNode) => {
  if (newNode?.type === 'template' && newNode.refId) {
    loadingPlan.value = true
    try {
      const data = await getPlanByRefId(newNode.refId as number)
      planData.value = data
      console.log('【ContentPreview】加载计划详情:', data)
    } catch (e) {
      console.error('加载计划详情失败:', e)
      planData.value = newNode.businessData
    } finally {
      loadingPlan.value = false
    }
  } else {
    planData.value = null
  }
}, { immediate: true })

// 显示数据：优先使用实时查询的数据，回退到 businessData
const displayData = computed(() => {
  return planData.value || props.node?.businessData
})

// 重难点统计
const easyCount = computed(() =>
    (props.highlights || []).filter(h => h.color === 'yellow').length
)
const mediumCount = computed(() =>
    (props.highlights || []).filter(h => h.color === 'green').length
)
const hardCount = computed(() =>
    (props.highlights || []).filter(h => h.color === 'red').length
)
const customCount = computed(() =>
    (props.highlights || []).filter(h => h.color === 'blue').length
)

const renderedContent = computed(() => {
  // 关键修复：确保 content 是字符串
  if (!props.node?.content) {
    return '<p style="color: #999; text-align: center; padding: 40px;">暂无内容</p>'
  }

  // 确保是字符串类型
  let content = String(props.node.content)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/\n/g, '<br>')

  const highlights = props.highlights || []

  // 按长度排序，先替换长的
  const sorted = [...highlights].sort((a, b) =>
      content.indexOf(b.text) - content.indexOf(a.text)
  )

  for (const h of sorted) {
    // 确保 h.text 存在
    if (!h.text) continue

    const className = props.viewMode === 'cloze' ? 'cloze-blank' : `highlight-${h.color}`
    const safeText = String(h.text)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')

    content = content.replace(
        safeText,
        `<span class="${className}" data-text="${safeText}">${safeText}</span>`
    )
  }

  return content
})

function handleExportCommand(command: string) {
  emit('export', command as 'markdown' | 'txt' | 'word' | 'pdf')
}

function getIcon(type: string) {
  const icons: Record<string, string> = {
    folder: '📁',
    template: '📋',
    note: '📝'
  }
  return icons[type] || '📄'
}
</script>

<style scoped>
/* ==================== 划词标记工具栏样式 ==================== */

.highlight-toolbar {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 12px 20px;
  background: linear-gradient(135deg, #f5f7fa 0%, #e4e7ed 100%);
  border-bottom: 1px solid #dcdfe6;
  margin: -20px -20px 20px -20px;
  flex-wrap: wrap;
}

.toolbar-label {
  font-size: 14px;
  color: #606266;
  font-weight: 500;
  white-space: nowrap;
}

.color-palette {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.color-option {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: 2px solid transparent;
  border-radius: 20px;
  background: white;
  cursor: pointer;
  transition: all 0.2s;
  font-size: 13px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.1);
}

.color-option:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0,0,0,0.15);
}

.color-option.active {
  border-color: #409eff;
  box-shadow: 0 0 0 3px rgba(64, 158, 255, 0.2);
}

.color-dot {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  border: 2px solid white;
  box-shadow: 0 0 0 1px rgba(0,0,0,0.1);
}

.color-label {
  color: #303133;
  font-weight: 500;
}

.check-icon {
  margin-left: 4px;
  color: #409eff;
  font-size: 12px;
}

.disable-btn {
  opacity: 0.6;
}

.disable-btn.active {
  opacity: 1;
  border-color: #909399;
  background: #f4f4f5;
}

.mode-hint {
  font-size: 12px;
  color: #409eff;
  background: rgba(64, 158, 255, 0.1);
  padding: 6px 14px;
  border-radius: 12px;
  animation: pulse 2s infinite;
  white-space: nowrap;
}

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.7; }
}

/* ==================== 标记模式文本区域 ==================== */

.preview-area {
  margin-top: 10px;
  position: relative;
}

.preview-area.highlight-mode {
  position: relative;
}

.preview-area.highlight-mode::before {
  content: '✏️ 划词标记模式已开启';
  position: absolute;
  top: -30px;
  right: 0;
  background: #409eff;
  color: white;
  padding: 4px 12px;
  border-radius: 4px;
  font-size: 12px;
  z-index: 10;
  animation: slideIn 0.3s ease;
}

@keyframes slideIn {
  from {
    opacity: 0;
    transform: translateY(-10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.text-content {
  line-height: 1.8;
  font-size: 15px;
  color: #303133;
  min-height: 300px;
  padding: 20px;
  border: 1px solid #ebeef5;
  border-radius: 8px;
  background: #fafafa;
  user-select: text;
  cursor: text;
}

/* 标记模式下改变光标 */
.highlight-mode .text-content {
  cursor: text;
}

/* ==================== 高亮样式 ==================== */

:deep(.highlight-yellow) {
  background: rgba(255, 193, 7, 0.4);
  border-bottom: 2px solid #ffc107;
  padding: 2px 4px;
  border-radius: 3px;
  cursor: pointer;
  transition: all 0.2s;
}

:deep(.highlight-green) {
  background: rgba(76, 175, 80, 0.4);
  border-bottom: 2px solid #4caf50;
  padding: 2px 4px;
  border-radius: 3px;
  cursor: pointer;
}

:deep(.highlight-red) {
  background: rgba(244, 67, 54, 0.4);
  border-bottom: 2px solid #f44336;
  padding: 2px 4px;
  border-radius: 3px;
  cursor: pointer;
}

:deep(.highlight-blue) {
  background: rgba(33, 150, 243, 0.4);
  border-bottom: 2px solid #2196f3;
  padding: 2px 4px;
  border-radius: 3px;
  cursor: pointer;
}

/* 悬停效果 */
:deep(.highlight-yellow:hover),
:deep(.highlight-green:hover),
:deep(.highlight-red:hover),
:deep(.highlight-blue:hover) {
  filter: brightness(0.9);
  box-shadow: 0 2px 4px rgba(0,0,0,0.1);
}

/* 挖空模式 */
.cloze-mode :deep(.cloze-blank) {
  background: transparent !important;
  border-bottom: 2px dashed #909399;
  color: transparent;
  cursor: pointer;
  user-select: none;
  position: relative;
}

.cloze-mode :deep(.cloze-blank):hover {
  color: #303133;
  background: rgba(102, 126, 234, 0.1) !important;
}

/* ==================== 原有样式 ==================== */

.loading-plan {
  padding: 20px;
  text-align: center;
  color: #909399;
}

.loading-plan .el-icon {
  margin-right: 8px;
}

.content-area {
  flex: 1;
  overflow: auto;
  padding: 20px;
}

.content-card {
  background: white;
  border-radius: 12px;
  padding: 24px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.1);
  min-height: 500px;
}

.content-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
  padding-bottom: 16px;
  border-bottom: 1px solid #ebeef5;
}

.content-header h3 {
  margin: 0;
  color: #303133;
  font-size: 18px;
}

.header-actions {
  display: flex;
  gap: 12px;
  align-items: center;
}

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

.study-records {
  margin-top: 24px;
}

.study-records h4 {
  margin-bottom: 16px;
  color: #303133;
}

.edit-area {
  margin-top: 10px;
}

.edit-actions {
  margin-top: 16px;
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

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

.folder-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 16px;
  margin-top: 20px;
}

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

.empty-folder {
  grid-column: 1 / -1;
  text-align: center;
  padding: 40px;
  color: #909399;
}

.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  min-height: 400px;
}
</style>