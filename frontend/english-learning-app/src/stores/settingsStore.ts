// src/stores/settingsStore.ts
import { defineStore } from 'pinia';

// 设置状态接口
export interface SettingsState {
    // ========== 界面设置 ==========
    /** 界面缩放比例 (0.8 - 1.2) */
    uiScale: number;
    /** 左侧边栏默认折叠状态 */
    sidebarCollapsed: boolean;

    // ========== 显示设置 ==========
    /** 护眼模式开关 */
    eyeCareMode: boolean;
    /** 默认视图模式 */
    defaultViewMode: 'edit' | 'read' | 'cloze';

    // ========== 学习设置 ==========
    /** 默认学习时长（分钟） */
    defaultStudyDuration: number;
    /** 自动保存开关 */
    autoSave: boolean;

    // ========== 番茄钟设置 ==========
    /** 休息模式：silent=静默模式, prompt=提示模式, auto=自动模式 */
    pomodoroRestMode: 'silent' | 'prompt' | 'auto';
    /** 弹幕休息提示开关 */
    pomodoroDanmakuEnabled: boolean;
    /** 短休息时长（分钟） */
    pomodoroShortBreakDuration: number;
    /** 长休息时长（分钟） */
    pomodoroLongBreakDuration: number;
    /** 长休息间隔（几个专注后） */
    pomodoroLongBreakInterval: number;
    /** 专注完成自动开始休息 */
    pomodoroAutoStartBreak: boolean;
    /** 休息完成自动开始下一个专注 */
    pomodoroAutoStartFocus: boolean;
}

// LocalStorage 存储键名
const STORAGE_KEY = 'study-app-settings-v2'; // 升级版本以触发重新初始化

// 默认设置
const defaultSettings: SettingsState = {
    // 界面设置
    uiScale: 1,
    sidebarCollapsed: false,

    // 显示设置
    eyeCareMode: false,
    defaultViewMode: 'read',

    // 学习设置
    defaultStudyDuration: 30,
    autoSave: true,

    // 番茄钟设置
    pomodoroRestMode: 'auto',               // 默认自动模式
    pomodoroDanmakuEnabled: true,           // 默认开启弹幕
    pomodoroShortBreakDuration: 5,          // 默认5分钟短休息
    pomodoroLongBreakDuration: 15,          // 默认15分钟长休息
    pomodoroLongBreakInterval: 4,           // 默认4个专注后长休息
    pomodoroAutoStartBreak: true,           // 默认自动开始休息
    pomodoroAutoStartFocus: false,          // 默认不自动开始专注（让用户决定）
};

// 从 storage 加载设置
const loadSettingsFromStorage = (): Partial<SettingsState> => {
    if (typeof window === 'undefined') return {};

    try {
        const saved = localStorage.getItem(STORAGE_KEY);
        if (saved) {
            const parsed = JSON.parse(saved);
            // 合并默认值，确保新字段存在
            return { ...defaultSettings, ...parsed };
        }
    } catch (e) {
        console.error('[SettingsStore] 加载设置失败:', e);
    }
    return {};
};

// 设置存储
export const useSettingsStore = defineStore('settings', {
    state: (): SettingsState => {
        const saved = loadSettingsFromStorage();
        return {
            ...defaultSettings,
            ...saved,
        };
    },

    getters: {
        // ========== 界面设置 Getter ==========

        /** 获取实际 CSS 缩放值 */
        cssScale(): string {
            return `${this.uiScale}`;
        },

        /** 是否启用护眼模式 */
        isEyeCareMode(): boolean {
            return this.eyeCareMode;
        },

        // ========== 番茄钟设置 Getter ==========

        /** 是否启用弹幕提示 */
        isDanmakuEnabled(): boolean {
            return (this.pomodoroRestMode === 'prompt' || this.pomodoroRestMode === 'auto')
                && this.pomodoroDanmakuEnabled;
        },

        /** 当前休息模式是否为静默 */
        isSilentMode(): boolean {
            return this.pomodoroRestMode === 'silent';
        },

        /** 当前休息模式是否为提示 */
        isPromptMode(): boolean {
            return this.pomodoroRestMode === 'prompt';
        },

        /** 当前休息模式是否为自动 */
        isAutoMode(): boolean {
            return this.pomodoroRestMode === 'auto';
        },

        /** 获取短休息时长（秒） */
        shortBreakSeconds(): number {
            return this.pomodoroShortBreakDuration * 60;
        },

        /** 获取长休息时长（秒） */
        longBreakSeconds(): number {
            return this.pomodoroLongBreakDuration * 60;
        },

        /** 获取番茄钟完整配置 */
        pomodoroConfig(): Pick<SettingsState,
            | 'pomodoroRestMode'
            | 'pomodoroDanmakuEnabled'
            | 'pomodoroShortBreakDuration'
            | 'pomodoroLongBreakDuration'
            | 'pomodoroLongBreakInterval'
            | 'pomodoroAutoStartBreak'
            | 'pomodoroAutoStartFocus'
        > {
            return {
                pomodoroRestMode: this.pomodoroRestMode,
                pomodoroDanmakuEnabled: this.pomodoroDanmakuEnabled,
                pomodoroShortBreakDuration: this.pomodoroShortBreakDuration,
                pomodoroLongBreakDuration: this.pomodoroLongBreakDuration,
                pomodoroLongBreakInterval: this.pomodoroLongBreakInterval,
                pomodoroAutoStartBreak: this.pomodoroAutoStartBreak,
                pomodoroAutoStartFocus: this.pomodoroAutoStartFocus,
            };
        },

        /** 计算下次休息类型 */
        nextBreakType(): (completedCount: number) => 'short' | 'long' {
            return (completedCount: number) => {
                const nextCount = completedCount + 1;
                if (nextCount % this.pomodoroLongBreakInterval === 0) {
                    return 'long';
                }
                return 'short';
            };
        },

        /** 获取下次休息时长（秒） */
        nextBreakDuration(): (completedCount: number) => number {
            return (completedCount: number) => {
                const type = this.nextBreakType(completedCount);
                return type === 'long' ? this.longBreakSeconds : this.shortBreakSeconds;
            };
        },
    },

    actions: {
        // ========== 界面设置 Actions ==========

        /** 设置界面缩放 */
        setUiScale(scale: number) {
            this.uiScale = Math.max(0.8, Math.min(1.2, scale));
            this.saveToStorage();
        },

        /** 设置侧边栏折叠状态 */
        setSidebarCollapsed(collapsed: boolean) {
            this.sidebarCollapsed = collapsed;
            this.saveToStorage();
        },

        /** 设置护眼模式 */
        setEyeCareMode(enabled: boolean) {
            this.eyeCareMode = enabled;
            this.saveToStorage();
        },

        /** 设置默认视图模式 */
        setDefaultViewMode(mode: SettingsState['defaultViewMode']) {
            this.defaultViewMode = mode;
            this.saveToStorage();
        },

        // ========== 学习设置 Actions ==========

        /** 设置默认学习时长 */
        setDefaultStudyDuration(duration: number) {
            this.defaultStudyDuration = Math.max(5, Math.min(180, duration));
            this.saveToStorage();
        },

        /** 设置自动保存 */
        setAutoSave(enabled: boolean) {
            this.autoSave = enabled;
            this.saveToStorage();
        },

        // ========== 番茄钟设置 Actions ==========

        /** 设置休息模式 */
        setPomodoroRestMode(mode: SettingsState['pomodoroRestMode']) {
            this.pomodoroRestMode = mode;
            this.saveToStorage();
        },

        /** 设置弹幕开关 */
        setPomodoroDanmakuEnabled(enabled: boolean) {
            this.pomodoroDanmakuEnabled = enabled;
            this.saveToStorage();
        },

        /** 设置短休息时长 */
        setPomodoroShortBreakDuration(minutes: number) {
            this.pomodoroShortBreakDuration = Math.max(1, Math.min(15, minutes));
            this.saveToStorage();
        },

        /** 设置长休息时长 */
        setPomodoroLongBreakDuration(minutes: number) {
            this.pomodoroLongBreakDuration = Math.max(5, Math.min(30, minutes));
            this.saveToStorage();
        },

        /** 设置长休息间隔 */
        setPomodoroLongBreakInterval(count: number) {
            this.pomodoroLongBreakInterval = Math.max(2, Math.min(8, count));
            this.saveToStorage();
        },

        /** 设置专注完成自动开始休息 */
        setPomodoroAutoStartBreak(enabled: boolean) {
            this.pomodoroAutoStartBreak = enabled;
            this.saveToStorage();
        },

        /** 设置休息完成自动开始专注 */
        setPomodoroAutoStartFocus(enabled: boolean) {
            this.pomodoroAutoStartFocus = enabled;
            this.saveToStorage();
        },

        /** 批量更新番茄钟设置 */
        updatePomodoroSettings(config: Partial<Pick<SettingsState,
            | 'pomodoroRestMode'
            | 'pomodoroDanmakuEnabled'
            | 'pomodoroShortBreakDuration'
            | 'pomodoroLongBreakDuration'
            | 'pomodoroLongBreakInterval'
            | 'pomodoroAutoStartBreak'
            | 'pomodoroAutoStartFocus'
        >>) {
            Object.assign(this, config);
            this.saveToStorage();
        },

        // ========== 通用 Actions ==========

        /** 保存到 LocalStorage */
        saveToStorage() {
            try {
                localStorage.setItem(STORAGE_KEY, JSON.stringify(this.$state));
            } catch (e) {
                console.error('[SettingsStore] 保存设置失败:', e);
            }
        },

        /** 导出设置为 JSON */
        exportSettings() {
            return {
                version: '2.0.0',
                exportDate: new Date().toISOString(),
                settings: this.$state,
            };
        },

        /** 从 JSON 导入设置 */
        importSettings(data: any) {
            if (!data || typeof data !== 'object') {
                throw new Error('无效的设置数据');
            }

            // 验证并合并设置
            const imported = data.settings || data;
            const merged: SettingsState = {
                ...defaultSettings,
                ...this.$state,
                ...imported,
            };

            // 验证枚举值
            if (!['silent', 'prompt', 'auto'].includes(merged.pomodoroRestMode)) {
                merged.pomodoroRestMode = defaultSettings.pomodoroRestMode;
            }
            if (!['edit', 'read', 'cloze'].includes(merged.defaultViewMode)) {
                merged.defaultViewMode = defaultSettings.defaultViewMode;
            }

            // 验证数值范围
            merged.uiScale = Math.max(0.8, Math.min(1.2, merged.uiScale));
            merged.pomodoroShortBreakDuration = Math.max(1, Math.min(15, merged.pomodoroShortBreakDuration));
            merged.pomodoroLongBreakDuration = Math.max(5, Math.min(30, merged.pomodoroLongBreakDuration));
            merged.pomodoroLongBreakInterval = Math.max(2, Math.min(8, merged.pomodoroLongBreakInterval));

            this.$patch(merged);
            this.saveToStorage();
        },

        /** 重置所有设置为默认值 */
        resetSettings() {
            this.$patch(defaultSettings);
            this.saveToStorage();
        },

        /** 重置仅番茄钟设置 */
        resetPomodoroSettings() {
            this.$patch({
                pomodoroRestMode: defaultSettings.pomodoroRestMode,
                pomodoroDanmakuEnabled: defaultSettings.pomodoroDanmakuEnabled,
                pomodoroShortBreakDuration: defaultSettings.pomodoroShortBreakDuration,
                pomodoroLongBreakDuration: defaultSettings.pomodoroLongBreakDuration,
                pomodoroLongBreakInterval: defaultSettings.pomodoroLongBreakInterval,
                pomodoroAutoStartBreak: defaultSettings.pomodoroAutoStartBreak,
                pomodoroAutoStartFocus: defaultSettings.pomodoroAutoStartFocus,
            });
            this.saveToStorage();
        },
    },
});

// 导出类型
export type { SettingsState };
export { defaultSettings };