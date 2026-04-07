// src/stores/plan/usePlanStore.ts
import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type { PlanTemplate } from '@/api/types';

// 计划创建载荷
interface CreatePlanPayload {
    planName: string;
    description?: string;
    taskType: 'reading' | 'practice' | 'review' | 'exam';
    targetValue?: number;
    rewardPoints?: number;
    planFrequency: 'daily' | 'weekly' | 'monthly';
}

// 计划更新载荷
interface UpdatePlanPayload {
    id: number;
    planName?: string;
    description?: string;
    taskType?: 'reading' | 'practice' | 'review' | 'exam';
    targetValue?: number;
    rewardPoints?: number;
    planFrequency?: 'daily' | 'weekly' | 'monthly';
    disabled?: boolean;
}

export const usePlanStore = defineStore('plan', () => {
    // ==================== State ====================

    const templates = ref<PlanTemplate[]>([]);
    const currentPlan = ref<PlanTemplate | null>(null);
    const loading = ref(false);
    const error = ref<string | null>(null);

    // ==================== Getters ====================

    const enabledTemplates = computed(() =>
        templates.value.filter(t => !t.disabled)
    );

    const templatesByType = computed(() => {
        const grouped: Record<string, PlanTemplate[]> = {
            reading: [],
            practice: [],
            review: [],
            exam: [],
        };
        templates.value.forEach(t => {
            if (grouped[t.taskType]) {
                grouped[t.taskType].push(t);
            }
        });
        return grouped;
    });

    const totalCount = computed(() => templates.value.length);
    const enabledCount = computed(() => enabledTemplates.value.length);

    // ==================== Actions ====================

    /**
     * 加载所有计划模板
     */
    async function loadTemplates(): Promise<void> {
        loading.value = true;
        error.value = null;

        try {
            const response = await tauriClient.invokeApi<PlanTemplate[]>(
                TAURI_COMMANDS.TEMPLATE.GET_ALL,
                {}
            );

            if (response.success && response.data) {
                templates.value = response.data;
                console.log('[PlanStore] 加载计划模板成功:', templates.value.length);
            } else {
                throw new Error(response.message || '加载计划模板失败');
            }
        } catch (err: any) {
            console.error('[PlanStore] 加载计划模板失败:', err);
            error.value = err.message || '加载计划模板失败';
            throw err;
        } finally {
            loading.value = false;
        }
    }

    /**
     * 获取单个计划模板
     */
    async function getTemplate(id: number): Promise<PlanTemplate | null> {
        try {
            const cached = templates.value.find(t => t.id === id);
            if (cached) {
                currentPlan.value = cached;
                return cached;
            }

            const response = await tauriClient.invokeApi<PlanTemplate>(
                TAURI_COMMANDS.TEMPLATE.GET_BY_ID,
                { id }
            );

            if (response.success && response.data) {
                currentPlan.value = response.data;
                return response.data;
            }
            return null;
        } catch (err: any) {
            console.error('[PlanStore] 获取计划模板失败:', err);
            return null;
        }
    }

    /**
     * 创建计划模板
     */
    async function createTemplate(payload: CreatePlanPayload): Promise<PlanTemplate> {
        loading.value = true;
        error.value = null;

        try {
            const response = await tauriClient.invokeApi<PlanTemplate>(
                TAURI_COMMANDS.TEMPLATE.CREATE,
                {
                    template: {
                        planName: payload.planName,
                        description: payload.description || '',
                        taskType: payload.taskType,
                        targetValue: payload.targetValue || 30,
                        rewardPoints: payload.rewardPoints || 10,
                        planFrequency: payload.planFrequency,
                        disabled: false,
                    }
                }
            );

            if (response.success && response.data) {
                templates.value.push(response.data);
                console.log('[PlanStore] 创建计划模板成功:', response.data.id);
                return response.data;
            } else {
                throw new Error(response.message || '创建计划模板失败');
            }
        } catch (err: any) {
            console.error('[PlanStore] 创建计划模板失败:', err);
            error.value = err.message || '创建计划模板失败';
            throw err;
        } finally {
            loading.value = false;
        }
    }

    /**
     * 更新计划模板
     */
    async function updateTemplate(payload: UpdatePlanPayload): Promise<PlanTemplate> {
        loading.value = true;
        error.value = null;

        try {
            const existing = templates.value.find(t => t.id === payload.id);
            if (!existing) {
                throw new Error('计划模板不存在');
            }

            const updatedTemplate = {
                ...existing,
                ...payload,
                updatedAt: new Date().toISOString(),
            };

            const response = await tauriClient.invokeApi<PlanTemplate>(
                TAURI_COMMANDS.TEMPLATE.UPDATE,
                {
                    id: payload.id,
                    template: updatedTemplate,
                }
            );

            if (response.success && response.data) {
                const index = templates.value.findIndex(t => t.id === payload.id);
                if (index !== -1) {
                    templates.value[index] = response.data;
                }
                console.log('[PlanStore] 更新计划模板成功:', payload.id);
                return response.data;
            } else {
                throw new Error(response.message || '更新计划模板失败');
            }
        } catch (err: any) {
            console.error('[PlanStore] 更新计划模板失败:', err);
            error.value = err.message || '更新计划模板失败';
            throw err;
        } finally {
            loading.value = false;
        }
    }

    /**
     * 删除计划模板
     */
    async function deleteTemplate(id: number): Promise<void> {
        loading.value = true;
        error.value = null;

        try {
            const response = await tauriClient.invokeApi<void>(
                TAURI_COMMANDS.TEMPLATE.DELETE,
                { id }
            );

            if (response.success) {
                templates.value = templates.value.filter(t => t.id !== id);
                if (currentPlan.value?.id === id) {
                    currentPlan.value = null;
                }
                console.log('[PlanStore] 删除计划模板成功:', id);
            } else {
                throw new Error(response.message || '删除计划模板失败');
            }
        } catch (err: any) {
            console.error('[PlanStore] 删除计划模板失败:', err);
            error.value = err.message || '删除计划模板失败';
            throw err;
        } finally {
            loading.value = false;
        }
    }

    /**
     * 设置当前选中计划
     */
    function setCurrentPlan(plan: PlanTemplate | null): void {
        currentPlan.value = plan;
    }

    /**
     * 清除错误信息
     */
    function clearError(): void {
        error.value = null;
    }

    /**
     * 重置状态
     */
    function reset(): void {
        templates.value = [];
        currentPlan.value = null;
        loading.value = false;
        error.value = null;
    }

    // ==================== 返回 ====================

    return {
        // State
        templates,
        currentPlan,
        loading,
        error,

        // Getters
        enabledTemplates,
        templatesByType,
        totalCount,
        enabledCount,

        // Actions
        loadTemplates,
        getTemplate,
        createTemplate,
        updateTemplate,
        deleteTemplate,
        setCurrentPlan,
        clearError,
        reset,
    };
});