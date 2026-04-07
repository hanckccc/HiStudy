// src/stores/memory/useMemoryStore.ts
import { ref, computed, reactive } from 'vue';
import { defineStore } from 'pinia';
import { memoryService } from '@/api/service/memoryService';
import type {
    MemoryUnit,
    MemoryDashboardStats,
    LinkedNoteSummary,
    ReviewSession,
    SessionProgress,
    SubmitReviewResponse,
    CardState,
    MiniWindowState,
    MemorySettings,
} from '@/api/types';
import { QUALITY_RATINGS } from '@/api/types';
import { ElMessage } from 'element-plus';

// 本地存储键
const STORAGE_KEY = 'memory_settings';
const SESSION_STORAGE_KEY = 'memory_current_session';

export const useMemoryStore = defineStore('memory', () => {
    // ==================== State ====================

    // 当前Dashboard统计
    const dashboardStats = ref<MemoryDashboardStats | null>(null);

    // ==================== 关键修复：添加 linkedNotes 状态 ====================
    const linkedNotes = ref<LinkedNoteSummary[]>([]);
    const linkedNotesLoading = ref(false);

    // 当前待复习列表（缓存）
    const dueUnits = ref<MemoryUnit[]>([]);
    const dueUnitsLoading = ref(false);

    // 当前复习会话
    const currentSession = ref<ReviewSession | null>(null);
    const sessionQueue = ref<MemoryUnit[]>([]);
    const currentIndex = ref(0);
    const sessionHistory = ref<Array<{ unitId: number; quality: number }>>([]);

    // 当前卡片状态（UI状态机）
    const cardState = ref<CardState>('question');
    const cardStartTime = ref<number>(0);

    // Mini悬浮窗状态
    const miniWindow = reactive<MiniWindowState>({
        visible: false,
        unit: undefined,
        sessionId: undefined,
        cardState: 'question',
        startTime: 0,
    });

    // 用户设置
    const settings = ref<MemorySettings>({
        dailyNewCardsLimit: 20,
        dailyReviewLimit: 100,
        enableAutoAudio: false,
        enableKeyboardShortcuts: true,
        defaultClozeMode: 'hide',
        pomodoroAutoLink: true,
    });

    // 全局加载状态
    const loading = ref(false);

    // ==================== Getters ====================

    // 当前卡片
    const currentCard = computed<MemoryUnit | undefined>(() => {
        if (currentSession.value && sessionQueue.value.length > 0) {
            return sessionQueue.value[currentIndex.value];
        }
        return undefined;
    });

    // 会话进度
    const sessionProgress = computed<SessionProgress>(() => {
        const completed = currentIndex.value;
        const total = sessionQueue.value.length;
        const correctCount = sessionHistory.value.filter(h => h.quality >= 3).length;

        return {
            completed,
            total: total || sessionHistory.value.length,
            correctRate: completed > 0 ? correctCount / completed : 0,
            estimatedRemainingMs: (total - completed) * 90000,
        };
    });

    // 是否还有更多卡片
    const hasMoreCards = computed(() => {
        return currentIndex.value < sessionQueue.value.length - 1;
    });

    // 今日待复习数量
    const dueTodayCount = computed(() => dashboardStats.value?.dueToday || 0);

    // 掌握率百分比
    const masteryRatePercent = computed(() => {
        return Math.round((dashboardStats.value?.masteryRate || 0) * 100);
    });

    // 复习按钮配置
    const ratingButtons = computed(() => QUALITY_RATINGS);

    // ==================== Actions ====================

    /**
     * 初始化：加载设置、Dashboard 和关联笔记
     */
    async function initialize(planId?: number) {
        console.log('[MemoryStore] initialize, planId:', planId);
        loadSettings();

        // 并行加载
        await Promise.all([
            loadDashboardStats(planId),
            planId ? loadLinkedNotes(planId) : Promise.resolve(),
        ]);
    }

    /**
     * 加载Dashboard统计
     */
    async function loadDashboardStats(planId?: number) {
        try {
            console.log('[MemoryStore] 加载Dashboard, planId:', planId);
            dashboardStats.value = await memoryService.getDashboardStats(planId);
            console.log('[MemoryStore] Dashboard加载成功:', dashboardStats.value);
        } catch (error) {
            console.error('[MemoryStore] 加载Dashboard失败:', error);
            dashboardStats.value = null;
        }
    }

    /**
     * ==================== 关键修复：加载关联笔记 ====================
     */
    async function loadLinkedNotes(planId: number): Promise<LinkedNoteSummary[]> {
        if (!planId) {
            linkedNotes.value = [];
            return [];
        }

        linkedNotesLoading.value = true;
        try {
            console.log('[MemoryStore] 加载关联笔记, planId:', planId);
            const notes = await memoryService.getLinkedNotes(planId);

            // 关键修复：确保返回的是数组，并兼容两种命名格式
            if (Array.isArray(notes)) {
                linkedNotes.value = notes.map((note: any) => ({
                    nodeId: Number(note.nodeId ?? note.node_id ?? 0),
                    nodeName: String(note.nodeName ?? note.node_name ?? note.name ?? '未命名笔记'),
                    totalUnits: Number(note.totalUnits ?? note.total_units ?? 0),
                    dueUnits: Number(note.dueUnits ?? note.due_units ?? 0),
                    masteredRate: Number(note.masteredRate ?? note.mastered_rate ?? 0),
                }));
                console.log('[MemoryStore] 关联笔记加载成功:', linkedNotes.value.length, '条');
            } else {
                console.warn('[MemoryStore] getLinkedNotes 返回非数组:', notes);
                linkedNotes.value = [];
            }

            return linkedNotes.value;
        } catch (error) {
            console.error('[MemoryStore] 加载关联笔记失败:', error);
            linkedNotes.value = [];
            return [];
        } finally {
            linkedNotesLoading.value = false;
        }
    }

    /**
     * 关联笔记到计划
     */
    async function linkNoteToPlan(planId: number, nodeId: number): Promise<boolean> {
        try {
            console.log('[MemoryStore] 关联笔记, planId:', planId, 'nodeId:', nodeId);
            await memoryService.linkNoteToPlan(planId, nodeId);

            // 关联成功后刷新列表
            await loadLinkedNotes(planId);
            await loadDashboardStats(planId);

            ElMessage.success('笔记关联成功');
            return true;
        } catch (error) {
            console.error('[MemoryStore] 关联笔记失败:', error);
            ElMessage.error('关联笔记失败');
            return false;
        }
    }

    /**
     * 加载待复习列表
     */
    async function loadDueUnits(planId?: number, nodeId?: number) {
        dueUnitsLoading.value = true;
        try {
            dueUnits.value = await memoryService.getDueUnits(planId, nodeId, 100);
        } catch (error) {
            console.error('[MemoryStore] 加载待复习列表失败:', error);
            dueUnits.value = [];
            ElMessage.error('加载待复习列表失败');
        } finally {
            dueUnitsLoading.value = false;
        }
    }

    /**
     * 开始新的复习会话
     */
    async function startSession(planId?: number, nodeId?: number): Promise<boolean> {
        loading.value = true;

        try {
            console.log('[MemoryStore] 启动会话, planId:', planId, 'nodeId:', nodeId);

            // 1. 创建后端会话
            const session = await memoryService.createSession(planId);
            currentSession.value = session;
            console.log('[MemoryStore] 会话创建成功:', session.id);

            // 2. 获取待复习卡片
            const units = await memoryService.getDueUnits(planId, nodeId, 50);
            console.log('[MemoryStore] 获取到卡片数:', units.length);

            if (units.length === 0) {
                console.log('[MemoryStore] 无待复习卡片');
                return false;
            }

            // 3. 初始化队列
            sessionQueue.value = units;
            currentIndex.value = 0;
            cardState.value = 'question';
            sessionHistory.value = [];
            cardStartTime.value = Date.now();

            // 4. 同步Mini窗口状态
            syncMiniWindowState();

            return true;

        } catch (e) {
            console.error('[MemoryStore] 启动会话失败:', e);
            ElMessage.error('启动复习失败: ' + (e as Error).message);
            return false;
        } finally {
            loading.value = false;
        }
    }

    /**
     * 显示答案
     */
    function revealAnswer() {
        cardState.value = 'answer';
        syncMiniWindowState();
    }

    /**
     * 提交评分并进入下一张
     */
    async function submitRating(qualityScore: number): Promise<boolean> {
        if (!currentSession.value || !currentCard.value) {
            console.warn('[MemoryStore] submitRating: 无会话或卡片');
            return false;
        }

        const unit = currentCard.value;
        const responseTime = Date.now() - cardStartTime.value;

        try {
            console.log('[MemoryStore] 提交评分, unitId:', unit.id, 'score:', qualityScore);

            const result = await memoryService.submitReview({
                unitId: unit.id,
                qualityScore,
                responseTimeMs: responseTime,
                revealed: cardState.value !== 'question',
                sessionId: currentSession.value.id,
                pomodoroSessionId: currentSession.value.linkedPomodoroConfigId,
            });

            sessionHistory.value.push({ unitId: unit.id, quality: qualityScore });

            if (result.unit) {
                sessionQueue.value[currentIndex.value] = result.unit;
            }

            if (hasMoreCards.value) {
                currentIndex.value++;
                cardState.value = 'question';
                cardStartTime.value = Date.now();
                syncMiniWindowState();
                return true;
            } else {
                await completeSession();
                return false;
            }
        } catch (error) {
            console.error('[MemoryStore] 提交评分失败:', error);
            ElMessage.error('提交失败，请重试');
            return true;
        }
    }

    /**
     * 完成会话
     */
    async function completeSession() {
        if (!currentSession.value) return;

        console.log('[MemoryStore] 完成会话');

        const stats = {
            totalUnits: sessionQueue.value.length,
            completedUnits: sessionHistory.value.length,
            correctCount: sessionHistory.value.filter(h => h.quality >= 3).length,
            hardCount: sessionHistory.value.filter(h => h.quality < 3).length,
            totalTimeMs: Date.now() - new Date(currentSession.value.startedAt).getTime(),
        };

        currentSession.value = null;
        sessionQueue.value = [];
        currentIndex.value = 0;
        cardState.value = 'question';

        miniWindow.visible = false;
        miniWindow.unit = undefined;

        localStorage.removeItem(SESSION_STORAGE_KEY);

        await loadDashboardStats();

        ElMessage.success(`复习完成！正确率 ${Math.round((stats.correctCount / stats.completedUnits) * 100)}%`);
    }

    // ==================== Mini窗口管理 ====================

    function syncMiniWindowState() {
        miniWindow.unit = currentCard.value;
        miniWindow.sessionId = currentSession.value?.id;
        miniWindow.cardState = cardState.value;
        miniWindow.startTime = cardStartTime.value;
        miniWindow.visible = !!currentCard.value;
    }

    function toggleMiniWindow(show?: boolean) {
        if (show !== undefined) {
            miniWindow.visible = show && !!currentCard.value;
        } else {
            miniWindow.visible = !miniWindow.visible && !!currentCard.value;
        }
        console.log('[MemoryStore] toggleMiniWindow:', miniWindow.visible);
    }

    function miniRevealAnswer() {
        revealAnswer();
        syncMiniWindowState();
    }

    async function miniSubmitRating(quality: number): Promise<boolean> {
        const hasMore = await submitRating(quality);
        if (!hasMore) {
            miniWindow.visible = false;
        }
        return hasMore;
    }

    // ==================== 设置管理 ====================

    function loadSettings() {
        const saved = localStorage.getItem(STORAGE_KEY);
        if (saved) {
            try {
                const parsed = JSON.parse(saved);
                settings.value = { ...settings.value, ...parsed };
            } catch (e) {
                console.error('加载设置失败:', e);
            }
        }
    }

    function saveSettings() {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(settings.value));
    }

    function updateSettings(partial: Partial<MemorySettings>) {
        settings.value = { ...settings.value, ...partial };
        saveSettings();
    }

    // ==================== 辅助方法 ====================

    function getQualityLabel(score: number): string {
        return QUALITY_RATINGS.find(r => r.score === score)?.label || '未知';
    }

    function calculateDifficulty(unit: MemoryUnit): 'easy' | 'medium' | 'hard' {
        if (unit.stats.totalReviews < 3) return 'medium';
        const successRate = unit.stats.correctStreak / unit.stats.totalReviews;
        if (successRate > 0.8) return 'easy';
        if (successRate < 0.5) return 'hard';
        return 'medium';
    }

    // ==================== 返回 ====================

    return {
        // State
        dashboardStats,
        linkedNotes,           // 关键修复：导出 linkedNotes
        linkedNotesLoading,    // 关键修复：导出加载状态
        dueUnits,
        dueUnitsLoading,
        currentSession,
        sessionQueue,
        currentIndex,
        cardState,
        cardStartTime,
        miniWindow,
        settings,
        loading,

        // Getters
        currentCard,
        sessionProgress,
        hasMoreCards,
        dueTodayCount,
        masteryRatePercent,
        ratingButtons,

        // Actions
        initialize,
        loadDashboardStats,
        loadLinkedNotes,       // 关键修复：导出方法
        linkNoteToPlan,        // 关键修复：导出方法
        loadDueUnits,
        startSession,
        revealAnswer,
        submitRating,
        completeSession,

        // Mini窗口
        toggleMiniWindow,
        miniRevealAnswer,
        miniSubmitRating,
        syncMiniWindowState,

        // 设置
        updateSettings,
        saveSettings,

        // 工具
        getQualityLabel,
        calculateDifficulty,
    };
});

export type MemoryStore = ReturnType<typeof useMemoryStore>;