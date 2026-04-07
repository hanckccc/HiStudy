<template>
  <div class="study-timeline">
    <div class="timeline-header">
      <h3>📅 学习历程</h3>
      <div class="timeline-stats">
        <el-tag type="success">总学习 {{ totalDays }} 天</el-tag>
        <el-tag type="primary">笔记 {{ totalNotes }} 篇</el-tag>
        <el-tag type="warning">计划 {{ totalPlans }} 个</el-tag>
      </div>
    </div>

    <!-- 里程碑概览 -->
    <div class="milestone-section">
      <h4>🏆 学习里程碑</h4>
      <div class="milestone-list">
        <div
          v-for="milestone in milestones"
          :key="milestone.id"
          class="milestone-item"
          :class="{ achieved: milestone.achieved }"
        >
          <div class="milestone-icon">{{ milestone.icon }}</div>
          <div class="milestone-info">
            <div class="milestone-title">{{ milestone.title }}</div>
            <div class="milestone-desc">{{ milestone.description }}</div>
          </div>
          <el-tag v-if="milestone.achieved" type="success" size="small">已达成</el-tag>
          <el-tag v-else type="info" size="small">未达成</el-tag>
        </div>
      </div>
    </div>

    <!-- 时间轴 -->
    <div class="timeline-section">
      <h4>📖 学习足迹</h4>
      <el-timeline class="timeline-list">
        <el-timeline-item
          v-for="item in timelineItems"
          :key="item.id"
          :type="item.type"
          :color="item.color"
          :timestamp="item.date"
          :size="item.size"
        >
          <el-card class="timeline-card" shadow="hover">
            <template #header>
              <div class="card-header">
                <span class="item-icon">{{ item.icon }}</span>
                <span class="item-title">{{ item.title }}</span>
                <el-tag :type="item.tagType" size="small">{{ item.tag }}</el-tag>
              </div>
            </template>
            <div class="item-content">
              <p v-if="item.content" class="content-preview">{{ item.content }}</p>
              <div v-if="item.highlights && item.highlights.length > 0" class="highlights-tags">
                <el-tag
                  v-for="(h, idx) in item.highlights.slice(0, 3)"
                  :key="idx"
                  :type="getHighlightTagType(h.color)"
                  size="small"
                  class="highlight-mini"
                >
                  {{ h.text.substring(0, 15) }}{{ h.text.length > 15 ? '...' : '' }}
                </el-tag>
                <span v-if="item.highlights.length > 3" class="more-highlights">
                  +{{ item.highlights.length - 3 }}
                </span>
              </div>
            </div>
            <div class="item-footer">
              <span class="study-duration" v-if="item.duration">
                ⏱️ {{ item.duration }} 分钟
              </span>
              <el-button
                link
                type="primary"
                size="small"
                @click="viewDetail(item)"
              >
                查看详情
              </el-button>
            </div>
          </el-card>
        </el-timeline-item>
      </el-timeline>

      <!-- 空状态 -->
      <el-empty v-if="timelineItems.length === 0" description="暂无学习记录">
        <template #image>
          <el-icon :size="60" color="#909399"><Calendar /></el-icon>
        </template>
        <p>开始学习，创建你的第一条笔记吧！</p>
      </el-empty>
    </div>

    <!-- 详情对话框 -->
    <el-dialog
      v-model="detailVisible"
      :title="selectedItem?.title"
      width="600px"
    >
      <div v-if="selectedItem" class="detail-content">
        <div class="detail-meta">
          <el-tag :type="selectedItem.tagType">{{ selectedItem.tag }}</el-tag>
          <span class="detail-date">{{ selectedItem.date }}</span>
        </div>
        <div class="detail-body">
          <p v-if="selectedItem.content">{{ selectedItem.content }}</p>
          <div v-if="selectedItem.highlights && selectedItem.highlights.length > 0" class="detail-highlights">
            <h5>🎯 重难点标记</h5>
            <div
              v-for="(h, idx) in selectedItem.highlights"
              :key="idx"
              class="highlight-detail-item"
              :class="'color-' + h.color"
            >
              <span class="highlight-text">{{ h.text }}</span>
              <el-tag :type="getHighlightTagType(h.color)" size="small">
                {{ getDifficultyLabel(h.color) }}
              </el-tag>
            </div>
          </div>
        </div>
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Calendar } from '@element-plus/icons-vue'
import type { TreeNode, Highlight } from '@/stores/treeStore'

interface TimelineItem {
  id: string
  title: string
  content?: string
  date: string
  type: 'primary' | 'success' | 'warning' | 'info'
  color?: string
  size?: 'large' | 'normal'
  icon: string
  tag: string
  tagType: 'success' | 'primary' | 'warning' | 'info'
  highlights?: Highlight[]
  duration?: number
  nodeId?: number
}

interface Milestone {
  id: string
  title: string
  description: string
  icon: string
  achieved: boolean
  condition: number
}

const props = defineProps<{
  nodes: TreeNode[]
}>()

const detailVisible = ref(false)
const selectedItem = ref<TimelineItem | null>(null)

// 计算统计数据
const totalDays = computed(() => {
  const dates = new Set<string>()
  props.nodes.forEach(node => {
    if (node.createdAt) {
      dates.add(new Date(node.createdAt).toDateString())
    }
  })
  return dates.size
})

const totalNotes = computed(() => {
  return props.nodes.filter(n => n.type === 'note').length
})

const totalPlans = computed(() => {
  return props.nodes.filter(n => n.type === 'template').length
})

// 里程碑数据
const milestones = computed<Milestone[]>(() => {
  const noteCount = totalNotes.value
  const planCount = totalPlans.value
  const dayCount = totalDays.value

  return [
    {
      id: 'first-note',
      title: '初识笔记',
      description: '创建第一篇学习笔记',
      icon: '📝',
      achieved: noteCount >= 1,
      condition: 1
    },
    {
      id: 'note-master',
      title: '笔记达人',
      description: '创建 10 篇学习笔记',
      icon: '📚',
      achieved: noteCount >= 10,
      condition: 10
    },
    {
      id: 'first-plan',
      title: '计划开始',
      description: '创建第一个学习计划',
      icon: '📋',
      achieved: planCount >= 1,
      condition: 1
    },
    {
      id: 'plan-master',
      title: '计划专家',
      description: '创建 5 个学习计划',
      icon: '🎯',
      achieved: planCount >= 5,
      condition: 5
    },
    {
      id: 'week-streak',
      title: '坚持一周',
      description: '连续学习 7 天',
      icon: '🔥',
      achieved: dayCount >= 7,
      condition: 7
    },
    {
      id: 'month-streak',
      title: '坚持一月',
      description: '连续学习 30 天',
      icon: '🌟',
      achieved: dayCount >= 30,
      condition: 30
    }
  ]
})

// 时间轴数据
const timelineItems = computed<TimelineItem[]>(() => {
  const items: TimelineItem[] = []

  // 收集所有节点
  const collectNodes = (nodes: TreeNode[], parentName?: string) => {
    nodes.forEach(node => {
      if (node.createdAt) {
        const isNote = node.type === 'note'
        const isTemplate = node.type === 'template'
        const isFolder = node.type === 'folder'

        if (isNote || isTemplate) {
          items.push({
            id: String(node.id),
            title: node.name,
            content: node.content || node.businessData?.description,
            date: formatDate(node.createdAt),
            type: isNote ? 'success' : 'primary',
            color: isNote ? '#67c23a' : '#409eff',
            size: isNote ? 'normal' : 'large',
            icon: isNote ? '📝' : '📋',
            tag: isNote ? '笔记' : '学习计划',
            tagType: isNote ? 'success' : 'primary',
            highlights: node.highlightsData || node.highlights,
            duration: node.businessData?.targetValue,
            nodeId: node.id
          })
        }
      }

      if (node.children) {
        collectNodes(node.children, node.name)
      }
    })
  }

  collectNodes(props.nodes)

  // 按日期排序（最新的在前）
  return items.sort((a, b) => {
    return new Date(b.date).getTime() - new Date(a.date).getTime()
  })
})

// 格式化日期
function formatDate(dateStr: string): string {
  const date = new Date(dateStr)
  const now = new Date()
  const isToday = date.toDateString() === now.toDateString()
  const isYesterday = new Date(now.getTime() - 86400000).toDateString() === date.toDateString()

  if (isToday) {
    return `今天 ${date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}`
  }
  if (isYesterday) {
    return `昨天 ${date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}`
  }

  return date.toLocaleString('zh-CN', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit'
  })
}

// 获取高亮标签类型
function getHighlightTagType(color?: string): 'success' | 'warning' | 'danger' | 'info' {
  const map: Record<string, 'success' | 'warning' | 'danger' | 'info'> = {
    yellow: 'warning',
    green: 'success',
    red: 'danger',
    blue: 'info'
  }
  return map[color || ''] || 'info'
}

// 获取难度标签
function getDifficultyLabel(color?: string): string {
  const map: Record<string, string> = {
    yellow: '基础',
    green: '进阶',
    red: '难点',
    blue: '自定义'
  }
  return map[color || ''] || '其他'
}

// 查看详情
function viewDetail(item: TimelineItem) {
  selectedItem.value = item
  detailVisible.value = true
}
</script>

<style scoped lang="scss">
.study-timeline {
  padding: 20px;
  height: 100%;
  overflow-y: auto;

  .timeline-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 24px;
    padding-bottom: 16px;
    border-bottom: 1px solid #ebeef5;

    h3 {
      margin: 0;
      font-size: 18px;
      color: #303133;
    }

    .timeline-stats {
      display: flex;
      gap: 8px;
    }
  }

  .milestone-section {
    margin-bottom: 32px;

    h4 {
      margin: 0 0 16px 0;
      font-size: 16px;
      color: #303133;
    }

    .milestone-list {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
      gap: 12px;
    }

    .milestone-item {
      display: flex;
      align-items: center;
      gap: 12px;
      padding: 16px;
      background: #f5f7fa;
      border-radius: 8px;
      opacity: 0.6;
      transition: all 0.3s;

      &.achieved {
        opacity: 1;
        background: linear-gradient(135deg, #f0f9ff 0%, #e0f2fe 100%);
        border: 1px solid #bae6fd;
      }

      .milestone-icon {
        font-size: 32px;
      }

      .milestone-info {
        flex: 1;

        .milestone-title {
          font-weight: 600;
          color: #303133;
          margin-bottom: 4px;
        }

        .milestone-desc {
          font-size: 12px;
          color: #909399;
        }
      }
    }
  }

  .timeline-section {
    h4 {
      margin: 0 0 16px 0;
      font-size: 16px;
      color: #303133;
    }

    .timeline-list {
      padding-left: 8px;
    }

    .timeline-card {
      :deep(.el-card__header) {
        padding: 12px 16px;
      }

      :deep(.el-card__body) {
        padding: 16px;
      }

      .card-header {
        display: flex;
        align-items: center;
        gap: 8px;

        .item-icon {
          font-size: 20px;
        }

        .item-title {
          flex: 1;
          font-weight: 500;
          color: #303133;
        }
      }

      .item-content {
        .content-preview {
          margin: 0 0 12px 0;
          color: #606266;
          font-size: 14px;
          line-height: 1.6;
          display: -webkit-box;
          -webkit-line-clamp: 3;
          -webkit-box-orient: vertical;
          overflow: hidden;
        }

        .highlights-tags {
          display: flex;
          flex-wrap: wrap;
          gap: 6px;
          align-items: center;

          .highlight-mini {
            max-width: 150px;
            overflow: hidden;
            text-overflow: ellipsis;
          }

          .more-highlights {
            font-size: 12px;
            color: #909399;
          }
        }
      }

      .item-footer {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-top: 12px;
        padding-top: 12px;
        border-top: 1px solid #ebeef5;

        .study-duration {
          font-size: 13px;
          color: #909399;
        }
      }
    }
  }

  .detail-content {
    .detail-meta {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: 16px;
      padding-bottom: 16px;
      border-bottom: 1px solid #ebeef5;

      .detail-date {
        color: #909399;
        font-size: 14px;
      }
    }

    .detail-body {
      p {
        margin: 0 0 16px 0;
        line-height: 1.8;
        color: #303133;
        white-space: pre-wrap;
      }

      .detail-highlights {
        h5 {
          margin: 0 0 12px 0;
          color: #303133;
        }

        .highlight-detail-item {
          display: flex;
          justify-content: space-between;
          align-items: center;
          padding: 12px;
          margin-bottom: 8px;
          background: #f5f7fa;
          border-radius: 6px;
          border-left: 3px solid;

          &.color-yellow { border-left-color: #ffc107; }
          &.color-green { border-left-color: #4caf50; }
          &.color-red { border-left-color: #f44336; }
          &.color-blue { border-left-color: #2196f3; }

          .highlight-text {
            flex: 1;
            color: #303133;
          }
        }
      }
    }
  }
}
</style>
