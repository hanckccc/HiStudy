<!-- src/components/PlanTemplate.vue -->
<template>
  <el-form :model="form" label-position="top" class="plan-form">
    <el-row :gutter="20">
      <el-col :span="12">
        <el-form-item label="计划名称" required>
          <el-input v-model="form.planName" placeholder="例如：每日英语学习" />
        </el-form-item>
      </el-col>
      <el-col :span="12">
        <el-form-item label="任务类型" required>
          <el-select v-model="form.taskType" placeholder="选择任务类型" style="width: 100%">
            <el-option label="阅读" value="阅读" />
            <el-option label="听力" value="听力" />
            <el-option label="写作" value="写作" />
            <el-option label="口语" value="口语" />
            <el-option label="单词" value="单词" />
            <el-option label="其他" value="其他" />
          </el-select>
        </el-form-item>
      </el-col>
    </el-row>

    <el-row :gutter="20">
      <el-col :span="12">
        <el-form-item label="计划频率" required>
          <el-select v-model="form.planFrequency" placeholder="选择频率" style="width: 100%">
            <el-option label="每天" value="每天" />
            <el-option label="每周" value="每周" />
            <el-option label="每月" value="每月" />
          </el-select>
        </el-form-item>
      </el-col>
      <el-col :span="12">
        <el-form-item label="目标时长（分钟）" required>
          <el-input-number v-model="form.targetValue" :min="5" :max="180" style="width: 100%" />
        </el-form-item>
      </el-col>
    </el-row>

    <el-row :gutter="20">
      <el-col :span="12">
        <el-form-item label="奖励积分">
          <el-input-number v-model="form.rewardPoints" :min="0" :max="100" style="width: 100%" />
        </el-form-item>
      </el-col>
      <el-col :span="12">
        <el-form-item label="惩罚积分">
          <el-input-number v-model="form.penaltyPoints" :min="0" :max="100" style="width: 100%" />
        </el-form-item>
      </el-col>
    </el-row>

    <el-form-item label="计划描述">
      <el-input
          v-model="form.description"
          type="textarea"
          :rows="3"
          placeholder="描述一下这个学习计划..."
      />
    </el-form-item>

    <el-form-item v-if="editMode">
      <el-checkbox v-model="form.disabled">禁用此计划</el-checkbox>
    </el-form-item>

    <div class="form-actions">
      <el-button @click="handleClose">取消</el-button>
      <el-button type="primary" @click="handleSubmit" :loading="submitting">
        {{ editMode ? '保存' : '创建' }}
      </el-button>
    </div>
  </el-form>
</template>

<!-- src/components/PlanTemplate.vue -->
<script setup lang="ts">
import { ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { createTemplate, updateTemplate } from '@/api/plan'
import { useTreeStore } from '@/stores/tree/useTreeStore'

const props = defineProps<{
  editMode: boolean
  templateData: any | null
  parentId?: number | string
}>()

const emit = defineEmits<{
  'success': [node: any]
  'close': []
}>()

const treeStore = useTreeStore()
const submitting = ref(false)

const form = ref({
  planName: '',
  taskType: '阅读',
  planFrequency: '每天',
  targetValue: 30,
  rewardPoints: 10,
  penaltyPoints: 0,
  description: '',
  disabled: false
})

const DEFAULT_FORM = {
  planName: '',
  taskType: '阅读',
  planFrequency: '每天',
  targetValue: 30,
  rewardPoints: 10,
  penaltyPoints: 0,
  description: '',
  disabled: false
};

watch(() => props.templateData, (newVal) => {
  console.log('[PlanTemplate] templateData 变化:', newVal);

  if (newVal && props.editMode) {
    form.value = {
      id: newVal.id,
      planName: newVal.planName || '',
      taskType: newVal.taskType || '阅读',
      planFrequency: newVal.planFrequency || '每天',
      targetValue: newVal.targetValue ?? 30,
      rewardPoints: newVal.rewardPoints ?? 10,
      penaltyPoints: newVal.penaltyPoints ?? 0,
      description: newVal.description || '',
      disabled: newVal.disabled || false
    };
    console.log('[PlanTemplate] 表单已填充:', form.value);
  } else {
    form.value = { ...DEFAULT_FORM };
  }
}, { immediate: true, deep: true });

// 新增：新建模式时强制重置
watch(() => props.editMode, (isEdit) => {
  if (!isEdit) {
    form.value = { ...DEFAULT_FORM };
  }
}, { immediate: true });
/**
 * 关键修复：将 camelCase 转换为 snake_case 以适配 Rust 后端
 */
function convertToSnakeCase(data: any): any {
  return {
    plan_name: data.planName,
    task_type: data.taskType,
    plan_frequency: data.planFrequency,
    target_value: data.targetValue,
    reward_points: data.rewardPoints,
    penalty_points: data.penaltyPoints,
    description: data.description,
    disabled: data.disabled
  }
}

async function handleSubmit() {
  console.log('[PlanTemplate] ========== 提交开始 ==========')
  console.log('[PlanTemplate] props.parentId:', props.parentId, '类型:', typeof props.parentId)

  if (!form.value.planName.trim()) {
    ElMessage.warning('请输入计划名称')
    return
  }

  // 获取有效的 parentId
  let targetParentId = props.parentId

  if (!targetParentId && treeStore.activeNode) {
    if (treeStore.activeNode.nodeType === 'folder') {
      targetParentId = treeStore.activeNode.id
      console.log('[PlanTemplate] 从 activeNode 获取 parentId:', targetParentId)
    } else if (treeStore.activeNode.parentId) {
      targetParentId = treeStore.activeNode.parentId
      console.log('[PlanTemplate] 从 activeNode.parentId 获取:', targetParentId)
    }
  }

  console.log('[PlanTemplate] 最终 targetParentId:', targetParentId)

  if (!targetParentId) {
    ElMessage.warning('请先选择一个父文件夹（在左侧树中点击文件夹）')
    return
  }

  submitting.value = true

  try {
    if (props.editMode && form.value.id) {
      await handleUpdate()
    } else {
      await handleCreate(targetParentId)
    }
  } catch (error) {
    console.error('[PlanTemplate] 提交失败:', error)
    ElMessage.error('提交失败: ' + error)
  } finally {
    submitting.value = false
  }
}

async function handleCreate(targetParentId: number | string) {
  console.log('[PlanTemplate] 创建模式, targetParentId:', targetParentId)

  // 关键修复：转换为 snake_case 格式
  const templateData = convertToSnakeCase(form.value)

  console.log('[PlanTemplate] 转换后的模板数据:', templateData)

  try {
    const newNode = await treeStore.createNewNode(
        'template',
        form.value.planName.trim(),  // 名称保持原样
        targetParentId,
        {
          content: form.value.description?.trim(),
          businessData: {
            type: 'plan_template',
            // 关键修复：传递 snake_case 格式的数据
            data: templateData
          }
        }
    )

    console.log('[PlanTemplate] 创建成功:', newNode)
    ElMessage.success('学习计划创建成功')
    form.value = { ...DEFAULT_FORM };  // 新增：重置表单
    emit('success', newNode)
    handleClose()

  } catch (error: any) {
    console.error('[PlanTemplate] 创建失败:', error)
    throw error
  }
}

async function handleUpdate() {
  console.log('[PlanTemplate] 更新模式, id:', form.value.id)

  // 更新时也使用 snake_case
  const updateData = {
    planName: form.value.planName,
    taskType: form.value.taskType,
    planFrequency: form.value.planFrequency,
    targetValue: form.value.targetValue,
    rewardPoints: form.value.rewardPoints,
    penaltyPoints: form.value.penaltyPoints,
    description: form.value.description,
    disabled: form.value.disabled
  }


  const result = await updateTemplate(form.value.id, updateData)

  // 同步更新 store
  if (treeStore.activeNode) {
    treeStore.activeNode.businessData = { ...form.value }
    // @ts-ignore
    treeStore.activeNode._needReloadPlan = true
  }

  ElMessage.success('更新成功')
  emit('success', form.value)
  handleClose()
}

function handleClose() {
  emit('close')
}
</script>

<style scoped>
.plan-form {
  padding: 20px;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 20px;
}
</style>