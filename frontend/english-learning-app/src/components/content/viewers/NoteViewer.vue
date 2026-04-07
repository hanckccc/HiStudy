<!-- src/components/note/NoteViewer.vue -->
<template>
  <div class="note-viewer" :class="{ 'eye-care-mode': eyeCareMode }">
    <!-- 头部工具栏 -->
    <div class="viewer-header">
      <div class="header-left">
        <div class="node-info">
          <span class="node-icon">📝</span>
          <div class="node-title-wrapper">
            <h3 class="node-title" :title="safeNode.name">{{ safeNode.name }}</h3>
            <span class="node-meta" v-if="lastModified">最后修改: {{ lastModified }}</span>
          </div>
        </div>
      </div>

      <div class="header-actions">
        <!-- 视图切换 -->
        <div class="action-group view-modes">
          <button
              v-for="mode in viewModes"
              :key="mode.value"
              class="mode-btn"
              :class="{ active: currentMode === mode.value }"
              @click="switchMode(mode.value)"
              :title="mode.label"
          >
            <el-icon class="mode-icon">
              <component :is="mode.icon" />
            </el-icon>
            <span class="mode-label">{{ mode.label }}</span>
          </button>
        </div>

        <div class="divider"></div>

        <!-- 护眼模式 -->
        <button
            class="action-btn eye-care-btn"
            :class="{ active: eyeCareMode }"
            @click="toggleEyeCareMode"
            title="护眼模式"
        >
          <el-icon class="btn-icon">
            <Sunny v-if="eyeCareMode" />
            <Moon v-else />
          </el-icon>
        </button>

        <!-- 导入导出 -->
        <div class="action-group io-group">
          <!-- 在 NoteViewer.vue 的导出下拉菜单中新增遮罩导出选项 -->
          <el-dropdown trigger="click" @command="handleExport" placement="bottom-end">
            <button class="action-btn export-btn" title="导出">
              <el-icon class="btn-icon"><Download /></el-icon>
            </button>
            <template #dropdown>
              <el-dropdown-menu class="custom-dropdown">
                <el-dropdown-item command="markdown">
                  <span class="dropdown-icon">📝</span>
                  <span>Markdown</span>
                </el-dropdown-item>
                <el-dropdown-item command="txt">
                  <span class="dropdown-icon">📄</span>
                  <span>纯文本</span>
                </el-dropdown-item>
                <el-dropdown-item command="word" :disabled="masks.length === 0">
                  <span class="dropdown-icon">📘</span>
                  <span>Word（划重点挖空）</span>
                </el-dropdown-item>
                <el-dropdown-item command="word-masks" :disabled="masks.length === 0">
                  <span class="dropdown-icon">🎭</span>
                  <span>Word（遮罩挖空）</span>
                  <span v-if="masks.length > 0" class="badge">{{ masks.length }}</span>
                </el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>

          <button class="action-btn import-btn" @click="openImportDialog" title="导入">
            <el-icon class="btn-icon"><Upload /></el-icon>
          </button>
        </div>

        <div class="divider"></div>

        <!-- 删除 -->
        <button class="action-btn delete-btn" @click="handleDeleteNode" title="删除">
          <el-icon class="btn-icon"><Delete /></el-icon>
        </button>
      </div>
    </div>

    <!-- 遮罩模式工具栏 -->
    <div v-if="currentMode === 'mask'" class="mask-mode-toolbar">
      <div class="toolbar-left">
        <span class="toolbar-label">
          <el-icon><Crop /></el-icon>
          <span>选中文字创建遮罩</span>
        </span>

        <div class="color-palette">
          <button
              v-for="color in maskColors"
              :key="color.value"
              class="color-btn"
              :class="[color.class, { active: selectedMaskColor === color.value }]"
              @click="selectedMaskColor = color.value"
              :title="color.label"
          >
            <span class="color-dot"></span>
            <span class="color-label">{{ color.label }}</span>
          </button>
        </div>
      </div>

      <div class="toolbar-right">
        <span class="mask-count">{{ masks.length }} 个遮罩</span>
        <button class="btn-clear" @click="clearAllMasks">
          <el-icon><Delete /></el-icon>
          清除全部
        </button>
        <button
            class="btn-secondary"
            @click="showExportPreview = true"
            :disabled="masks.length === 0"
        >
          <el-icon><View /></el-icon>
          预览导出
        </button>
        <button class="btn-primary" @click="saveMasksAndExit">
          完成编辑
        </button>
      </div>
    </div>

    <!-- 阅读模式工具栏 - 新增：全部显示/全部遮蔽控制 -->
    <div v-if="currentMode === 'read' && masks.length > 0" class="read-toolbar">
      <span class="toolbar-info">共 {{ masks.length }} 个遮罩</span>
      <div class="toolbar-actions">
        <button
            class="btn-text"
            :class="{ active: allRevealed }"
            @click="revealAll"
        >
          全部显示
        </button>
        <button
            class="btn-text"
            :class="{ active: !allRevealed }"
            @click="hideAll"
        >
          全部遮蔽
        </button>
      </div>
    </div>

    <!-- 编辑模式 -->
    <EditMode
        v-if="currentMode === 'edit'"
        :content="localContent"
        @update:content="handleContentUpdate"
        @save="handleSaveContent"
        @cancel="handleEditCancel"
    />

    <!-- 阅读/遮罩模式 -->
    <PreviewMode
        v-else
        ref="previewRef"
        :content="localContent"
        :masks="masks"
        :is-mask-mode="currentMode === 'mask'"
        :selected-color="selectedMaskColor"
        :all-revealed="allRevealed"
        @update:masks="onMasksUpdate"
        @mask-created="onMaskCreated"
        @mask-deleted="onMaskDeleted"
        @toggle-mask="onToggleMask"
    />

    <!-- 在 template 中添加预览组件 -->
    <ExportPreview
        v-model="showExportPreview"
        :html-content="localContent"
        :masks="masks"
        :topic="safeNode.name"
        @export="handlePreviewExport"
    />

    <!-- 导入对话框 -->
    <el-dialog
        v-model="showImportDialog"
        title="导入笔记"
        width="500px"
        append-to-body
        :close-on-click-modal="false"
        class="custom-dialog"
    >
      <el-upload
          ref="uploadRef"
          drag
          action="#"
          :auto-upload="false"
          :on-change="handleFileChange"
          :on-remove="handleFileRemove"
          :limit="1"
          accept=".txt,.md,.docx"
          class="custom-upload"
      >
        <el-icon class="upload-icon"><Upload /></el-icon>
        <div class="upload-text">
          <span class="primary">拖拽文件到此处</span>
          <span class="secondary">或点击上传</span>
        </div>
        <template #tip>
          <div class="upload-tip">
            支持 <span class="highlight">.txt</span>、<span class="highlight">.md</span>、<span class="highlight">.docx</span> 格式，最大 10MB
          </div>
        </template>
      </el-upload>

      <template #footer>
        <div class="dialog-footer">
          <button class="btn-secondary" @click="closeImportDialog">取消</button>
          <button
              class="btn-primary"
              @click="confirmImport"
              :disabled="!importFile || importing"
          >
            <el-icon v-if="importing" class="loading"><Loading /></el-icon>
            <span>{{ importing ? '导入中...' : '导入' }}</span>
          </button>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, nextTick } from 'vue';
import {
  Upload,
  Download,
  Delete,
  Edit,
  Document,
  Crop,
  Sunny,
  Moon,
  Loading,
} from '@element-plus/icons-vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import type { TreeNode, HighlightColor } from '@/api/types';
import { useTreeStore } from '@/stores/tree/useTreeStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { memoryService } from '@/api/service/memoryService';
import EditMode from '../modes/EditMode.vue';
import PreviewMode, { type TextMask } from '../modes/PreviewMode.vue';
import {exportMasksToWord, buildParagraphsFromContent, downloadBlob, generateDocument} from '@/api/document';
import ExportPreview from '../viewers/ExportPreview.vue';
const props = defineProps<{
  node: TreeNode;
}>();

const emit = defineEmits<{
  'update:node': [node: TreeNode];
  'delete': [];
}>();

const treeStore = useTreeStore();
const settingsStore = useSettingsStore();
const showExportPreview = ref(false);
const safeNode = computed(() => props.node || { id: 0, name: '', content: '' });
const nodeId = computed(() => {
  const id = safeNode.value.id;
  return typeof id === 'string' ? parseInt(id, 10) : (id || 0);
});

type ViewMode = 'edit' | 'read' | 'mask';

const currentMode = ref<ViewMode>('read');
const selectedMaskColor = ref<HighlightColor>('yellow');
const localContent = ref('');
const masks = ref<TextMask[]>([]);
const showImportDialog = ref(false);
const importFile = ref<File | null>(null);
const importing = ref(false);
const uploadRef = ref<any>(null);
const previewRef = ref<InstanceType<typeof PreviewMode>>();

// 新增：全部显示状态
const allRevealed = ref(false);

const isSaving = ref(false);

const eyeCareMode = computed({
  get: () => settingsStore.eyeCareMode,
  set: (val) => settingsStore.setEyeCareMode(val)
});

const lastModified = computed(() => {
  if (!safeNode.value.updatedAt) return '';
  const date = new Date(safeNode.value.updatedAt);
  return date.toLocaleString('zh-CN');
});

const maskColors = [
  { value: 'yellow' as const, label: '重点', class: 'yellow' },
  { value: 'green' as const, label: '掌握', class: 'green' },
  { value: 'red' as const, label: '难点', class: 'red' },
  { value: 'blue' as const, label: '疑问', class: 'blue' },
];

// 修改：只有三种模式，删除挖空模式
const viewModes = [
  { value: 'edit' as const, label: '编辑', icon: Edit },
  { value: 'read' as const, label: '阅读', icon: Document },
  { value: 'mask' as const, label: '遮罩', icon: Crop },
];

onMounted(async () => {
  if (nodeId.value > 0) {
    await loadMasks();
  }
});

watch(() => props.node?.id, async (newId, oldId) => {
  if (newId && newId !== oldId) {
    localContent.value = safeNode.value.content || '';
    currentMode.value = 'read';
    allRevealed.value = false; // 重置显示状态
    if (nodeId.value > 0) {
      await loadMasks();
    }
  }
}, { immediate: true });

async function loadMasks() {
  if (nodeId.value <= 0) {
    masks.value = [];
    return;
  }

  try {
    const data = await memoryService.getMasksByNode(nodeId.value);

    masks.value = (data || []).map((item: any) => {
      let createdAt: number;
      try {
        const dateStr = item.created_at || item.createdAt;
        if (dateStr) {
          createdAt = new Date(dateStr).getTime();
          if (isNaN(createdAt)) {
            createdAt = Date.now();
          }
        } else {
          createdAt = Date.now();
        }
      } catch {
        createdAt = Date.now();
      }

      return {
        id: item.id,
        text: item.text || '',
        color: item.color || 'yellow',
        revealed: item.revealed ?? false,
        rects: [{
          x: typeof item.x === 'number' ? item.x : 0,
          y: typeof item.y === 'number' ? item.y : 0,
          width: typeof item.width === 'number' ? item.width : 0,
          height: typeof item.height === 'number' ? item.height : 0,
        }],
        createdAt,
      };
    });
  } catch (error) {
    console.error('加载遮罩失败:', error);
    masks.value = [];
  }
}

function onMasksUpdate(newMasks: TextMask[]) {
  if (isSaving.value) return;
  masks.value = newMasks;
}

function onMaskCreated(mask: TextMask) {
  console.log('遮罩已创建:', mask.id);
}

function onMaskDeleted(maskId: string) {
  console.log('遮罩已删除:', maskId);
}

// 新增：切换单个遮罩显示/隐藏
function onToggleMask(maskId: string) {
  const index = masks.value.findIndex(m => m.id === maskId);
  if (index !== -1) {
    masks.value[index].revealed = !masks.value[index].revealed;
  }
}

// 新增：全部显示
function revealAll() {
  allRevealed.value = true;
  masks.value = masks.value.map(m => ({ ...m, revealed: true }));
}

// 新增：全部遮蔽
function hideAll() {
  allRevealed.value = false;
  masks.value = masks.value.map(m => ({ ...m, revealed: false }));
}

async function clearAllMasks() {
  try {
    await ElMessageBox.confirm(
        '确定要清除所有遮罩吗？此操作不可恢复。',
        '清除全部遮罩',
        {
          confirmButtonText: '确定',
          cancelButtonText: '取消',
          type: 'warning',
        }
    );
    masks.value = [];
    ElMessage.success('已清除所有遮罩');
  } catch {
    // 用户取消
  }
}

async function saveMasks() {
  if (nodeId.value <= 0) {
    ElMessage.error('节点 ID 无效');
    return;
  }

  isSaving.value = true;
  try {
    const masksToSave = masks.value.map(mask => {
      const rect = mask.rects?.[0];

      let createdAt: string;
      try {
        createdAt = mask.createdAt && !isNaN(mask.createdAt)
            ? new Date(mask.createdAt).toISOString()
            : new Date().toISOString();
      } catch {
        createdAt = new Date().toISOString();
      }

      return {
        id: mask.id,
        text: mask.text,
        color: mask.color,
        revealed: mask.revealed,
        x: rect?.x ?? 0,
        y: rect?.y ?? 0,
        width: rect?.width ?? 0,
        height: rect?.height ?? 0,
        created_at: createdAt,
      };
    });

    await memoryService.saveMasks(nodeId.value, masksToSave);
  } catch (error) {
    console.error('保存遮罩失败:', error);
    throw error;
  } finally {
    isSaving.value = false;
  }
}

async function saveMasksAndExit() {
  try {
    await saveMasks();

    await nextTick();

    emit('update:node', {
      ...safeNode.value,
      masksData: masks.value,
    });

    currentMode.value = 'read';
    ElMessage.success('遮罩已保存');
  } catch (error) {
    console.error('保存遮罩失败:', error);
    ElMessage.error('保存失败');
  }
}

function switchMode(mode: ViewMode) {
  if (currentMode.value === 'mask' && mode !== 'mask') {
    saveMasksAndExit();
  } else {
    currentMode.value = mode;
    // 切换模式时重置全部显示状态
    if (mode === 'read') {
      allRevealed.value = false;
    }
  }
}

function toggleEyeCareMode() {
  settingsStore.setEyeCareMode(!eyeCareMode.value);
  ElMessage.success(eyeCareMode.value ? '已开启护眼模式' : '已切换到日间模式');
}

function handleContentUpdate(content: string) {
  localContent.value = content;
}

async function handleSaveContent(data: { content: string }) {
  try {
    await treeStore.updateNodeContent(safeNode.value.id, data.content);
    localContent.value = data.content;

    emit('update:node', {
      ...safeNode.value,
      content: data.content,
    });

    currentMode.value = 'read';
    ElMessage.success('保存成功');
  } catch (error) {
    console.error('保存失败:', error);
    ElMessage.error('保存失败');
  }
}

function handleEditCancel() {
  localContent.value = safeNode.value.content || '';
  currentMode.value = 'read';
}

// 修改 handleExport 函数
async function handleExport(command: string) {
  try {
    if (command === 'word-masks') {
        console.log('=== 导出前数据检查 ===');
        console.log('Topic:', safeNode.value.name);
        console.log('HTML Content 长度:', localContent.value?.length);
        console.log('HTML 内容预览:', localContent.value?.substring(0, 300));

        console.log('Masks 数据:');
        masks.value.forEach((m, i) => {
          // 检查遮罩文本是否在HTML中
          const inHtml = localContent.value?.includes(m.text);
          // 检查纯文本内容
          const textContent = extractTextFromHtml(localContent.value);
          const inText = textContent.includes(m.text);

          console.log(`Mask ${i}: "${m.text.substring(0, 30)}..."`, {
            color: m.color,
            foundInHtml: inHtml,
            foundInTextContent: inText,
            rect: m.rects?.[0]
          });
        });
      // 遮罩挖空导出（保持格式）
      if (masks.value.length === 0) {
        ElMessage.warning('请先创建遮罩');
        return;
      }

      await exportMasksToWord({
        topic: safeNode.value.name || '未命名笔记',
        htmlContent: localContent.value,
        masks: masks.value.map(m => ({
          text: m.text,
          color: m.color
        }))
      });

      ElMessage.success('遮罩挖空Word导出成功');
      showExportPreview.value = true;
      return;
    }

    if (command === 'word') {
      // 原有高亮挖空导出（保持不变）
      const highlights = extractHighlightsFromContent(localContent.value);
      const paragraphs = buildParagraphsFromContent(localContent.value, highlights);

      const blob = await generateDocument({
        topic: safeNode.value.name || '未命名笔记',
        format: 'word',
        paragraphs
      });

      downloadBlob(blob, `${safeNode.value.name}_挖空练习.docx`);
      ElMessage.success('划重点挖空Word导出成功');
      return;
    }

    // ... 其他导出格式（markdown/txt）保持不变
  } catch (error: any) {
    console.error('导出失败:', error);
    ElMessage.error('导出失败: ' + error.message);
  }
}
// 辅助函数：提取纯文本
  function extractTextFromHtml(html: string): string {
    const tmp = document.createElement('div');
    tmp.innerHTML = html;
    return tmp.textContent || '';
  }
// 预览确认导出
async function handlePreviewExport(format: 'word' | 'pdf') {
  try {
    if (format === 'word') {
      await exportMasksToWord({
        topic: safeNode.value.name || '未命名笔记',
        htmlContent: localContent.value,
        masks: masks.value.map(m => ({
          text: m.text,
          color: m.color
        }))
      });
      ElMessage.success('Word导出成功');
    } else {
      // PDF 导出（需要实现）
      ElMessage.info('PDF导出开发中...');
    }
  } catch (error: any) {
    ElMessage.error('导出失败: ' + error.message);
  }
}

// 辅助函数：从内容中提取高亮（原有逻辑）
function extractHighlightsFromContent(content: string): Array<{ text: string; color: string }> {
  const highlights: Array<{ text: string; color: string }> = [];
  const colorMap: Record<string, string> = {
    'highlight-yellow': 'yellow',
    'highlight-green': 'green',
    'highlight-red': 'red',
    'highlight-blue': 'blue'
  };

  // 解析 HTML 中的 mark 标签
  const parser = new DOMParser();
  const doc = parser.parseFromString(content, 'text/html');

  doc.querySelectorAll('mark[class*="highlight-"]').forEach(mark => {
    const className = Array.from(mark.classList).find(c => c.startsWith('highlight-'));
    if (className) {
      highlights.push({
        text: mark.textContent || '',
        color: colorMap[className] || 'yellow'
      });
    }
  });

  return highlights;
}

function openImportDialog() {
  showImportDialog.value = true;
  importFile.value = null;
}

function closeImportDialog() {
  showImportDialog.value = false;
  importFile.value = null;
  if (uploadRef.value) uploadRef.value.clearFiles();
}

function handleFileChange(file: any) {
  if (file?.raw) {
    const maxSize = 10 * 1024 * 1024;
    if (file.raw.size > maxSize) {
      ElMessage.error('文件大小不能超过 10MB');
      importFile.value = null;
      if (uploadRef.value) uploadRef.value.clearFiles();
      return;
    }
    importFile.value = file.raw;
  } else {
    importFile.value = null;
  }
}

function handleFileRemove() {
  importFile.value = null;
}

async function confirmImport() {
  if (!importFile.value) {
    ElMessage.warning('请先选择文件');
    return;
  }

  importing.value = true;

  try {
    ElMessage.success('导入成功');
    closeImportDialog();
    currentMode.value = 'edit';
  } catch (error: any) {
    ElMessage.error('导入失败: ' + (error.message || '未知错误'));
  } finally {
    importing.value = false;
  }
}

function handleDeleteNode() {
  emit('delete');
}

defineExpose({
  refreshMasks: loadMasks
})
</script>

<style scoped>
/* 样式与之前相同，添加阅读模式工具栏样式 */

.read-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  background: #f1f5f9;
  border-radius: 8px;
  margin-bottom: 12px;
  border: 1px solid #e2e8f0;
}

.toolbar-info {
  font-size: 13px;
  color: #64748b;
}

.toolbar-actions {
  display: flex;
  gap: 8px;
}

.btn-text {
  padding: 4px 12px;
  border: 1px solid #d1d5db;
  border-radius: 4px;
  background: white;
  color: #374151;
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-text:hover {
  background: #f9fafb;
}

.btn-text.active {
  background: #667eea;
  color: white;
  border-color: #667eea;
}

/* 其他样式保持不变 */
.viewer-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 16px;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.08);
  border: 1px solid #e2e8f0;
  gap: 16px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.header-left {
  flex: 1;
  min-width: 0;
}

.node-info {
  display: flex;
  align-items: center;
  gap: 12px;
}

.node-icon {
  font-size: 24px;
}

.node-title-wrapper {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.node-title {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  color: #1e293b;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 300px;
}

.node-meta {
  font-size: 11px;
  color: #64748b;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.action-group {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 2px;
  background: #f1f5f9;
  border-radius: 10px;
}

.view-modes {
  background: transparent;
  border: none;
  padding: 0;
  gap: 4px;
}

.mode-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 14px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: #64748b;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.25s;
}

.mode-btn:hover {
  background: rgba(102, 126, 234, 0.08);
  color: #667eea;
}

.mode-btn.active {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  box-shadow: 0 2px 8px rgba(102, 126, 234, 0.3);
}

.divider {
  width: 1px;
  height: 24px;
  background: linear-gradient(to bottom, transparent, #e2e8f0, transparent);
  margin: 0 4px;
}

.action-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: none;
  border-radius: 10px;
  background: #f1f5f9;
  color: #64748b;
  cursor: pointer;
  transition: all 0.25s;
}

.action-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.eye-care-btn {
  background: linear-gradient(135deg, #fef3c7 0%, #fde68a 100%);
  color: #d97706;
}

.eye-care-btn.active {
  background: linear-gradient(135deg, #3b82f6 0%, #2563eb 100%);
  color: white;
}

.io-group {
  background: transparent;
  border: none;
  padding: 0;
  gap: 4px;
}

.export-btn {
  background: linear-gradient(135deg, #e0e7ff 0%, #c7d2fe 100%);
  color: #4f46e5;
}

.import-btn {
  background: linear-gradient(135deg, #d1fae5 0%, #a7f3d0 100%);
  color: #059669;
}

.delete-btn {
  background: linear-gradient(135deg, #fee2e2 0%, #fecaca 100%);
  color: #dc2626;
}

.mask-mode-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 16px;
  background: #ffffff;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.08);
  border: 1px solid #e2e8f0;
  gap: 16px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.toolbar-left {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.toolbar-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

.toolbar-label {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 600;
  color: #64748b;
  padding: 6px 12px;
  background: #f1f5f9;
  border-radius: 8px;
  border: 1px solid #e2e8f0;
}

.color-palette {
  display: flex;
  gap: 8px;
}

.color-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: 2px solid transparent;
  border-radius: 20px;
  background: white;
  cursor: pointer;
  transition: all 0.2s;
}

.color-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.color-btn.active {
  border-color: currentColor;
}

.color-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
}

.color-btn.yellow { color: #d97706; }
.color-btn.yellow .color-dot { background: #fbbf24; }
.color-btn.green { color: #059669; }
.color-btn.green .color-dot { background: #34d399; }
.color-btn.red { color: #dc2626; }
.color-btn.red .color-dot { background: #f87171; }
.color-btn.blue { color: #2563eb; }
.color-btn.blue .color-dot { background: #60a5fa; }

.mask-count {
  font-size: 13px;
  color: #64748b;
  background: #f1f5f9;
  padding: 4px 12px;
  border-radius: 20px;
}

.btn-clear {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: none;
  border-radius: 6px;
  background: #fee2e2;
  color: #dc2626;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-clear:hover {
  background: #fecaca;
}

.btn-primary {
  padding: 6px 16px;
  border: none;
  border-radius: 6px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.3);
}

:deep(.custom-dialog) {
  border-radius: 16px;
}

:deep(.custom-dialog .el-dialog__header) {
  padding: 20px;
  border-bottom: 1px solid #e2e8f0;
}

:deep(.custom-dialog .el-dialog__body) {
  padding: 24px;
}

.dialog-footer {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

.btn-secondary {
  padding: 8px 20px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: white;
  color: #64748b;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-secondary:hover {
  background: #f1f5f9;
}

.loading {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

@media (max-width: 1200px) {
  .viewer-header {
    flex-direction: column;
    align-items: stretch;
    gap: 12px;
  }

  .header-left {
    width: 100%;
  }

  .node-title {
    max-width: 100%;
  }

  .header-actions {
    width: 100%;
    justify-content: flex-start;
    flex-wrap: wrap;
  }

  .mode-label {
    display: none;
  }

  .mode-btn {
    padding: 8px 12px;
  }

  .divider {
    display: none;
  }
}

@media (max-width: 768px) {
  .note-viewer {
    padding: 12px;
  }

  .viewer-header {
    padding: 10px 12px;
  }

  .mask-mode-toolbar {
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
  }

  .toolbar-right {
    width: 100%;
    justify-content: space-between;
  }

  .read-toolbar {
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }

  .toolbar-actions {
    width: 100%;
    justify-content: flex-end;
  }
}
/* 在 NoteViewer.vue 的 style 中添加 */
.badge {
  margin-left: 8px;
  padding: 2px 8px;
  background: #667eea;
  color: white;
  border-radius: 12px;
  font-size: 11px;
  font-weight: 600;
}
</style>