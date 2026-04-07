// src/api/service/memoryService.ts
import {tauriClient} from '@/api/client';
import {TAURI_COMMANDS} from '@/api/commands';
import type {
    MemoryUnit,
    MemoryDashboardStats,
    LinkedNoteSummary,
    ReviewSession,
    SubmitReviewRequest,
    SubmitReviewResponse,
    BatchCreateMemoryUnitsRequest,
    DueReviewResponse,
    SessionProgress,
    Highlight,
    HighlightWithCardStatus,
    CreateHighlightRequest,
    BatchDeleteHighlightsRequest,
    Mask
} from '../types';

export const memoryService = {
    // ==================== 高亮管理 ====================

    /**
     * 创建高亮 - 实时保存到数据库
     */
    async createHighlight(request: CreateHighlightRequest): Promise<Highlight> {
        console.log('[memoryService] createHighlight:', request);

        const response = await tauriClient.invokeApi<Highlight>(
            TAURI_COMMANDS.MEMORY.CREATE_HIGHLIGHT,
            {request}
        );

        if (!response.success) {
            throw new Error(response.message || '创建高亮失败');
        }
        return response.data!;
    },
    /**
     * 获取笔记的所有高亮
     */
    async getHighlightsByNode(nodeId: number): Promise<Highlight[]> {
        console.log('[memoryService] getHighlightsByNode:', nodeId);

        const response = await tauriClient.invokeApi<Highlight[]>(
            TAURI_COMMANDS.MEMORY.GET_HIGHLIGHTS,
            {nodeId}
        );

        if (!response.success) {
            throw new Error(response.message || '获取高亮失败');
        }
        return response.data || [];
    },
    /**
     * 获取高亮对应的记忆单元状态（新增）
     */
    async getHighlightsCardStatus(nodeId: number): Promise<Map<number, number>> {
        console.log('[memoryService] getHighlightsCardStatus:', nodeId);

        // 获取该笔记下所有记忆单元
        const response = await tauriClient.invokeApi<{highlightId: number, unitId: number}[]>(
            'get_highlight_unit_mappings_cmd',  // 需要后端实现此命令
            {nodeId}
        );

        if (!response.success) {
            // 如果后端没有实现，返回空Map，不影响功能
            console.warn('获取高亮卡片状态失败:', response.message);
            return new Map();
        }

        // 转换为 Map<highlightId, unitId>
        const statusMap = new Map<number, number>();
        response.data?.forEach(item => {
            statusMap.set(item.highlightId, item.unitId);
        });

        return statusMap;
    },
    /**
     * 删除高亮
     */
    async deleteHighlight(highlightId: number): Promise<void> {
        console.log('[memoryService] deleteHighlight:', highlightId);

        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.MEMORY.DELETE_HIGHLIGHT,
            {highlightId}
        );

        if (!response.success) {
            throw new Error(response.message || '删除高亮失败');
        }
    },

    /**
     * 批量删除高亮
     */
    async batchDeleteHighlights(highlightIds: number[]): Promise<void> {
        console.log('[memoryService] batchDeleteHighlights:', highlightIds);

        const request: BatchDeleteHighlightsRequest = {
            highlight_ids : highlightIds
        };
        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.MEMORY.BATCH_DELETE_HIGHLIGHTS,
            {request}
        );

        if (!response.success) {
            throw new Error(response.message || '批量删除高亮失败');
        }
    },

    // ==================== 记忆单元管理 ====================

    /**
     * 从单个高亮创建记忆单元
     */
    async createFromHighlight(
        highlightId: number,
        nodeId: number,
        planId?: number
    ): Promise<number> {
        console.log('[memoryService] createFromHighlight:', {highlightId, nodeId, planId});

        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.MEMORY.CREATE_UNIT,
            {
                request: {
                    highlight_id : highlightId,
                    node_id : nodeId,
                    plan_id : planId
                }
            }
        );

        if (!response.success) {
            throw new Error(response.message || '创建记忆单元失败');
        }
        return response.data || 0;
    },
    /**
     * 获取笔记的所有记忆单元（新增）
     */
    async getMemoryUnitsByNode(nodeId: number): Promise<MemoryUnit[]> {
        console.log('[memoryService] getMemoryUnitsByNode:', nodeId);

        const response = await tauriClient.invokeApi<MemoryUnit[]>(
            'get_memory_units_by_node_cmd',  // 需要后端实现此命令
            {nodeId}
        );

        if (!response.success) {
            throw new Error(response.message || '获取记忆单元失败');
        }
        return response.data || [];
    },
    /**
     * 从多个高亮批量创建记忆单元
     */
    async batchCreateFromHighlights(
        highlightIds: number[],
        nodeId: number,
        planId?: number
    ): Promise<number[]> {
        console.log('[memoryService] batchCreateFromHighlights:', {highlightIds, nodeId, planId});

        const request: BatchCreateMemoryUnitsRequest = {
            node_id: nodeId,
            highlight_ids: highlightIds,
            plan_id: planId,
        };

        const response = await tauriClient.invokeApi<number[]>(
            TAURI_COMMANDS.MEMORY.BATCH_CREATE_UNITS,
            {request}
        );

        if (!response.success) {
            throw new Error(response.message || '批量创建失败');
        }
        return response.data || [];
    },

    /**
     * 获取待复习的记忆单元
     */
    async getDueUnits(
        planId?: number,
        nodeId?: number,
        limit: number = 50
    ): Promise<MemoryUnit[]> {
        console.log('[memoryService] getDueUnits:', {planId, nodeId, limit});

        const response = await tauriClient.invokeApi<MemoryUnit[]>(
            TAURI_COMMANDS.MEMORY.GET_DUE_UNITS,
            {planId, nodeId, limit}
        );

        if (!response.success) {
            throw new Error(response.message || '获取待复习失败');
        }
        return response.data || [];
    },

    /**
     * 获取待复习概览
     */
    async getDueOverview(planId?: number): Promise<DueReviewResponse> {
        console.log('[memoryService] getDueOverview:', planId);

        const units = await this.getDueUnits(planId, undefined, 1000);

        const newCount = units.filter(u => u.status === 'new').length;
        const reviewCount = units.filter(u => u.status === 'review').length;
        const lapsedCount = units.filter(u => u.status === 'lapsed').length;

        const estimatedMinutes = Math.ceil(
            newCount * 2 + (reviewCount + lapsedCount) * 1.2
        );

        return {
            totalDue: units.length,
            newCount,
            reviewCount,
            lapsedCount,
            estimatedMinutes,
            units: units.slice(0, 50),
        };
    },

    // ==================== 复习流程 ====================

    /**
     * 创建复习会话
     */
    async createSession(
        planId?: number,
        linkedPomodoroConfigId?: number
    ): Promise<ReviewSession> {
        console.log('[memoryService] createSession:', {planId, linkedPomodoroConfigId});

        const response = await tauriClient.invokeApi<ReviewSession>(
            TAURI_COMMANDS.MEMORY.CREATE_SESSION,
            {planId, linkedPomodoroConfigId}
        );

        if (!response.success) {
            throw new Error(response.message || '创建会话失败');
        }
        return response.data!;
    },

    /**
     * 提交复习评分
     */
    async submitReview(request: SubmitReviewRequest): Promise<SubmitReviewResponse> {
        console.log('[memoryService] submitReview:', request);

        const response = await tauriClient.invokeApi<SubmitReviewResponse>(
            TAURI_COMMANDS.MEMORY.SUBMIT_REVIEW,
            {request}
        );

        if (!response.success) {
            throw new Error(response.message || '提交复习失败');
        }
        return response.data!;
    },

    /**
     * 快速评分（简化版）
     */
    async quickRate(
        unitId: number,
        qualityScore: number,
        sessionId: string,
        revealed: boolean = true
    ): Promise<SubmitReviewResponse> {
        return this.submitReview({
            unitId,
            qualityScore,
            responseTimeMs: undefined,
            revealed,
            sessionId,
        });
    },

    // ==================== 统计与Dashboard ====================

    /**
     * 获取记忆系统统计面板数据
     */
    async getDashboardStats(planId?: number): Promise<MemoryDashboardStats> {
        console.log('[memoryService] getDashboardStats:', planId);

        const response = await tauriClient.invokeApi<MemoryDashboardStats>(
            TAURI_COMMANDS.MEMORY.GET_DASHBOARD,
            {planId}
        );

        if (!response.success) {
            throw new Error(response.message || '获取统计失败');
        }
        return response.data!;
    },

    // ==================== 计划-笔记关联 ====================

    /**
     * 获取计划关联的笔记
     */
    async getLinkedNotes(planId: number): Promise<LinkedNoteSummary[]> {
        console.log('[memoryService] getLinkedNotes 调用开始, planId:', planId);

        const response = await tauriClient.invokeApi<LinkedNoteSummary[]>(
            TAURI_COMMANDS.MEMORY.GET_LINKED_NOTES,
            {planId}
        );

        console.log('[memoryService] getLinkedNotes 原始响应:', {
            success: response.success,
            dataLength: response.data?.length,
            data: response.data
        });

        if (!response.success) {
            console.error('[memoryService] getLinkedNotes 失败:', response.message);
            throw new Error(response.message || '获取关联笔记失败');
        }

        const rawData = response.data || [];
        const validatedData = rawData.map((item: any) => ({
            nodeId: item.node_id ?? item.nodeId,
            nodeName: item.node_name ?? item.nodeName,
            totalUnits: item.total_units ?? item.totalUnits ?? 0,
            dueUnits: item.due_units ?? item.dueUnits ?? 0,
            masteredRate: item.mastered_rate ?? item.masteredRate ?? 0,
        }));

        console.log('[memoryService] getLinkedNotes 处理完成, 返回', validatedData.length, '条数据');
        return validatedData;
    },

    /**
     * 关联笔记到计划
     */
    async linkNoteToPlan(planId: number, nodeId: number): Promise<void> {
        console.log('[memoryService] linkNoteToPlan 调用开始:', {planId, nodeId});

        const response = await tauriClient.invokeApi<void>(
            TAURI_COMMANDS.MEMORY.LINK_NOTE,
            {planId, nodeId}
        );

        console.log('[memoryService] linkNoteToPlan 响应:', {
            success: response.success,
            message: response.message
        });

        if (!response.success) {
            throw new Error(response.message || '关联笔记失败');
        }

        console.log('[memoryService] linkNoteToPlan 成功');
    },

    // ==================== 工具方法 ====================

    /**
     * 计算下次复习时间（前端预估）
     */
    calculateNextReview(
        currentInterval: number,
        easeFactor: number,
        qualityScore: number
    ): { interval: number; nextDate: Date } {
        let newInterval: number;
        let newEase = easeFactor;

        if (qualityScore >= 3) {
            if (currentInterval === 0) {
                newInterval = 1;
            } else if (currentInterval === 1) {
                newInterval = 6;
            } else {
                newInterval = Math.round(currentInterval * easeFactor);
            }
            newEase = easeFactor + (0.1 - (5 - qualityScore) * (0.08 + (5 - qualityScore) * 0.02));
        } else {
            newInterval = 1;
            newEase = Math.max(1.3, easeFactor - 0.8);
        }

        const nextDate = new Date();
        nextDate.setDate(nextDate.getDate() + newInterval);

        return {interval: newInterval, nextDate};
    },

    /**
     * 格式化间隔时间为可读文本
     */
    formatInterval(days: number): string {
        if (days === 0) return '今天';
        if (days === 1) return '1天后';
        if (days < 7) return `${days}天后`;
        if (days < 30) return `${Math.ceil(days / 7)}周后`;
        if (days < 365) return `${Math.ceil(days / 30)}个月后`;
        return `${Math.floor(days / 365)}年后`;
    },

    /**
     * 获取颜色标签
     */
    getColorLabel(color: string): string {
        const colorMap: Record<string, string> = {
            yellow: '重点',
            green: '掌握',
            red: '难点',
            blue: '疑问',
        };
        return colorMap[color] || '未知';
    },

    /**
     * 获取SRS初始参数（根据颜色）
     */
    getSrsParamsByColor(color: string): { interval: number; ease: number } {
        const params: Record<string, { interval: number; ease: number }> = {
            yellow: {interval: 1, ease: 2.3},
            green: {interval: 3, ease: 2.5},
            red: {interval: 1, ease: 2.0},
            blue: {interval: 1, ease: 2.2},
        };
        return params[color] || {interval: 1, ease: 2.5};
    },
    // 在 memoryService 中添加：
// ==================== 遮罩管理 ====================

    /**
     * 获取节点的遮罩列表
     */
    async getMasksByNode(nodeId: number): Promise<Mask[]> {
        console.log('[memoryService] getMasksByNode:', nodeId);

        const response = await tauriClient.invokeApi<Mask[]>(
            'get_masks_by_node_cmd',
            { nodeId }
        );

        if (!response.success) {
            throw new Error(response.message || '获取遮罩失败');
        }
        return response.data || [];
    },

    /**
     * 保存节点的遮罩列表
     */
    async saveMasks(nodeId: number, masks: Mask[]): Promise<void> {
        console.log('[memoryService] saveMasks:', { nodeId, count: masks.length });

        const response = await tauriClient.invokeApi<void>(
            'save_masks_cmd',
            {
                request: {
                    node_id: nodeId,
                    masks: masks.map(m => ({
                        id: m.id,
                        x: m.x,
                        y: m.y,
                        width: m.width,
                        height: m.height,
                        color: m.color,
                        text: m.text,
                        revealed: m.revealed,
                        created_at: m.createdAt,
                    }))
                }
            }
        );

        if (!response.success) {
            throw new Error(response.message || '保存遮罩失败');
        }
    },
};