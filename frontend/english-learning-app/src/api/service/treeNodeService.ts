// src/api/services/treeNodeService.ts
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type {
    RawTreeNode,
    CreateNodePayload,
    UpdateNodePayload,
    NodeType,
    HighlightColor
} from '@/api';

// 节点类型配置（与后端对应）
interface NodeTypeConfig {
    requiresParent: boolean;
    allowsContent: boolean;
    allowsHighlights: boolean;
    requiresBusinessData: boolean;
    description: string;
}

const NODE_TYPE_CONFIG: Record<NodeType, NodeTypeConfig> = {
    folder: {
        requiresParent: false,
        allowsContent: false,
        allowsHighlights: false,
        requiresBusinessData: false,
        description: '文件夹',
    },
    note: {
        requiresParent: true,
        allowsContent: true,
        allowsHighlights: true,
        requiresBusinessData: false,
        description: '普通笔记',
    },
    template: {
        requiresParent: true,
        allowsContent: true,
        allowsHighlights: false,
        requiresBusinessData: true,
        description: '学习计划',
    },
};

// 高亮数据结构
export interface HighlightData {
    id?: number;
    text: string;
    color: HighlightColor;
    timestamp?: string;
    contextBefore?: string;
    contextAfter?: string;
    startPos?: number;
    endPos?: number;
}

// 业务数据类型
export interface PlanTemplateData {
    planName: string;
    taskType: string;
    planFrequency: string;
    targetValue: number;
    rewardPoints: number;
    penaltyPoints: number;
    description?: string;
    disabled: boolean;
}

export type BusinessData =
    | { type: 'plan_template'; data: PlanTemplateData }
// 未来扩展其他类型

// 创建请求类型
export interface CreateNodeRequest {
    parentId?: number | null;
    name: string;
    nodeType: NodeType;
    content?: string;
    highlights?: HighlightData[];
    businessData?: BusinessData;
}

// 创建结果类型
export interface CreateNodeResult {
    id: number;
    parentId?: number;
    name: string;
    nodeType: string;
    content?: string;
    highlights?: string;
    businessData?: string;
    refId?: number;
    collapsed: boolean;
    createdAt: string;
}

export const treeNodeService = {
    /**
     * 获取所有树节点
     */
    async getAll(): Promise<RawTreeNode[]> {
        const response = await tauriClient.invokeApi<RawTreeNode[]>(
            TAURI_COMMANDS.TREE_NODE.GET_ALL
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch tree nodes');
        }
        return response.data || [];
    },

    /**
     * 创建树节点 - 类型安全版本
     */
    async create(request: CreateNodeRequest): Promise<CreateNodeResult> {
        const { nodeType, parentId, name, content, highlights, businessData } = request;

        // 1. 提取并验证 parentId
        const extractedParentId = this.extractParentId(parentId);
        const config = NODE_TYPE_CONFIG[nodeType];

        // 2. 前端校验（与后端双重验证）
        this.validateCreateRequest(config, extractedParentId, name, businessData);

        // 3. 构建请求体
        const requestBody = this.buildCreateRequest({
            parentId: extractedParentId,
            name,
            nodeType,
            content,
            highlights,
            businessData,
            config,
        });

        console.log('[TreeNodeService] 创建节点:', requestBody);

        const response = await tauriClient.invokeApi<CreateNodeResult>(
            TAURI_COMMANDS.TREE_NODE.CREATE,
            { request: requestBody }
        );

        if (!response.success) {
            throw new Error(response.message || `Failed to create ${config.description}`);
        }

        console.log('[TreeNodeService] 创建成功:', response.data);
        return response.data!;
    },

    /**
     * 统一提取 parentId
     */
    extractParentId(rawParentId: unknown): number | null {
        if (rawParentId === null || rawParentId === undefined) {
            return null;
        }

        // 处理数字
        if (typeof rawParentId === 'number') {
            return rawParentId;
        }

        // 处理字符串数字
        if (typeof rawParentId === 'string' && /^\d+$/.test(rawParentId)) {
            return parseInt(rawParentId, 10);
        }

        // 处理对象（如 {id: number} 或 Proxy）
        if (typeof rawParentId === 'object' && rawParentId !== null) {
            const obj = rawParentId as Record<string, unknown>;

            if ('id' in obj && typeof obj.id === 'number') {
                return obj.id;
            }
            if ('_value' in obj && typeof obj._value === 'number') {
                return obj._value;
            }
        }

        return null;
    },

    /**
     * 验证创建请求
     */
    validateCreateRequest(
        config: NodeTypeConfig,
        parentId: number | null,
        name: string,
        businessData?: BusinessData
    ): void {
        // 验证名称
        if (!name || name.trim().length === 0) {
            throw new Error(`${config.description}名称不能为空`);
        }

        console.log("--------------------",parentId)

        // 验证父节点
        if (config.requiresParent && parentId === null) {
            throw new Error(`${config.description}必须指定父文件夹`);
        }

        // 验证业务数据
        if (config.requiresBusinessData && !businessData) {
            throw new Error(`${config.description}必须提供业务数据`);
        }

        if (!config.requiresBusinessData && businessData) {
            console.warn(`${config.description}不需要业务数据，传入的数据将被忽略`);
        }
    },

    /**
     * 构建创建请求体
     */
    buildCreateRequest(params: {
        parentId: number | null;
        name: string;
        nodeType: NodeType;
        content?: string;
        highlights?: HighlightData[];
        businessData?: BusinessData;
        config: NodeTypeConfig;
    }): Record<string, unknown> {
        const { parentId, name, nodeType, content, highlights, businessData, config } = params;

        const baseRequest: Record<string, unknown> = {
            parentId,
            name: name.trim(),
            nodeType,
        };

        // 根据类型差异化处理
        switch (nodeType) {
            case 'folder':
                // 文件夹：极简
                return baseRequest;

            case 'note':
                // 笔记：添加内容和高亮
                return {
                    ...baseRequest,
                    content: content || '',
                    highlights: highlights || [],
                };

            case 'template':
                // 模板：添加业务数据
                if (!businessData) {
                    throw new Error('Template类型必须提供businessData');
                }
                return {
                    ...baseRequest,
                    content: content || '', // 可选描述
                    businessData,
                };

            default:
                throw new Error(`不支持的节点类型: ${nodeType}`);
        }
    },

    /**
     * 更新节点
     */
    async update(payload: UpdateNodePayload): Promise<number> {
        const { id, ...rest } = payload;
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TREE_NODE.UPDATE,
            { id, request: rest }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to update node');
        }
        return response.data || 0;
    },

    /**
     * 删除节点
     */
    async delete(id: number | string): Promise<void> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TREE_NODE.DELETE,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to delete node');
        }
    },

    /**
     * 移动节点
     */
    async move(id: number | string, parentId?: number | string): Promise<void> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TREE_NODE.MOVE,
            { id, parent_id: parentId }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to move node');
        }
    },

    // ==================== 便捷方法 ====================

    /**
     * 创建文件夹
     */
    async createFolder(name: string, parentId?: number | null): Promise<CreateNodeResult> {
        return this.create({
            nodeType: 'folder',
            name,
            parentId: parentId ?? null,
        });
    },

    /**
     * 创建笔记
     */
    async createNote(
        name: string,
        parentId: number,
        content?: string,
        highlights?: HighlightData[]
    ): Promise<CreateNodeResult> {
        return this.create({
            nodeType: 'note',
            name,
            parentId,
            content,
            highlights,
        });
    },

    /**
     * 创建学习计划（模板）
     */
    async createTemplate(
        name: string,
        parentId: number,
        templateData: PlanTemplateData,
        description?: string
    ): Promise<CreateNodeResult> {
        return this.create({
            nodeType: 'template',
            name,
            parentId,
            content: description,
            businessData: {
                type: 'plan_template',
                data: templateData,
            },
        });
    },
};