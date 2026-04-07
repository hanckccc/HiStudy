<template>
  <el-dialog
    :model-value="visible"
    @update:model-value="$emit('update:visible', $event)"
    title="⏱️ 学习计时器"
    width="400px"
    :close-on-click-modal="false"
    @close="handleClose"
    destroy-on-close
  >
    <div class="timer-content" v-if="template">
      <div class="template-info">
        <h4>{{ template.name }}</h4>
        <p>目标：{{ template.businessData?.targetValue || 30 }} 分钟</p>
      </div>

      <div class="timer-display" :class="{ running: isRunning }">
        <div class="time-text">{{ formatTime(timeLeft) }}</div>
      </div>

      <el-progress :percentage="progressPercent" :status="isRunning ? '' : 'success'" />

      <div class="timer-actions">
        <el-button type="primary" size="large" @click="toggleTimer">
          {{ isRunning ? '⏸️ 暂停' : '▶️ 开始' }}
        </el-button>
        <el-button size="large" @click="reset">🔄 重置</el-button>
        <el-button type="success" size="large" :disabled="timeLeft === totalTime" @click="complete">
          ✓ 完成
        </el-button>
      </div>
    </div>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import type { TreeNode } from '@/stores/treeStore'

const props = defineProps<{
  visible: boolean
  template: TreeNode | null
}>()

const emit = defineEmits<{
  'update:visible': [value: boolean]
  'complete': [data: { duration: number; points: number }]
  'close': []
}>()

const isRunning = ref(false)
const totalTime = ref(0)
const timeLeft = ref(0)
let timer: NodeJS.Timeout | null = null

watch(() => props.visible, (val) => {
  if (val && props.template?.businessData) {
    totalTime.value = (props.template.businessData.targetValue || 30) * 60
    timeLeft.value = totalTime.value
    isRunning.value = false
  }
})

const progressPercent = computed(() =>
  Math.round(((totalTime.value - timeLeft.value) / totalTime.value) * 100)
)

function formatTime(seconds: number): string {
  const m = Math.floor(seconds / 60)
  const s = seconds % 60
  return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`
}

function toggleTimer() {
  if (isRunning.value) {
    isRunning.value = false
    if (timer) clearInterval(timer)
  } else {
    isRunning.value = true
    timer = setInterval(() => {
      if (timeLeft.value > 0) {
        timeLeft.value--
      } else {
        complete()
      }
    }, 1000)
  }
}

function reset() {
  isRunning.value = false
  if (timer) clearInterval(timer)
  timeLeft.value = totalTime.value
}

function complete() {
  isRunning.value = false
  if (timer) clearInterval(timer)
  const studied = Math.floor((totalTime.value - timeLeft.value) / 60) || 1
  emit('complete', {
    duration: studied,
    points: props.template?.businessData?.rewardPoints || 10
  })
  emit('update:visible', false)
}

function handleClose() {
  if (isRunning.value) toggleTimer()
  emit('close')
}
</script>

<style scoped>
.timer-content {
  text-align: center;
  padding: 20px;
}

.template-info {
  margin-bottom: 30px;
}

.template-info h4 {
  margin: 0 0 10px 0;
  color: #303133;
}

.timer-display {
  width: 200px;
  height: 200px;
  border-radius: 50%;
  background: #f5f7fa;
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 30px;
  border: 4px solid #e4e7ed;
  transition: all 0.3s;
}

.timer-display.running {
  border-color: #409eff;
  box-shadow: 0 0 30px rgba(64, 158, 255, 0.3);
}

.time-text {
  font-size: 48px;
  font-weight: bold;
  color: #303133;
  font-family: monospace;
}

.timer-actions {
  margin-top: 30px;
  display: flex;
  justify-content: center;
  gap: 12px;
}
</style>
