// src/api/pomodoro.ts
import { invoke } from '@tauri-apps/api/tauri';

// ============ 类型定义 ============

/** 番茄钟记录 */
export interface PomodoroRecord {
    id: number
    planId?: number
    duration: number           // 实际时长（秒）
    targetDuration: number     // 目标时长（秒）
    recordType: 'work' | 'short_break' | 'long_break'
    status: 'completed' | 'interrupted'
    startedAt: string
    endedAt?: string
    note?: string
}


export interface PomodoroPreset {
    focusDuration: number;
    shortBreak: number;
    longBreak: number;
    pomosUntilLongBreak: number;
    dailyTarget: number;
}

export interface ChecklistItem {
    task: string;
    estimatedPomos: number;
    completed: boolean;
}

export interface PlanBusinessData {
    pomodoroPreset: PomodoroPreset;
    checklist: ChecklistItem[];
    linkedNodes: number[];
    category: 'daily' | 'exam' | 'project' | 'habit';
    difficulty: 'easy' | 'medium' | 'hard';
}

export interface SessionConfig {
    focusDuration: number;
    shortBreak: number;
    longBreak: number;
    pomosUntilLongBreak: number;
    dailyTarget: number;
}

export type SessionState =
    | { type: 'idle' }
    | { type: 'focusing'; endsAt: string }
    | { type: 'shortBreak'; endsAt: string }
    | { type: 'longBreak'; endsAt: string }
    | { type: 'paused'; remainingSeconds: number; previousState: string };

export interface PomodoroSession {
    sessionId: string;
    planId?: number;
    planName?: string;
    config: SessionConfig;
    state: SessionState;
    currentPomo: number;
    startedAt: string;
    pausedAt?: string;
    pausedRemaining?: number;
}

export interface PlanProgressStats {
    todayCount: number;
    weekCount: number;
    totalCount: number;
    currentStreak: number;
}

export interface CreatePlanRequest {
    name: string;
    category: string;
    difficulty: string;
    preset: PomodoroPreset;
    checklist: ChecklistItem[];
    parentId?: number;
}

// ============ API 函数 ============

export const pomodoroApi = {
    // 会话管理
    startSession: (params: {
        planId?: number;
        customConfig?: SessionConfig;
        planName?: string;
    }): Promise<PomodoroSession> =>
        invoke('start_pomodoro_session_cmd', params),

    getSession: (): Promise<PomodoroSession | null> =>
        invoke('get_pomodoro_session_cmd'),

    updateSession: (action: string, note?: string): Promise<PomodoroSession> =>
        invoke('update_pomodoro_session_cmd', { action, note }),

    // 计划统计
    getPlanProgress: (planId: number): Promise<PlanProgressStats> =>
        invoke('get_plan_progress_cmd', { planId }),

    // 计划管理（番茄钟页面专用）
    createPlan: (request: CreatePlanRequest): Promise<number> =>
        invoke('create_plan_from_pomodoro_cmd', { request }),

    updatePlanPreset: (planId: number, preset: PomodoroPreset): Promise<void> =>
        invoke('update_plan_preset_cmd', { planId, preset }),
};