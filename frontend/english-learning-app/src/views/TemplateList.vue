<template>
  <div class="template-list">
    <el-card>
      <template #header>
        <div class="card-header">
          <div class="header-left">
            <span class="title">📋 计划模板</span>
            <el-tag type="info" class="count-tag">
              共 {{ validTemplates.length }} 个
            </el-tag>
          </div>
          <el-button type="primary" @click="showAddDialog">
            <el-icon><Plus /></el-icon> 添加模板
          </el-button>
        </div>
      </template>

      <!-- 模板列表 -->
      <el-row :gutter="16">
        <el-col
            v-for="template in validTemplates"
            :key="template.id"
            :xs="24"
            :sm="12"
            :md="8"
            :lg="6"
        >
          <el-card
              class="template-card"
              :class="{ disabled: template.disabled }"
              shadow="hover"
          >
            <div class="template-header">
              <div class="template-icon">
                {{ getTemplateIcon(template.taskType) }}
              </div>
              <div class="template-actions">
                <el-button
                    link
                    type="primary"
                    size="small"
                    @click="editTemplate(template)"
                >
                  <el-icon><Edit /></el-icon>
                </el-button>
                <el-button
                    link
                    type="danger"
                    size="small"
                    @click="handleDelete(template)"
                >
                  <el-icon><Delete /></el-icon>
                </el-button>
              </div>
            </div>

            <h4 class="template-name">{{ template.planName }}</h4>
            <p v-if="template.description" class="template-desc">
              {{ template.description }}
            </p>
            <p v-else class="template-desc empty">暂无描述</p>

            <div class="template-meta">
              <el-tag v-if="template.targetValue" size="small" type="info">
                🎯 {{ template.targetValue }}分钟
              </el-tag>
              <el-tag v-if="template.rewardPoints" size="small" type="success">
                🎁 {{ template.rewardPoints }}分
              </el-tag>
              <el-tag
                  :type="template.disabled ? 'danger' : 'success'"
                  size="small"
              >
                {{ template.disabled ? '已禁用' : '启用中' }}
              </el-tag>
            </div>
          </el-card>
        </el-col>
      </el-row>

      <!-- 空状态 -->
      <el-empty v-if="validTemplates.length === 0" description="暂无计划模板">
        <template #image>
          <el-icon :size="60" color="#909399"><Calendar /></el-icon>
        </template>
        <el-button type="primary" @click="showAddDialog">添加第一个模板</el-button>
      </el-empty>
    </el-card>

    <!-- 添加/编辑模板对话框 -->
    <el-dialog
        v-model="dialogVisible"
        :title="isEditing ? '编辑计划模板' : '添加计划模板'"
        width="500px"
    >
      <el-form :model="templateForm" label-position="top">
        <el-form-item label="模板名称" required>
          <el-input
              v-model="templateForm.planName"
              placeholder="例如：每日英语打卡"
          />
        </el-form-item>

        <el-form-item label="描述">
          <el-input
              v-model="templateForm.description"
              type="textarea"
              :rows="2"
              placeholder="模板描述..."
          />
        </el-form-item>

        <el-form-item label="任务类型" required>
          <el-select
              v-model="templateForm.taskType"
              placeholder="选择任务类型"
              style="width: 100%"
          >
            <el-option label="📚 阅读" value="阅读" />
            <el-option label="🎧 听力" value="听力" />
            <el-option label="✍️ 写作" value="写作" />
            <el-option label="🗣️ 口语" value="口语" />
            <el-option label="📝 单词" value="单词" />
            <el-option label="🎯 其他" value="其他" />
          </el-select>
        </el-form-item>

        <el-form-item label="计划频率" required>
          <el-select v-model="templateForm.planFrequency" style="width: 100%">
            <el-option label="每天" value="每天" />
            <el-option label="每周" value="每周" />
            <el-option label="每月" value="每月" />
          </el-select>
        </el-form-item>

        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="目标时长（分钟）" required>
              <el-input-number
                  v-model="templateForm.targetValue"
                  :min="5"
                  :max="180"
                  style="width: 100%"
              />
            </el-form-item>
          </el-col>
          <el-col :span="12">
            <el-form-item label="奖励积分">
              <el-input-number
                  v-model="templateForm.rewardPoints"
                  :min="0"
                  :max="100"
                  style="width: 100%"
              />
            </el-form-item>
          </el-col>
        </el-row>

        <el-row :gutter="16">
          <el-col :span="12">
            <el-form-item label="惩罚积分">
              <el-input-number
                  v-model="templateForm.penaltyPoints"
                  :min="0"
                  :max="100"
                  style="width: 100%"
              />
            </el-form-item>
          </el-col>
        </el-row>

        <el-form-item v-if="isEditing">
          <el-checkbox v-model="templateForm.disabled">
            禁用此模板
          </el-checkbox>
        </el-form-item>
      </el-form>

      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="saveTemplate" :loading="saving">
          {{ isEditing ? '保存' : '添加' }}
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, reactive, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Edit, Delete, Calendar } from '@element-plus/icons-vue'
import { createTemplate, updateTemplate, deleteTemplate, getTemplateList, type PlanTemplate } from '@/api/plan'

// ==================== 数据 ====================

const templates = ref<PlanTemplate[]>([])
const dialogVisible = ref(false)
const saving = ref(false)
const isEditing = ref(false)

// 计算属性：过滤掉无效的模板
const validTemplates = computed(() => {
  if (!Array.isArray(templates.value)) {
    console.error('templates 不是数组:', templates.value)
    return []
  }
  const valid = templates.value.filter(t => {
    const isValid = t && typeof t === 'object' && t.id !== undefined && t.id !== null
    if (!isValid) {
      console.warn('过滤掉无效模板:', t)
    }
    return isValid
  })
  console.log('有效模板数量:', valid.length)
  return valid
})

const templateForm = reactive<PlanTemplate>({
  planName: '',
  description: '',
  taskType: '',
  planFrequency: '每天',
  targetValue: 30,
  rewardPoints: 10,
  penaltyPoints: 0,
  disabled: false
})

// ==================== 方法 ====================

// 获取模板图标
function getTemplateIcon(taskType?: string): string {
  const iconMap: Record<string, string> = {
    '阅读': '📖',
    '听力': '🎧',
    '写作': '✍️',
    '口语': '🗣️',
    '单词': '📝',
    '其他': '📋',
    study: '📚',
    exercise: '💪',
    reading: '📖',
    writing: '✍️',
    other: '🎯'
  }
  return iconMap[taskType || ''] || '📋'
}

// 加载模板列表
async function loadTemplates() {
  console.log('=== 开始加载模板列表 ===')
  try {
    const data = await getTemplateList()
    console.log('API 返回的原始数据:', data)
    console.log('数据类型:', typeof data)
    console.log('是否是数组:', Array.isArray(data))

    // 处理各种可能的返回格式
    let templateArray: PlanTemplate[] = []

    if (Array.isArray(data)) {
      templateArray = data
    } else if (data && typeof data === 'object') {
      // 可能是 { success: true, data: [...] } 格式
      if ('data' in data && Array.isArray(data.data)) {
        templateArray = data.data
      } else if ('success' in data && !data.success) {
        ElMessage.error(data.message || '获取数据失败')
        templateArray = []
      } else {
        console.error('无法识别的数据格式:', data)
        templateArray = []
      }
    } else {
      console.error('返回的数据不是数组或对象:', data)
      templateArray = []
    }

    // 过滤并验证数据
    templates.value = templateArray.map((item, index) => {
      console.log(`处理第 ${index} 项:`, item)
      if (!item || typeof item !== 'object') {
        console.warn(`第 ${index} 项无效:`, item)
        return null as any
      }
      // 确保所有必要字段都存在
      return {
        id: item.id,
        planName: item.planName || '未命名',
        taskType: item.taskType || '其他',
        planFrequency: item.planFrequency || '每天',
        targetValue: item.targetValue || 30,
        rewardPoints: item.rewardPoints || 0,
        penaltyPoints: item.penaltyPoints || 0,
        description: item.description || '',
        disabled: item.disabled || false,
        createdAt: item.createdAt,
        updatedAt: item.updatedAt
      }
    }).filter(t => t !== null)

    console.log('处理后的模板列表:', templates.value)
    console.log('有效模板数量:', templates.value.length)
  } catch (error) {
    console.error('加载模板失败:', error)
    ElMessage.error('加载模板失败: ' + error)
    templates.value = []
  }
  console.log('=== 加载模板列表结束 ===')
}

// 显示添加对话框
function showAddDialog() {
  isEditing.value = false
  Object.assign(templateForm, {
    id: undefined,
    planName: '',
    description: '',
    taskType: '',
    planFrequency: '每天',
    targetValue: 30,
    rewardPoints: 10,
    penaltyPoints: 0,
    disabled: false
  })
  dialogVisible.value = true
}

// 编辑模板
function editTemplate(template: PlanTemplate) {
  if (!template || !template.id) {
    ElMessage.warning('无效的模板数据')
    return
  }
  isEditing.value = true
  Object.assign(templateForm, template)
  dialogVisible.value = true
}

// 保存模板
async function saveTemplate() {
  if (!templateForm.planName.trim()) {
    ElMessage.warning('请输入模板名称')
    return
  }

  saving.value = true

  try {
    if (isEditing.value && templateForm.id) {
      // 更新
      console.log('更新模板:', templateForm.id, templateForm)
      await updateTemplate(templateForm.id, {
        planName: templateForm.planName.trim(),
        description: templateForm.description?.trim(),
        taskType: templateForm.taskType,
        planFrequency: templateForm.planFrequency,
        targetValue: templateForm.targetValue,
        rewardPoints: templateForm.rewardPoints,
        penaltyPoints: templateForm.penaltyPoints,
        disabled: templateForm.disabled
      })
      ElMessage.success('更新成功')
    } else {
      // 创建
      const templateData = {
        planName: templateForm.planName.trim(),
        description: templateForm.description?.trim(),
        taskType: templateForm.taskType,
        planFrequency: templateForm.planFrequency,
        targetValue: templateForm.targetValue,
        rewardPoints: templateForm.rewardPoints,
        penaltyPoints: templateForm.penaltyPoints,
        disabled: templateForm.disabled
      }
      console.log('创建模板:', templateData)
      const id = await createTemplate(templateData)
      console.log('创建成功，返回 ID:', id)
      ElMessage.success('添加成功')
    }

    dialogVisible.value = false
    await loadTemplates()
  } catch (error) {
    console.error('保存失败:', error)
    ElMessage.error('保存失败: ' + error)
  } finally {
    saving.value = false
  }
}

// 删除模板
async function handleDelete(template: PlanTemplate) {
  if (!template || !template.id) {
    ElMessage.warning('无效的模板数据')
    return
  }

  try {
    await ElMessageBox.confirm(
        `确定要删除模板 "${template.planName}" 吗？`,
        '确认删除',
        {
          confirmButtonText: '确定',
          cancelButtonText: '取消',
          type: 'warning'
        }
    )

    await deleteTemplate(template.id)
    ElMessage.success('删除成功')
    await loadTemplates()
  } catch (e) {
    if (e !== 'cancel') {
      console.error('删除失败:', e)
      ElMessage.error('删除失败: ' + e)
    }
  }
}

// ==================== 生命周期 ====================

onMounted(() => {
  console.log('TemplateList 组件挂载')
  loadTemplates()
})
</script>

<style scoped lang="scss">
.template-list {
  padding: 20px;

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;

    .header-left {
      display: flex;
      align-items: center;
      gap: 12px;

      .title {
        font-size: 16px;
        font-weight: bold;
      }

      .count-tag {
        font-size: 12px;
      }
    }
  }

  .template-card {
    margin-bottom: 16px;
    transition: all 0.3s;

    &:hover {
      transform: translateY(-2px);
    }

    &.disabled {
      opacity: 0.6;
      background-color: #f5f7fa;
    }

    :deep(.el-card__body) {
      padding: 16px;
    }

    .template-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: 12px;

      .template-icon {
        font-size: 32px;
      }

      .template-actions {
        display: flex;
        gap: 4px;
      }
    }

    .template-name {
      margin: 0 0 8px;
      font-size: 15px;
      font-weight: 600;
      color: #303133;
    }

    .template-desc {
      margin: 0 0 12px;
      font-size: 13px;
      color: #606266;
      line-height: 1.5;
      min-height: 20px;

      &.empty {
        color: #909399;
        font-style: italic;
      }
    }

    .template-meta {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
    }
  }
}
</style>