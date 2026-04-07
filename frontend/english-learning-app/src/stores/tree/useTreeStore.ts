// src/stores/tree/useTreeStore.ts
import { ref, computed,reactive, nextTick } from 'vue';
import { defineStore } from 'pinia';
import { treeNodeService } from '@/api/service/treeNodeService';
import type { TreeNode, Highlight } from '@/api/types';
import { treeAdapter } from './adapters/treeAdapter';
import {
    findNodeById,
    removeNodeFromTree,
    insertNode,
    moveNode,
    addHighlightToNode,
    removeHighlightFromNode,
    calculateHighlightStats,
    createNode,
    type CreateNodeOptions,
} from './treeUtils';

export const useTreeStore = defineStore('tree', () => {
    const treeData = ref<TreeNode[]>([]);
    const activeNodeId = ref<number | string>('');
    const loading = ref(false);
    const error = ref<string | null>(null);

    const activeNode = computed(() =>
        activeNodeId.value ? findNodeById(treeData.value, activeNodeId.value) : null
    );

    const activeNodePath = computed(() =>
        activeNodeId.value
            ? findNodePath(treeData.value, activeNodeId.value)
            : null
    );

    const activeNodeStats = computed(() => {
        if (!activeNode.value?.highlightsData) return null;
        return calculateHighlightStats(activeNode.value.highlightsData);
    });

    const hasUnsavedChanges = ref(false);

    async function initializeTree() {
        loading.value = true;
        error.value = null;
        try {
            const rawNodes = await treeNodeService.getAll();
            treeData.value = treeAdapter.buildTreeFromRaw(rawNodes);
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to load tree';
            console.error('Failed to initialize tree:', err);
        } finally {
            loading.value = false;
        }
    }

    function setActiveNode(id: number | string) {
        activeNodeId.value = id;
    }

    function toggleNodeCollapse(id: number | string) {
        const node = findNodeById(treeData.value, id);
        if (node) {
            node.collapsed = !node.collapsed;
            hasUnsavedChanges.value = true;
        }
    }

    /**
     * 创建新节点 - 关键修复：确保 parentId 正确传递，businessData 格式正确
     */
    async function createNewNode(
        type: 'folder' | 'template' | 'note',
        name: string,
        parentId?: number | string,
        options?: CreateNodeOptions
    ): Promise<TreeNode> {
        console.log('[TreeStore.createNewNode] ========== 开始 ==========')
        console.log('[TreeStore.createNewNode] 输入参数:', {
            type, name, parentId, options
        })

        // 处理 parentId
        let validParentId: number | string | null = null;
        if (parentId !== undefined && parentId !== null) {
            if (typeof parentId === 'string' && /^\d+$/.test(parentId)) {
                validParentId = parseInt(parentId, 10);
            } else {
                validParentId = parentId;
            }
        }
        console.log("validParentId :: ",validParentId === null)
        console.log("type :: ",type !== 'folder')
        console.log("validParentId :: ",validParentId === undefined)
        if (type !== 'folder' && (validParentId === null || validParentId === undefined)) {
            throw new Error(`${type} 必须指定父文件夹`);
        }

        try {
            // 构建请求参数
            const requestParams: any = {
                parentId: validParentId,
                name,
                nodeType: type,
                content: options?.content,
            };

            if (options?.businessData) {
                requestParams.businessData = {
                    type: options.businessData.type,
                    data: options.businessData.data
                };
            }

            console.log('[TreeStore.createNewNode] 调用 service.create:', requestParams)

            // 先调用 API 创建
            const result = await treeNodeService.create(requestParams);

            console.log('[TreeStore.createNewNode] service 返回:', result)

            // 关键修复：使用 API 返回的数据创建节点，确保 ID 正确
            const newNode = reactive(createNode(type, name, validParentId ?? undefined, {
                id: result.id,  // 使用服务端返回的真实 ID
                content: options?.content,
                businessData: options?.businessData,
                collapsed: false
            }));

            // 如果有 refId，也更新到节点
            if (result.refId) {
                newNode.refId = result.refId;
            }

            // 插入到树中
            const inserted = insertNode(treeData.value, validParentId ?? null, newNode);

            if (!inserted) {
                console.error('[TreeStore.createNewNode] 插入节点失败')
                throw new Error('插入节点失败');
            }

            // 关键修复：确保父节点展开，以便立即看到新节点
            if (validParentId) {
                const parent = findNodeById(treeData.value, validParentId);
                if (parent) {
                    parent.collapsed = false;
                }
            }

            // 强制触发响应式更新
            await nextTick();

            console.log('[TreeStore.createNewNode] 节点已插入树中:', newNode)

            return newNode;

        } catch (err) {
            console.error('[TreeStore.createNewNode] 创建失败:', err)
            throw err;
        }
    }

    async function deleteNode(id: number | string): Promise<boolean> {
        try {
            await treeNodeService.delete(id);
            const result = removeNodeFromTree(treeData.value, id);
            if (result.success && activeNodeId.value === id) {
                activeNodeId.value = '';
            }
            return result.success;
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to delete node';
            return false;
        }
    }

    async function updateNodeContent(
        id: number | string,
        content: string
    ): Promise<boolean> {
        const node = findNodeById(treeData.value, id);
        if (!node) return false;
        try {
            await treeNodeService.update({
                id,
                name: node.name,
                content,
                highlights: node.highlightsData,
            });
            node.content = content;
            node.updatedAt = new Date().toISOString();
            return true;
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to update content';
            return false;
        }
    }

    async function renameNode(
        id: number | string,
        newName: string
    ): Promise<boolean> {
        const node = findNodeById(treeData.value, id);
        if (!node) return false;
        try {
            await treeNodeService.update({
                id,
                name: newName,
                content: node.content,
                highlights: treeAdapter.serializeHighlights(node.highlightsData),
            });
            node.name = newName;
            node.updatedAt = new Date().toISOString();
            return true;
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to rename node';
            return false;
        }
    }

    async function moveNodeTo(
        nodeId: number | string,
        newParentId?: number | string
    ): Promise<boolean> {
        try {
            await treeNodeService.move(nodeId, newParentId);
            const success = moveNode(treeData.value, nodeId, newParentId ?? null);
            if (success) {
                hasUnsavedChanges.value = true;
            }
            return success;
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to move node';
            return false;
        }
    }

    async function addHighlight(
        nodeId: number | string,
        highlightData: Omit<Highlight, 'id' | 'timestamp'>
    ): Promise<Highlight | null> {
        const node = findNodeById(treeData.value, nodeId);
        if (!node) return null;
        const highlight = addHighlightToNode(node, highlightData);
        if (!highlight) return null;
        try {
            await treeNodeService.update({
                id: nodeId,
                name: node.name,
                content: node.content,
                highlights: node.highlightsData,
            });
            return highlight;
        } catch (err) {
            removeHighlightFromNode(node, highlight.id);
            error.value = err instanceof Error ? err.message : 'Failed to save highlight';
            return null;
        }
    }

    async function removeHighlight(
        nodeId: number | string,
        highlightId: number
    ): Promise<boolean> {
        const node = findNodeById(treeData.value, nodeId);
        if (!node) return false;
        const removed = removeHighlightFromNode(node, highlightId);
        if (!removed) return false;
        try {
            await treeNodeService.update({
                id: nodeId,
                name: node.name,
                content: node.content,
                highlights: treeAdapter.serializeHighlights(node.highlightsData),
            });
            return true;
        } catch (err) {
            error.value = err instanceof Error ? err.message : 'Failed to remove highlight';
            return false;
        }
    }

    async function refreshNode(nodeId: number | string): Promise<boolean> {
        await initializeTree();
        return true;
    }

    function findNodePath(
        nodes: TreeNode[],
        id: number | string,
        path: TreeNode[] = []
    ): TreeNode[] | null {
        for (const node of nodes) {
            if (node.id === id) return [...path, node];
            if (node.children) {
                const found = findNodePath(node.children, id, [...path, node]);
                if (found) return found;
            }
        }
        return null;
    }

    return {
        treeData,
        activeNodeId,
        loading,
        error,
        hasUnsavedChanges,
        activeNode,
        activeNodePath,
        activeNodeStats,
        initializeTree,
        setActiveNode,
        toggleNodeCollapse,
        createNewNode,
        deleteNode,
        updateNodeContent,
        renameNode,
        moveNodeTo,
        addHighlight,
        removeHighlight,
        refreshNode,
    };
});

export type TreeStore = ReturnType<typeof useTreeStore>;