<!-- src/views/DashboardView.vue - 极简优化版本 -->
<template>
  <div class="dashboard-view">
    <!-- 动态背景 -->
    <div class="ambient-bg">
      <div class="gradient-orb orb-1"></div>
      <div class="gradient-orb orb-2"></div>
      <div class="gradient-orb orb-3"></div>
    </div>

    <!-- 页面标题 -->
    <div class="dashboard-header">
      <div class="title-wrapper">
        <h1 class="page-title">
          <span class="title-icon">
            <el-icon><DataLine /></el-icon>
          </span>
          <span class="title-text">数据仪表盘</span>
        </h1>
        <p class="page-subtitle">追踪你的每一次专注</p>
      </div>
      <div class="date-display">
        <div class="date-day">{{ currentDay }}</div>
        <div class="date-month">{{ currentMonth }}</div>
      </div>
    </div>

    <!-- 核心统计卡片 -->
    <div class="stats-grid">
      <!-- 笔记数 -->
      <div class="stat-card" :class="{ 'animate-in': mounted }" style="--delay: 0.1s">
        <div class="stat-glow" style="--glow-color: #409EFF"></div>
        <div class="stat-content">
          <div class="stat-icon-wrap" style="--icon-bg: rgba(64, 158, 255, 0.15); --icon-color: #409EFF">
            <el-icon><Document /></el-icon>
          </div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.noteCount }}</div>
            <div class="stat-label">笔记总数</div>
          </div>
        </div>
        <div class="stat-decoration"></div>
      </div>

      <!-- 计划数 -->
      <div class="stat-card" :class="{ 'animate-in': mounted }" style="--delay: 0.2s">
        <div class="stat-glow" style="--glow-color: #67C23A"></div>
        <div class="stat-content">
          <div class="stat-icon-wrap" style="--icon-bg: rgba(103, 194, 58, 0.15); --icon-color: #67C23A">
            <el-icon><Folder /></el-icon>
          </div>
          <div class="stat-info">
            <div class="stat-value">{{ stats.planCount }}</div>
            <div class="stat-label">计划总数</div>
          </div>
        </div>
        <div class="stat-decoration"></div>
      </div>

      <!-- 今日番茄钟 -->
      <div class="stat-card highlight" :class="{ 'animate-in': mounted }" style="--delay: 0.3s">
        <div class="stat-glow" style="--glow-color: #E6A23C"></div>
        <div class="stat-content">
          <div class="stat-icon-wrap pulse" style="--icon-bg: rgba(230, 162, 60, 0.2); --icon-color: #E6A23C">
            <el-icon><Timer /></el-icon>
          </div>
          <div class="stat-info">
            <div class="stat-value">{{ todayOverview.total_pomodoros }}</div>
            <div class="stat-label">今日番茄钟</div>
            <div class="stat-sublabel">{{ todayOverview.total_minutes }} 分钟专注</div>
          </div>
        </div>
        <div class="progress-ring">
          <svg viewBox="0 0 36 36">
            <path class="progress-ring-bg" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" />
            <path class="progress-ring-fill" :stroke-dasharray="`${todayProgress}, 100`" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" />
          </svg>
        </div>
      </div>

      <!-- 本周番茄钟 -->
      <div class="stat-card" :class="{ 'animate-in': mounted }" style="--delay: 0.4s">
        <div class="stat-glow" style="--glow-color: #F56C6C"></div>
        <div class="stat-content">
          <div class="stat-icon-wrap" style="--icon-bg: rgba(245, 108, 108, 0.15); --icon-color: #F56C6C">
            <el-icon><TrendCharts /></el-icon>
          </div>
          <div class="stat-info">
            <div class="stat-value">{{ weekStats.totalCount }}</div>
            <div class="stat-label">本周番茄钟</div>
            <div class="stat-sublabel">{{ weekStats.totalMinutes }} 分钟专注</div>
          </div>
        </div>
        <div class="stat-decoration"></div>
      </div>
    </div>

    <!-- 近7天趋势图表 -->
    <div class="chart-section" :class="{ 'animate-in': mounted }" style="--delay: 0.5s">
      <div class="section-header">
        <div class="section-title">
          <span class="title-dot"></span>
          <span>近7天专注趋势</span>
        </div>
        <div class="section-actions">
          <button class="refresh-btn" @click="loadData" :disabled="loading">
            <el-icon :class="{ 'is-loading': loading }"><Refresh /></el-icon>
            <span>刷新</span>
          </button>
        </div>
      </div>

      <div class="chart-card">
        <div ref="trendChartRef" class="chart-container"></div>

        <!-- 空状态 -->
        <div v-if="isEmptyData" class="empty-state">
          <div class="empty-icon">
            <el-icon><Timer /></el-icon>
          </div>
          <div class="empty-text">暂无专注数据</div>
          <div class="empty-sub">开始你的第一个番茄钟吧</div>
        </div>
      </div>
    </div>

    <!-- 快速提示 -->
    <div class="tips-section" :class="{ 'animate-in': mounted }" style="--delay: 0.6s">
      <div class="tip-card">
        <el-icon><InfoFilled /></el-icon>
        <span>小贴士：保持每天 8 个番茄钟，养成高效学习习惯</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick } from 'vue'
import {
  DataLine, Document, Folder, Timer, TrendCharts,
  Refresh, InfoFilled
} from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import * as echarts from 'echarts'
import type { ECharts } from 'echarts'

import { treeNodeService } from '@/api/service/treeNodeService'
import { planService } from '@/api/service/planService'
import { pomodoroService } from '@/api/service/pomodoroService'
import type { TreeNode, PlanTemplate, DailyStat, TodayOverview } from '@/api/types'

// 响应式数据
const loading = ref(false)
const mounted = ref(false)
const nodes = ref<TreeNode[]>([])
const plans = ref<PlanTemplate[]>([])
const todayOverview = ref<TodayOverview>({
  total_pomodoros: 0,
  total_minutes: 0,
  completed_plans: 0
})
const dailyStats = ref<DailyStat[]>([])

// 图表实例
const trendChartRef = ref<HTMLDivElement>()
let trendChart: ECharts | null = null

// 当前日期
const currentDay = computed(() => new Date().getDate())
const currentMonth = computed(() => {
  const months = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC']
  return months[new Date().getMonth()]
})

// 统计数据计算
const stats = computed(() => ({
  noteCount: nodes.value.filter(n => n.nodeType === 'note').length,
  planCount: plans.value.length
}))

const weekStats = computed(() => {
  let totalCount = 0
  let totalMinutes = 0

  dailyStats.value.forEach(day => {
    totalCount += day.total_count
    totalMinutes += day.total_minutes
  })

  const todayStr = new Date().toISOString().split('T')[0]
  const hasToday = dailyStats.value.some(d => d.date === todayStr)
  if (!hasToday) {
    totalCount += todayOverview.value.total_pomodoros
    totalMinutes += todayOverview.value.total_minutes
  }

  return { totalCount, totalMinutes }
})

// 今日进度（假设目标8个）
const todayProgress = computed(() => {
  const target = 8
  return Math.min(100, (todayOverview.value.total_pomodoros / target) * 100)
})

// 是否空数据
const isEmptyData = computed(() => {
  return dailyStats.value.length === 0 && todayOverview.value.total_pomodoros === 0
})

// 初始化趋势图表
const initTrendChart = () => {
  if (!trendChartRef.value) return

  trendChart = echarts.init(trendChartRef.value)

  const dates: string[] = []
  const counts: number[] = []
  const minutes: number[] = []

  for (let i = 6; i >= 0; i--) {
    const d = new Date()
    d.setDate(d.getDate() - i)
    const dateStr = d.toISOString().split('T')[0]
    const displayStr = `${d.getMonth() + 1}/${d.getDate()}`

    const stat = dailyStats.value.find(s => s.date === dateStr)
    dates.push(displayStr)
    counts.push(stat?.total_count || 0)
    minutes.push(stat?.total_minutes || 0)
  }

  const option = {
    backgroundColor: 'transparent',
    tooltip: {
      trigger: 'axis',
      backgroundColor: 'rgba(20, 20, 30, 0.95)',
      borderColor: 'rgba(255, 255, 255, 0.1)',
      borderWidth: 1,
      padding: [12, 16],
      textStyle: {
        color: '#fff',
        fontSize: 13
      },
      formatter: (params: any) => {
        let html = `<div style="font-weight: 600; margin-bottom: 8px;">${params[0].name}</div>`
        params.forEach((p: any) => {
          const icon = p.seriesName === '完成数' ? '🍅' : '⏱️'
          html += `<div style="display: flex; align-items: center; gap: 8px; margin: 4px 0;">
            <span>${icon}</span>
            <span style="color: rgba(255,255,255,0.7)">${p.seriesName}:</span>
            <span style="font-weight: 600; color: ${p.color}">${p.value}</span>
          </div>`
        })
        return html
      }
    },
    grid: {
      left: '3%',
      right: '4%',
      bottom: '3%',
      top: '15%',
      containLabel: true
    },
    xAxis: {
      type: 'category',
      data: dates,
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: {
        color: 'rgba(255, 255, 255, 0.5)',
        fontSize: 12,
        margin: 16
      }
    },
    yAxis: {
      type: 'value',
      splitLine: {
        lineStyle: {
          color: 'rgba(255, 255, 255, 0.05)',
          type: 'dashed'
        }
      },
      axisLabel: {
        color: 'rgba(255, 255, 255, 0.4)',
        fontSize: 11
      }
    },
    series: [
      {
        name: '完成数',
        type: 'bar',
        data: counts,
        barWidth: '40%',
        itemStyle: {
          color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: '#409EFF' },
            { offset: 1, color: 'rgba(64, 158, 255, 0.1)' }
          ]),
          borderRadius: [6, 6, 0, 0]
        },
        emphasis: {
          itemStyle: {
            color: '#53a8ff'
          }
        }
      },
      {
        name: '专注分钟',
        type: 'line',
        data: minutes,
        smooth: true,
        symbol: 'circle',
        symbolSize: 8,
        lineStyle: {
          color: '#E6A23C',
          width: 3,
          shadowColor: 'rgba(230, 162, 60, 0.3)',
          shadowBlur: 10
        },
        itemStyle: {
          color: '#E6A23C',
          borderWidth: 2,
          borderColor: '#fff'
        },
        areaStyle: {
          color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: 'rgba(230, 162, 60, 0.2)' },
            { offset: 1, color: 'rgba(230, 162, 60, 0)' }
          ])
        }
      }
    ]
  }

  trendChart.setOption(option)
}

// 加载数据
const loadData = async () => {
  loading.value = true
  try {
    const [nodesData, plansData, todayData] = await Promise.all([
      treeNodeService.getAll(),
      planService.getAll(),
      pomodoroService.getTodayOverview()
    ])

    nodes.value = nodesData
    plans.value = plansData
    todayOverview.value = todayData

    if (plansData.length > 0) {
      const dailyData = await pomodoroService.getDailyStats(plansData[0].id, 7)
      dailyStats.value = dailyData
    }

    await nextTick()
    initTrendChart()

  } catch (error) {
    console.error('加载仪表盘数据失败:', error)
    ElMessage.error('加载数据失败，请稍后重试')
  } finally {
    loading.value = false
  }
}

// 响应式处理
const handleResize = () => {
  trendChart?.resize()
}

onMounted(() => {
  loadData()
  window.addEventListener('resize', handleResize)
  // 触发动画
  setTimeout(() => {
    mounted.value = true
  }, 100)
})

onUnmounted(() => {
  window.removeEventListener('resize', handleResize)
  trendChart?.dispose()
})
</script>

<style scoped>
.dashboard-view {
  padding: 32px;
  min-height: 100vh;
  background: linear-gradient(135deg, #0a0a0f 0%, #12121c 50%, #0d1117 100%);
  position: relative;
  overflow-x: hidden;
}

/* 动态背景 */
.ambient-bg {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  pointer-events: none;
  overflow: hidden;
  z-index: 0;
}

.gradient-orb {
  position: absolute;
  border-radius: 50%;
  filter: blur(80px);
  opacity: 0.15;
  animation: float 20s ease-in-out infinite;
}

.orb-1 {
  width: 600px;
  height: 600px;
  background: radial-gradient(circle, #409EFF 0%, transparent 70%);
  top: -200px;
  right: -200px;
  animation-delay: 0s;
}

.orb-2 {
  width: 400px;
  height: 400px;
  background: radial-gradient(circle, #E6A23C 0%, transparent 70%);
  bottom: 10%;
  left: -100px;
  animation-delay: -7s;
}

.orb-3 {
  width: 300px;
  height: 300px;
  background: radial-gradient(circle, #67C23A 0%, transparent 70%);
  top: 40%;
  right: 10%;
  animation-delay: -14s;
}

@keyframes float {
  0%, 100% { transform: translate(0, 0) scale(1); }
  33% { transform: translate(30px, -30px) scale(1.1); }
  66% { transform: translate(-20px, 20px) scale(0.9); }
}

/* 页面标题 */
.dashboard-header {
  position: relative;
  z-index: 1;
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: 40px;
  padding: 0 8px;
}

.title-wrapper {
  flex: 1;
}

.page-title {
  display: flex;
  align-items: center;
  gap: 16px;
  margin: 0 0 12px;
  font-size: 2.25rem;
  font-weight: 800;
  color: #fff;
  letter-spacing: -0.02em;
}

.title-icon {
  width: 56px;
  height: 56px;
  background: linear-gradient(135deg, rgba(64, 158, 255, 0.2) 0%, rgba(64, 158, 255, 0.05) 100%);
  border: 1px solid rgba(64, 158, 255, 0.2);
  border-radius: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 28px;
  color: #409EFF;
  box-shadow: 0 8px 32px rgba(64, 158, 255, 0.15);
}

.title-text {
  background: linear-gradient(135deg, #fff 0%, rgba(255, 255, 255, 0.7) 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.page-subtitle {
  margin: 0;
  font-size: 1.1rem;
  color: rgba(255, 255, 255, 0.4);
  font-weight: 400;
  letter-spacing: 0.02em;
}

/* 日期显示 */
.date-display {
  text-align: center;
  padding: 16px 24px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 20px;
  backdrop-filter: blur(10px);
}

.date-day {
  font-size: 2.5rem;
  font-weight: 800;
  color: #fff;
  line-height: 1;
  margin-bottom: 4px;
}

.date-month {
  font-size: 0.875rem;
  font-weight: 600;
  color: rgba(255, 255, 255, 0.5);
  letter-spacing: 0.1em;
}

/* 统计网格 */
.stats-grid {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 24px;
  margin-bottom: 32px;
}

.stat-card {
  position: relative;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 24px;
  padding: 24px;
  overflow: hidden;
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  opacity: 0;
  transform: translateY(20px);
}

.stat-card.animate-in {
  opacity: 1;
  transform: translateY(0);
  transition-delay: var(--delay);
}

.stat-card:hover {
  transform: translateY(-4px) scale(1.02);
  background: rgba(255, 255, 255, 0.05);
  border-color: rgba(255, 255, 255, 0.15);
  box-shadow: 0 20px 40px rgba(0, 0, 0, 0.3);
}

.stat-card.highlight {
  background: linear-gradient(135deg, rgba(230, 162, 60, 0.1) 0%, rgba(255, 255, 255, 0.03) 100%);
  border-color: rgba(230, 162, 60, 0.25);
}

.stat-card.highlight:hover {
  border-color: rgba(230, 162, 60, 0.4);
  box-shadow: 0 20px 40px rgba(230, 162, 60, 0.15);
}

.stat-glow {
  position: absolute;
  top: -50%;
  right: -50%;
  width: 200%;
  height: 200%;
  background: radial-gradient(circle, var(--glow-color) 0%, transparent 70%);
  opacity: 0;
  transition: opacity 0.4s ease;
  pointer-events: none;
}

.stat-card:hover .stat-glow {
  opacity: 0.08;
}

.stat-content {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 16px;
}

.stat-icon-wrap {
  width: 56px;
  height: 56px;
  background: var(--icon-bg);
  border-radius: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 28px;
  color: var(--icon-color);
  flex-shrink: 0;
  transition: transform 0.3s ease;
}

.stat-card:hover .stat-icon-wrap {
  transform: scale(1.1) rotate(-5deg);
}

.stat-icon-wrap.pulse {
  animation: pulse-glow 2s ease-in-out infinite;
}

@keyframes pulse-glow {
  0%, 100% {
    box-shadow: 0 0 0 0 rgba(230, 162, 60, 0.4);
    transform: scale(1);
  }
  50% {
    box-shadow: 0 0 20px 10px rgba(230, 162, 60, 0);
    transform: scale(1.05);
  }
}

.stat-info {
  flex: 1;
}

.stat-value {
  font-size: 2.25rem;
  font-weight: 800;
  color: #fff;
  line-height: 1.2;
  margin-bottom: 4px;
  font-variant-numeric: tabular-nums;
}

.stat-label {
  font-size: 0.9rem;
  color: rgba(255, 255, 255, 0.5);
  font-weight: 500;
  letter-spacing: 0.02em;
}

.stat-sublabel {
  font-size: 0.8rem;
  color: rgba(255, 255, 255, 0.3);
  margin-top: 4px;
  font-weight: 500;
}

/* 进度环 */
.progress-ring {
  position: absolute;
  top: 16px;
  right: 16px;
  width: 48px;
  height: 48px;
}

.progress-ring svg {
  transform: rotate(-90deg);
  width: 100%;
  height: 100%;
}

.progress-ring-bg {
  fill: none;
  stroke: rgba(255, 255, 255, 0.1);
  stroke-width: 3;
}

.progress-ring-fill {
  fill: none;
  stroke: #E6A23C;
  stroke-width: 3;
  stroke-linecap: round;
  transition: stroke-dasharray 0.6s ease;
}

/* 图表区域 */
.chart-section {
  position: relative;
  z-index: 1;
  opacity: 0;
  transform: translateY(20px);
  transition: all 0.6s cubic-bezier(0.4, 0, 0.2, 1);
  transition-delay: var(--delay);
}

.chart-section.animate-in {
  opacity: 1;
  transform: translateY(0);
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
  padding: 0 8px;
}

.section-title {
  display: flex;
  align-items: center;
  gap: 12px;
  font-size: 1.25rem;
  font-weight: 700;
  color: #fff;
}

.title-dot {
  width: 8px;
  height: 8px;
  background: #67C23A;
  border-radius: 50%;
  box-shadow: 0 0 10px #67C23A;
  animation: dot-pulse 2s ease-in-out infinite;
}

@keyframes dot-pulse {
  0%, 100% { opacity: 1; transform: scale(1); }
  50% { opacity: 0.6; transform: scale(1.2); }
}

.refresh-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 20px;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 12px;
  color: rgba(255, 255, 255, 0.7);
  font-size: 0.9rem;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.3s ease;
}

.refresh-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.1);
  border-color: rgba(255, 255, 255, 0.2);
  color: #fff;
  transform: translateY(-2px);
}

.refresh-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.chart-card {
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 24px;
  padding: 24px;
  height: 400px;
  position: relative;
  backdrop-filter: blur(10px);
}

.chart-container {
  width: 100%;
  height: 100%;
}

/* 空状态 */
.empty-state {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  text-align: center;
  color: rgba(255, 255, 255, 0.3);
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 16px;
  opacity: 0.5;
}

.empty-text {
  font-size: 1.1rem;
  font-weight: 600;
  color: rgba(255, 255, 255, 0.5);
  margin-bottom: 8px;
}

.empty-sub {
  font-size: 0.9rem;
  color: rgba(255, 255, 255, 0.3);
}

/* 提示区域 */
.tips-section {
  position: relative;
  z-index: 1;
  margin-top: 24px;
  opacity: 0;
  transform: translateY(20px);
  transition: all 0.6s cubic-bezier(0.4, 0, 0.2, 1);
  transition-delay: var(--delay);
}

.tips-section.animate-in {
  opacity: 1;
  transform: translateY(0);
}

.tip-card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 24px;
  background: linear-gradient(135deg, rgba(103, 194, 58, 0.1) 0%, rgba(255, 255, 255, 0.03) 100%);
  border: 1px solid rgba(103, 194, 58, 0.2);
  border-radius: 16px;
  color: rgba(255, 255, 255, 0.7);
  font-size: 0.95rem;
}

.tip-card .el-icon {
  color: #67C23A;
  font-size: 20px;
}

/* 响应式 */
@media (max-width: 1200px) {
  .stats-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 768px) {
  .dashboard-view {
    padding: 20px;
  }

  .dashboard-header {
    flex-direction: column;
    gap: 20px;
  }

  .page-title {
    font-size: 1.75rem;
  }

  .title-icon {
    width: 48px;
    height: 48px;
    font-size: 24px;
  }

  .stats-grid {
    grid-template-columns: 1fr;
  }

  .stat-value {
    font-size: 1.75rem;
  }

  .chart-card {
    height: 300px;
    padding: 16px;
  }

  .date-display {
    align-self: flex-start;
  }
}

/* 加载动画 */
.is-loading {
  animation: rotating 1s linear infinite;
}

@keyframes rotating {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}
</style>