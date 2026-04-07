// src/composables/usePomodoro.ts
import { ref, computed, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import { useSettingsStore } from '@/stores/settingsStore'
import type {
    PomodoroState,
    PomodoroRecord,
    PomodoroStats,
    TimerState,
    CreatePomodoroRecord
} from '@/types/pomodoro'

const WORK_SESSIONS_BEFORE_LONG_BREAK = 4

export function usePomodoro() {
    const settingsStore = useSettingsStore()

    // 状态
    const timerState = ref<TimerState>({
        state: 'idle',
        remainingSeconds: 0,
        totalSeconds: 0,
        isRunning: false,
        isPaused: false,
        currentSession: 0,
    })

    const stats = ref<PomodoroStats>({
        todayCount: 0,
        todayMinutes: 0,
        weekCount: 0,
        totalCount: 0,
        currentStreak: 0,
    })

    const todayRecords = ref<PomodoroRecord[]>([])
    let timerInterval: number | null = null
    let startTime: Date | null = null
    let pausedDuration = 0

    // 计算属性
    const progress = computed(() => {
        if (timerState.value.totalSeconds === 0) return 0
        return ((timerState.value.totalSeconds - timerState.value.remainingSeconds) / timerState.value.totalSeconds) * 100
    })

    const currentPhaseLabel = computed(() => {
        switch (timerState.value.state) {
            case 'work': return '专注中'
            case 'short_break': return '短休息'
            case 'long_break': return '长休息'
            default: return '准备开始'
        }
    })

    const isWorkPhase = computed(() => timerState.value.state === 'work')

    // 获取时长（秒）
    const getDurationForState = (state: PomodoroState): number => {
        const config = settingsStore.pomodoro
        switch (state) {
            case 'work': return config.workDuration * 60
            case 'short_break': return config.shortBreakDuration * 60
            case 'long_break': return config.longBreakDuration * 60
            default: return 0
        }
    }

    // 开始工作
    const startWork = () => {
        const duration = getDurationForState('work')
        timerState.value = {
            state: 'work',
            remainingSeconds: duration,
            totalSeconds: duration,
            isRunning: true,
            isPaused: false,
            currentSession: timerState.value.currentSession + 1,
        }
        startTime = new Date()
        pausedDuration = 0
        startTimer()
    }

    // 开始休息
    const startBreak = () => {
        const isLongBreak = timerState.value.currentSession % WORK_SESSIONS_BEFORE_LONG_BREAK === 0
        const state: PomodoroState = isLongBreak ? 'long_break' : 'short_break'
        const duration = getDurationForState(state)

        timerState.value = {
            state,
            remainingSeconds: duration,
            totalSeconds: duration,
            isRunning: true,
            isPaused: false,
            currentSession: timerState.value.currentSession,
        }
        startTime = new Date()
        pausedDuration = 0
        startTimer()
    }

    // 启动计时器
    const startTimer = () => {
        if (timerInterval) clearInterval(timerInterval)
        timerInterval = window.setInterval(() => {
            if (timerState.value.remainingSeconds > 0) {
                timerState.value.remainingSeconds--

                // 滴答声
                if (settingsStore.pomodoro.tickSound) {
                    playTickSound()
                }
            } else {
                completePhase()
            }
        }, 1000)
    }

    // 暂停
    const pauseTimer = () => {
        if (timerInterval) {
            clearInterval(timerInterval)
            timerInterval = null
        }
        timerState.value.isPaused = true
        timerState.value.isRunning = false
    }

    // 继续
    const resumeTimer = () => {
        timerState.value.isPaused = false
        timerState.value.isRunning = true
        startTimer()
    }

    // 中断
    const interrupt = async (note?: string) => {
        stopTimer()
        const record = createRecord('interrupted', note)
        await saveRecord(record)
        resetTimer()
    }

    // 完成当前阶段
    const completePhase = async () => {
        stopTimer()
        const record = createRecord('completed')
        await saveRecord(record)

        // 发送通知
        if (settingsStore.pomodoro.desktopNotification) {
            const title = timerState.value.state === 'work' ? '专注完成！' : '休息结束！'
            const body = timerState.value.state === 'work'
                ? `完成了第 ${timerState.value.currentSession} 个番茄钟，休息一下吧`
                : '休息结束，准备开始新的专注'
            await invoke('send_pomodoro_notification', { title, body })
        }

        // 播放音效
        if (settingsStore.pomodoro.soundEnabled) {
            playCompletionSound()
        }

        // 自动流转
        if (timerState.value.state === 'work' && settingsStore.pomodoro.autoStartBreak) {
            startBreak()
        } else if (timerState.value.state !== 'work' && settingsStore.pomodoro.autoStartWork) {
            startWork()
        } else {
            resetTimer()
        }

        // 刷新统计
        await loadStats()
    }

    // 停止计时器
    const stopTimer = () => {
        if (timerInterval) {
            clearInterval(timerInterval)
            timerInterval = null
        }
    }

    // 重置计时器
    const resetTimer = () => {
        stopTimer()
        timerState.value = {
            state: 'idle',
            remainingSeconds: 0,
            totalSeconds: 0,
            isRunning: false,
            isPaused: false,
            currentSession: timerState.value.currentSession,
        }
        startTime = null
        pausedDuration = 0
    }

    // 创建记录对象
    const createRecord = (status: 'completed' | 'interrupted', note?: string): CreatePomodoroRecord => {
        const endedAt = new Date()
        const duration = startTime
            ? Math.floor((endedAt.getTime() - startTime.getTime()) / 1000) - pausedDuration
            : 0

        return {
            plan_id: undefined,
            duration: Math.min(duration, timerState.value.totalSeconds),
            target_duration: timerState.value.totalSeconds,
            record_type: timerState.value.state === 'work' ? 'work' :
                timerState.value.state === 'short_break' ? 'short_break' : 'long_break',
            status,
            started_at: startTime?.toISOString() || new Date().toISOString(),
            ended_at: endedAt.toISOString(),
            note,
        }
    }

    // 保存记录到后端
    const saveRecord = async (record: CreatePomodoroRecord) => {
        try {
            await invoke('create_pomodoro_record', { record })
        } catch (error) {
            console.error('保存番茄钟记录失败:', error)
        }
    }

    // 加载统计数据
    const loadStats = async () => {
        try {
            stats.value = await invoke('get_pomodoro_stats')
            todayRecords.value = await invoke('get_today_pomodoro_records')
        } catch (error) {
            console.error('加载统计数据失败:', error)
        }
    }

    // 加载今日记录
    const loadTodayRecords = async () => {
        try {
            todayRecords.value = await invoke('get_today_pomodoro_records')
        } catch (error) {
            console.error('加载今日记录失败:', error)
        }
    }

    // 播放滴答声
    const playTickSound = () => {
        const audioContext = new (window.AudioContext || (window as any).webkitAudioContext)()
        const oscillator = audioContext.createOscillator()
        const gainNode = audioContext.createGain()

        oscillator.connect(gainNode)
        gainNode.connect(audioContext.destination)

        oscillator.frequency.value = 800
        oscillator.type = 'sine'
        gainNode.gain.setValueAtTime(0.05, audioContext.currentTime)
        gainNode.gain.exponentialRampToValueAtTime(0.01, audioContext.currentTime + 0.05)

        oscillator.start(audioContext.currentTime)
        oscillator.stop(audioContext.currentTime + 0.05)
    }

    // 播放完成音效
    const playCompletionSound = () => {
        const audioContext = new (window.AudioContext || (window as any).webkitAudioContext)()

        // 播放三个音：C5 - E5 - G5
        const frequencies = [523.25, 659.25, 783.99]
        frequencies.forEach((freq, index) => {
            const oscillator = audioContext.createOscillator()
            const gainNode = audioContext.createGain()

            oscillator.connect(gainNode)
            gainNode.connect(audioContext.destination)

            oscillator.frequency.value = freq
            oscillator.type = 'sine'

            const now = audioContext.currentTime
            gainNode.gain.setValueAtTime(0, now)
            gainNode.gain.linearRampToValueAtTime(0.3, now + 0.01 + index * 0.1)
            gainNode.gain.exponentialRampToValueAtTime(0.01, now + 0.3 + index * 0.1)

            oscillator.start(now + index * 0.1)
            oscillator.stop(now + 0.3 + index * 0.1)
        })
    }

    // 清理
    onUnmounted(() => {
        stopTimer()
    })

    return {
        // 状态
        state: timerState,
        stats,
        todayRecords,
        progress,
        currentPhaseLabel,
        isWorkPhase,

        // 方法
        startWork,
        startBreak,
        pauseTimer,
        resumeTimer,
        interrupt,
        completePhase,
        resetTimer,
        loadStats,
        loadTodayRecords,
    }
}