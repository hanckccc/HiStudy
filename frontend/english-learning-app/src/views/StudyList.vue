<template>
  <div class="study-list">
    <el-card>
      <template #header>
        <div class="card-header">
          <div class="header-left">
            <span class="title">📚 学习记录</span>
            <el-tag type="info" class="count-tag">共 {{ studies.length }} 条</el-tag>
          </div>
          <el-button type="primary" @click="showAddDialog">
            <el-icon><Plus /></el-icon> 添加记录
          </el-button>
        </div>
      </template>

      <!-- 统计卡片 -->
      <el-row :gutter="20" class="stats-row">
        <el-col :span="8">
          <div class="stat-card">
            <div class="stat-icon">📚</div>
            <div class="stat-info">
              <div class="stat-value">{{ studies.length }}</div>
              <div class="stat-label">总记录数</div>
            </div>
          </div>
        </el-col>
        <el-col :span="8">
          <div class="stat-card">
            <div class="stat-icon">⏱️</div>
            <div class="stat-info">
              <div class="stat-value">{{ totalDuration }}</div>
              <div class="stat-label">总时长(分钟)</div>
            </div>
          </div>
        </el-col>
        <el-col :span="8">
          <div class="stat-card">
            <div class="stat-icon">📅</div>
            <div class="stat-info">
              <div class="stat-value">{{ todayCount }}</div>
              <div class="stat-label">今日记录</div>
            </div>
          </div>
        </el-col>
      </el-row>

      <!-- 记录列表 -->
      <el-timeline class="study-timeline">
        <el-timeline-item
          v-for="study in studies"
          :key="study.id"
          :timestamp="formatDate(study.created_at)"
          :type="getTimelineType(study.created_at)"
        >
          <el-card class="study-card" shadow="hover">
            <template #header>
              <div class="study-header">
                <span class="study-topic">{{ study.topic }}</span>
                <div class="study-actions">
                  <el-tag v-if="study.duration" type="success" size="small">
                    ⏱️ {{ study.duration }} 分钟
                  </el-tag>
                  <el-button
                    link
                    type="danger"
                    size="small"
                    @click="deleteStudy(study)"
                  >
                    <el-icon><Delete /></el-icon>
                  </el-button>
                </div>
              </div>
            </template>
            <div v-if="study.note" class="study-note">
              {{ study.note }}
            </div>
            <div v-else class="study-note empty">
              暂无笔记
            </div>
          </el-card>
        </el-timeline-item>
      </el-timeline>

      <!-- 空状态 -->
      <el-empty v-if="studies.length === 0" description="暂无学习记录">
        <template #image>
          <el-icon :size="60" color="#909399"><Document /></el-icon>
        </template>
        <el-button type="primary" @click="showAddDialog">添加第一条记录</el-button>
      </el-empty>
    </el-card>

    <!-- 添加记录对话框 -->
    <el-dialog
      v-model="dialogVisible"
      title="添加学习记录"
      width="500px"
    >
      <el-form :model="studyForm" label-position="top">
        <el-form-item label="学习主题">
          <el-input
            v-model="studyForm.topic"
            placeholder="例如：英语单词背诵、数学公式复习..."
          />
        </el-form-item>

        <el-form-item label="学习时长（分钟）">
          <el-input-number
            v-model="studyForm.duration"
            :min="1"
            :max="480"
            style="width: 100%"
          />
        </el-form-item>

        <el-form-item label="学习笔记">
          <el-input
            v-model="studyForm.note"
            type="textarea"
            :rows="4"
            placeholder="记录今天的学习心得..."
          />
        </el-form-item>
      </el-form>

      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="addStudy" :loading="saving">
          确定
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, reactive } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Delete, Document } from '@element-plus/icons-vue'
import { studyApi, type Study } from '@/api/localAdapter'

// ==================== 数据 ====================

const studies = ref<Study[]>([])
const dialogVisible = ref(false)
const saving = ref(false)

const studyForm = reactive<{
  topic: string
  duration: number
  note: string
}>({
  topic: '',
  duration: 30,
  note: ''
})

// ==================== 计算属性 ====================

const totalDuration = computed(() => {
  return studies.value.reduce((sum, s) => sum + (s.duration || 0), 0)
})

const todayCount = computed(() => {
  const today = new Date().toDateString()
  return studies.value.filter(s => {
    if (!s.created_at) return false
    return new Date(s.created_at).toDateString() === today
  }).length
})

// ==================== 方法 ====================

// 加载学习记录
async function loadStudies() {
  const res = await studyApi.getAll()
  if (res.success && res.data) {
    studies.value = res.data
  } else {
    ElMessage.error(res.message || '加载学习记录失败')
  }
}

// 显示添加对话框
function showAddDialog() {
  studyForm.topic = ''
  studyForm.duration = 30
  studyForm.note = ''
  dialogVisible.value = true
}

// 添加学习记录
async function addStudy() {
  if (!studyForm.topic.trim()) {
    ElMessage.warning('请输入学习主题')
    return
  }

  saving.value = true
  const res = await studyApi.create({
    topic: studyForm.topic.trim(),
    duration: studyForm.duration,
    note: studyForm.note.trim() || undefined
  })
  saving.value = false

  if (res.success) {
    ElMessage.success('添加成功')
    dialogVisible.value = false
    loadStudies()
  } else {
    ElMessage.error(res.message || '添加失败')
  }
}

// 删除学习记录
async function deleteStudy(study: Study) {
  try {
    await ElMessageBox.confirm(
      `确定要删除学习记录 "${study.topic}" 吗？`,
      '确认删除',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning'
      }
    )

    const res = await studyApi.delete(study.id!)
    if (res.success) {
      ElMessage.success('删除成功')
      loadStudies()
    } else {
      ElMessage.error(res.message || '删除失败')
    }
  } catch {
    // 用户取消
  }
}

// 格式化日期
function formatDate(dateStr?: string): string {
  if (!dateStr) return ''
  const date = new Date(dateStr)
  const now = new Date()
  const isToday = date.toDateString() === now.toDateString()
  
  if (isToday) {
    return `今天 ${date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}`
  }
  
  return date.toLocaleString('zh-CN', {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

// 获取时间线类型
function getTimelineType(dateStr?: string): '' | 'primary' | 'success' {
  if (!dateStr) return ''
  const date = new Date(dateStr)
  const now = new Date()
  return date.toDateString() === now.toDateString() ? 'success' : ''
}

// ==================== 生命周期 ====================

onMounted(() => {
  loadStudies()
})
</script>

<style scoped lang="scss">
.study-list {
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

  .stats-row {
    margin-bottom: 24px;

    .stat-card {
      display: flex;
      align-items: center;
      padding: 16px;
      background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
      border-radius: 8px;
      color: white;

      .stat-icon {
        font-size: 32px;
        margin-right: 12px;
      }

      .stat-info {
        .stat-value {
          font-size: 24px;
          font-weight: bold;
        }

        .stat-label {
          font-size: 12px;
          opacity: 0.9;
        }
      }
    }

    .el-col:nth-child(2) .stat-card {
      background: linear-gradient(135deg, #f093fb 0%, #f5576c 100%);
    }

    .el-col:nth-child(3) .stat-card {
      background: linear-gradient(135deg, #4facfe 0%, #00f2fe 100%);
    }
  }

  .study-timeline {
    padding-left: 12px;

    .study-card {
      :deep(.el-card__header) {
        padding: 12px 16px;
      }

      :deep(.el-card__body) {
        padding: 16px;
      }

      .study-header {
        display: flex;
        justify-content: space-between;
        align-items: center;

        .study-topic {
          font-weight: 500;
          font-size: 14px;
        }

        .study-actions {
          display: flex;
          align-items: center;
          gap: 8px;
        }
      }

      .study-note {
        color: #606266;
        font-size: 13px;
        line-height: 1.6;
        white-space: pre-wrap;

        &.empty {
          color: #909399;
          font-style: italic;
        }
      }
    }
  }
}
</style>
