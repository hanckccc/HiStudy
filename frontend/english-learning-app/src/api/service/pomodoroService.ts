// src/api/service/pomodoroService.ts
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';

import type {
    PomodoroConfig,
    PomodoroTimerState,
    PomodoroRecord,
    PlanPomodoroStats,
    DailyStat,
    TodayOverview,
    CreatePomodoroRequest,
    UpdatePomodoroRequest,
    BreakType,
} from '../types';

export const pomodoroService = {
    /**
     * 获取学习计划的所有番茄钟
     */
    async getByPlanId(planId: number): Promise<PomodoroConfig[]> {
        const response = await tauriClient.invokeApi<PomodoroConfig[]>(
            TAURI_COMMANDS.POMODORO.GET_BY_PLAN,
            { planId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch pomodoros');
        }
        return response.data || [];
    },

    /**
     * 获取单个番茄钟配置
     */
    async getById(id: number): Promise<PomodoroConfig> {
        const response = await tauriClient.invokeApi<PomodoroConfig>(
            TAURI_COMMANDS.POMODORO.GET_BY_ID,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch pomodoro');
        }
        return response.data!;
    },

    /**
     * 创建番茄钟
     */
    async create(payload: CreatePomodoroRequest): Promise<number> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.POMODORO.CREATE,
            {
                request: {
                    plan_id: payload.planId,
                    name: payload.name,
                    type: payload.type,
                    duration: payload.duration,
                    break_duration: payload.breakDuration,
                    use_default_music: payload.useDefaultMusic,
                    music_url: payload.musicUrl,
                }
            }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to create pomodoro');
        }
        return response.data || 0;
    },

    /**
     * 更新番茄钟
     */
    async update(payload: UpdatePomodoroRequest): Promise<void> {
        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.POMODORO.UPDATE,
            {
                id: payload.id,
                request: {
                    name: payload.name,
                    duration: payload.duration,
                    break_duration: payload.breakDuration,
                    use_default_music: payload.useDefaultMusic,
                    music_url: payload.musicUrl,
                }
            }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to update pomodoro');
        }
    },

    /**
     * 删除番茄钟
     */
    async delete(id: number): Promise<void> {
        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.POMODORO.DELETE,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to delete pomodoro');
        }
    },

    /**
     * 更新番茄钟排序
     */
    async updateSortOrder(planId: number, orders: { id: number; sortOrder: number }[]): Promise<void> {
        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.POMODORO.UPDATE_SORT,
            { planId, orders }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to update sort order');
        }
    },

    /**
     * 开始番茄钟计时（专注阶段）
     */
    async startTimer(configId: number, forceNew: boolean = false): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            TAURI_COMMANDS.POMODORO.START_TIMER,
            { configId, forceNew }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to start timer');
        }
        return response.data!;
    },

    /**
     * 【新增】开始休息阶段
     */
    async startBreak(configId: number, breakType: BreakType, durationSeconds: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            'start_pomodoro_break_cmd', // 需要在 commands.ts 中添加
            {
                configId,
                breakType: breakType === 'short' ? 'short' : 'long',
                durationSeconds
            }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to start break');
        }
        return response.data!;
    },

    /**
     * 【新增】完成休息
     */
    async completeBreak(configId: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            'complete_pomodoro_break_cmd', // 需要在 commands.ts 中添加
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to complete break');
        }
        return response.data!;
    },

    /**
     * 【新增】跳过休息
     */
    async skipBreak(configId: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            'skip_pomodoro_break_cmd', // 需要在 commands.ts 中添加
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to skip break');
        }
        return response.data!;
    },

    /**
     * 暂停番茄钟
     */
    async pauseTimer(configId: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            TAURI_COMMANDS.POMODORO.PAUSE_TIMER,
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to pause timer');
        }
        return response.data!;
    },

    /**
     * 恢复番茄钟
     */
    async resumeTimer(configId: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            TAURI_COMMANDS.POMODORO.RESUME_TIMER,
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to resume timer');
        }
        return response.data!;
    },

    /**
     * 停止番茄钟
     */
    async stopTimer(configId: number): Promise<PomodoroTimerState> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            TAURI_COMMANDS.POMODORO.STOP_TIMER,
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to stop timer');
        }
        return response.data!;
    },

    /**
     * 完成番茄钟（专注阶段完成）
     */
    async completeTimer(configId: number, actualDuration: number): Promise<PomodoroRecord> {
        // 确保是整数
        const durationInt = Math.floor(actualDuration);

        console.log('[pomodoroService.completeTimer]', {
            configId,
            actualDuration,
            durationInt,
            minutes: Math.floor(durationInt / 60)
        });

        const response = await tauriClient.invokeApi<PomodoroRecord>(
            TAURI_COMMANDS.POMODORO.COMPLETE_TIMER,
            { configId, actualDuration: durationInt }
        );

        if (!response.success) {
            throw new Error(response.message || 'Failed to complete timer');
        }

        console.log('[pomodoroService.completeTimer] Success:', response.data);
        return response.data!;
    },

    /**
     * 中断番茄钟
     */
    async interruptTimer(configId: number): Promise<PomodoroRecord> {
        const response = await tauriClient.invokeApi<PomodoroRecord>(
            TAURI_COMMANDS.POMODORO.INTERRUPT_TIMER,
            { configId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to interrupt timer');
        }
        return response.data!;
    },

    /**
     * 获取计时器当前状态
     */
    async getTimerState(configId: number): Promise<PomodoroTimerState | null> {
        const response = await tauriClient.invokeApi<PomodoroTimerState>(
            TAURI_COMMANDS.POMODORO.GET_TIMER_STATE,
            { configId }
        );
        if (!response.success) {
            return null;
        }
        return response.data || null;
    },

    /**
     * 获取学习计划统计
     */
    async getPlanStats(planId: number): Promise<PlanPomodoroStats> {
        const response = await tauriClient.invokeApi<PlanPomodoroStats>(
            TAURI_COMMANDS.POMODORO.GET_PLAN_STATS,
            { planId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to get stats');
        }
        return response.data!;
    },

    /**
     * 获取今日概览
     */
    async getTodayOverview(): Promise<TodayOverview> {
        const response = await tauriClient.invokeApi<TodayOverview>(
            TAURI_COMMANDS.POMODORO.GET_TODAY_OVERVIEW,
            {}
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to get overview');
        }
        return response.data!;
    },

    /**
     * 获取每日统计
     */
    async getDailyStats(planId: number, days: number = 7): Promise<DailyStat[]> {
        const response = await tauriClient.invokeApi<DailyStat[]>(
            TAURI_COMMANDS.POMODORO.GET_DAILY_STATS,
            { planId, days }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to get daily stats');
        }
        return response.data || [];
    },
};