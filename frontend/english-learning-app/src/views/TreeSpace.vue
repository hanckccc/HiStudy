<template>
  <div class="tree-space" :class="{ 'eye-care': settingsStore.eyeCareMode }">
    <TreeSidebar
        :nodes="treeStore.treeData"
        :active-id="treeStore.activeNodeId"
        :loading="treeStore.loading"
        @select="handleSelect"
        @toggle="handleToggle"
        @add-command="handleAddCommand"
    />

    <div class="main-area">
      <ContentContainer
          ref="contentContainerRef"
          :node="treeStore.activeNode"
          @update:node="handleNodeUpdate"
          @delete="handleDelete"
          @select="handleSelect"
          @start-timer="showTimer = true"
          @edit-template="handleEditTemplate"
      />
    </div>

    <!-- 关键修复：只保留 HighlightPanel 实际支持的 props 和 events -->
    <HighlightPanel
        v-if="treeStore.activeNode?.nodeType === 'note'"
        :node-id="treeStore.activeNode.id"
        :note-content="treeStore.activeNode.content"
        :note-title="treeStore.activeNode.name"
        @highlights-changed="onHighlightsChanged"
        @generate="handleGenerateDocument"
        @start-review="openReviewSession"
    />

    <!-- 对话框组件保持不变 -->
    <el-dialog v-model="showSimpleDialog" :title="'新建' + simpleTypeText" width="400px">
      <el-form>
        <el-form-item label="名称">
          <el-input v-model="simpleForm.name" placeholder="请输入名称" />
        </el-form-item>
        <el-form-item v-if="simpleType === 'note'" label="内容">
          <el-input v-model="simpleForm.content" type="textarea" :rows="4" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showSimpleDialog = false">取消</el-button>
        <el-button type="primary" @click="confirmSimpleAdd" :loading="saving">
          创建
        </el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showTemplateDialog" title="新建学习计划" width="700px">
      <PlanTemplateForm
          v-if="showTemplateDialog"
          :edit-mode="false"
          :parent-id="treeStore.activeNode?.nodeType === 'folder' ? treeStore.activeNode.id : undefined"
          @success="onTemplateCreated"
          @close="showTemplateDialog = false"
      />
    </el-dialog>

    <el-dialog v-model="showEditTemplate" title="编辑学习计划" width="700px">
      <PlanTemplateForm
          v-if="showEditTemplate && currentEditTemplate"
          :edit-mode="true"
          :template-data="currentEditTemplate"
          @success="onTemplateUpdated"
          @close="showEditTemplate = false"
      />
    </el-dialog>

    <StudyTimer
        v-model:visible="showTimer"
        :template="treeStore.activeNode"
        @complete="onTimerComplete"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';

import { useTreeStore } from '@/stores/tree/useTreeStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { TreeNode } from '@/api/types';
import { exportDocument, downloadExport } from '@/document';

import TreeSidebar from '@/components/tree/TreeSidebar.vue';
import ContentContainer from '@/components/content/ContentContainer.vue';
import HighlightPanel from '@/components/tree/HighlightPanel.vue';
import StudyTimer from '@/components/tree/StudyTimer.vue';
import PlanTemplateForm from '@/components/PlanTemplate.vue';

const treeStore = useTreeStore();
const settingsStore = useSettingsStore();

// ==================== 新增：引用 ContentContainer 实例（关键修复）====================
const contentContainerRef = ref<InstanceType<typeof ContentContainer> | null>(null);

// 对话框状态
const showSimpleDialog = ref(false);
const showTemplateDialog = ref(false);
const showEditTemplate = ref(false);
const showTimer = ref(false);
const saving = ref(false);
const currentEditTemplate = ref(null);

// 简单表单
const simpleType = ref<'folder' | 'note'>('note');
const simpleForm = ref({ name: '', content: '' });

const simpleTypeText = computed(() => ({
  folder: '文件夹',
  note: '普通笔记'
}[simpleType.value]));
// 新增：打开复习会话
function openReviewSession() {
  // 可以打开 FloatingMini 或跳转到复习页面
  showTimer.value = true  // 或者使用专门的复习组件
}
onMounted(() => {
  treeStore.initializeTree();
});

// ==================== 新增：处理高亮变化事件（关键修复）====================
/**
 * 高亮数据变化时（删除/批量删除/转换卡片后）
 * 通知 ContentContainer 刷新 NoteViewer 的高亮显示
 */
function onHighlightsChanged() {
  console.log('[TreeSpace] 收到 highlights-changed，通知 ContentContainer 刷新');
  contentContainerRef.value?.refreshNoteHighlights();
}

// ==================== 原有方法全部保留 ====================

function handleSelect(node: TreeNode) {
  treeStore.setActiveNode(node.id);
}

function handleEditTemplate() {
  const node = treeStore.activeNode;
  if (!node?.refId) {
    ElMessage.warning('无法编辑该计划：缺少 refId');
    return;
  }

  const rawData = node.businessData || {};

  currentEditTemplate.value = {
    id: node.refId,
    planName: rawData.plan_name || rawData.planName || node.name || '',
    taskType: rawData.task_type || rawData.taskType || '阅读',
    planFrequency: rawData.plan_frequency || rawData.planFrequency || '每天',
    targetValue: rawData.target_value || rawData.targetValue || 30,
    rewardPoints: rawData.reward_points || rawData.rewardPoints || 0,
    penaltyPoints: rawData.penalty_points || rawData.penaltyPoints || 0,
    description: rawData.description || '',
    disabled: rawData.disabled || false
  };

  showEditTemplate.value = true;
}

async function handleToggle(node: TreeNode) {
  treeStore.toggleNodeCollapse(node.id);
}

async function handleNodeUpdate(updatedNode: TreeNode) {
  // 节点已更新
}

function handleAddCommand(command: string) {
  switch (command) {
    case 'folder':
    case 'note':
      simpleType.value = command;
      simpleForm.value = { name: '', content: '' };
      showSimpleDialog.value = true;
      break;
    case 'template':
      showTemplateDialog.value = true;
      break;
  }
}

async function confirmSimpleAdd() {
  if (!simpleForm.value.name.trim()) {
    ElMessage.warning('请输入名称');
    return;
  }

  saving.value = true;
  try {
    const parentId = treeStore.activeNode?.nodeType === 'folder'
        ? treeStore.activeNode.id
        : undefined;

    const newNode = await treeStore.createNewNode(
        simpleType.value,
        simpleForm.value.name,
        parentId,
        {
          content: simpleType.value === 'note' ? simpleForm.value.content : undefined
        }
    );

    showSimpleDialog.value = false;
    await treeStore.initializeTree();

    if (newNode?.id) {
      treeStore.setActiveNode(newNode.id);
    }

    ElMessage.success('创建成功');
  } catch (error) {
    // 根据错误类型显示不同提示
    if (error?.message?.includes('必须指定父文件夹')) {
      ElMessage.warning('请先选中一个文件夹，或先创建一个文件夹');
    } else {
      ElMessage.error('创建失败');
    }
  } finally {
    saving.value = false;
  }
}

async function handleDelete() {
  if (!treeStore.activeNode) return;

  try {
    await ElMessageBox.confirm('确定要删除这个节点吗？', '确认删除', {
      type: 'warning'
    });

    await treeStore.deleteNode(treeStore.activeNode.id);
    ElMessage.success('删除成功');
  } catch (error) {
    if (error !== 'cancel') {
      ElMessage.error('删除失败');
    }
  }
}

async function handleGenerateDocument({ format, title }: { format: 'pdf' | 'word'; title: string }) {
  if (!treeStore.activeNode) return;

  try {
    const result = await exportDocument(format, {
      title,
      content: treeStore.activeNode.content,
      highlights: treeStore.activeNode.highlightsData.map(h => ({
        text: h.text,
        color: h.color
      })) || []
    });

    downloadExport(result);
    ElMessage.success('生成成功');
  } catch (error: any) {
    ElMessage.error('生成失败: ' + error.message);
  }
}

async function onTemplateCreated(node: any) {
  showTemplateDialog.value = false;
  await treeStore.initializeTree();
  treeStore.setActiveNode(node.id);
  ElMessage.success('学习计划创建成功');
}

async function onTemplateUpdated() {
  showEditTemplate.value = false;
  await treeStore.initializeTree();
  ElMessage.success('更新成功');
}

function onTimerComplete(data: any) {
  console.log('学习完成:', data);
  treeStore.initializeTree();
}
</script>

<style scoped>
.tree-space {
  display: flex;
  height: 100%;
  overflow: hidden;
  background: #f5f7fa;
}

.main-area {
  flex: 1;
  overflow: auto;
  min-width: 0;
  padding: 16px;
}

.tree-space.eye-care {
  filter: sepia(10%) saturate(90%);
}

.tree-space.eye-care .main-area {
  background: #f5f2e8;
}
</style>