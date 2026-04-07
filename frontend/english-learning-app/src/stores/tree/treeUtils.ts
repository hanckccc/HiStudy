// src/stores/tree/treeUtils.ts
import type { TreeNode, Highlight, HighlightColor } from '@/api/types';
import { reactive } from 'vue'

export function findNodeById(
    nodes: TreeNode[],
    id: number | string
): TreeNode | null {
    for (const node of nodes) {
        if (node.id === id) return node;
        if (node.children) {
            const found = findNodeById(node.children, id);
            if (found) return found;
        }
    }
    return null;
}

export function findNodePath(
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

export function findParentNode(
    nodes: TreeNode[],
    childId: number | string
): TreeNode | null {
    for (const node of nodes) {
        if (node.children?.some(child => child.id === childId)) {
            return node;
        }
        if (node.children) {
            const found = findParentNode(node.children, childId);
            if (found) return found;
        }
    }
    return null;
}

export function removeNodeFromTree(
    nodes: TreeNode[],
    id: number | string
): { success: boolean; removedNode?: TreeNode } {
    const index = nodes.findIndex(n => n.id === id);
    if (index !== -1) {
        const [removed] = nodes.splice(index, 1);
        return { success: true, removedNode: removed };
    }
    for (const node of nodes) {
        if (node.children) {
            const result = removeNodeFromTree(node.children, id);
            if (result.success) return result;
        }
    }
    return { success: false };
}

export function insertNode(
    nodes: TreeNode[],
    parentId: number | string | null,
    newNode: TreeNode
): boolean {
    if (parentId === null) {
        nodes.push(newNode)
        return true
    }
    const parent = findNodeById(nodes, parentId)
    if (!parent) return false

    // 使用 reactive 确保响应式
    if (!parent.children) {
        parent.children = reactive([])
    }
    parent.children.push(newNode)

    // 确保父节点是展开状态，以便立即看到新节点
    parent.collapsed = false

    return true
}

export function updateNodeInTree(
    nodes: TreeNode[],
    id: number | string,
    updates: Partial<TreeNode>
): boolean {
    const node = findNodeById(nodes, id);
    if (!node) return false;
    Object.assign(node, updates);
    return true;
}

export function moveNode(
    nodes: TreeNode[],
    nodeId: number | string,
    newParentId: number | string | null
): boolean {
    const node = findNodeById(nodes, nodeId);
    if (!node) return false;
    const currentParent = findParentNode(nodes, nodeId);
    if (currentParent) {
        currentParent.children = currentParent.children?.filter(c => c.id !== nodeId);
    } else {
        const rootIndex = nodes.findIndex(n => n.id === nodeId);
        if (rootIndex !== -1) nodes.splice(rootIndex, 1);
    }
    node.parentId = newParentId ?? undefined;
    return insertNode(nodes, newParentId, node);
}

export interface HighlightStats {
    yellow: number;
    green: number;
    red: number;
    blue: number;
    total: number;
}

export function addHighlightToNode(
    node: TreeNode,
    highlight: Omit<Highlight, 'id' | 'timestamp'>
): Highlight | null {
    if (!node.highlightsData) {
        node.highlightsData = [];
    }
    const exists = node.highlightsData.some(h => h.text === highlight.text);
    if (exists) return null;
    const newHighlight: Highlight = {
        ...highlight,
        id: Date.now(),
        timestamp: new Date().toISOString(),
    };
    node.highlightsData.push(newHighlight);
    node.highlightCount = node.highlightsData.length;
    return newHighlight;
}

export function removeHighlightFromNode(
    node: TreeNode,
    highlightId: number
): boolean {
    if (!node.highlightsData) return false;
    const index = node.highlightsData.findIndex(h => h.id === highlightId);
    if (index === -1) return false;
    node.highlightsData.splice(index, 1);
    node.highlightCount = Math.max(0, node.highlightsData.length);
    return true;
}

export function calculateHighlightStats(highlights: Highlight[]): HighlightStats {
    return {
        yellow: highlights.filter(h => h.color === 'yellow').length,
        green: highlights.filter(h => h.color === 'green').length,
        red: highlights.filter(h => h.color === 'red').length,
        blue: highlights.filter(h => h.color === 'blue').length,
        total: highlights.length,
    };
}

export function getHighlightsByColor(
    highlights: Highlight[],
    color: HighlightColor
): Highlight[] {
    return highlights.filter(h => h.color === color);
}

export interface TreeStats {
    totalNodes: number;
    folderCount: number;
    noteCount: number;
    templateCount: number;
    totalHighlights: number;
    maxDepth: number;
}

export function calculateTreeStats(nodes: TreeNode[]): TreeStats {
    const stats: TreeStats = {
        totalNodes: 0,
        folderCount: 0,
        noteCount: 0,
        templateCount: 0,
        totalHighlights: 0,
        maxDepth: 0,
    };

    function traverse(nodeList: TreeNode[], depth: number) {
        stats.maxDepth = Math.max(stats.maxDepth, depth);
        for (const node of nodeList) {
            stats.totalNodes++;
            stats.totalHighlights += node.highlightCount || 0;
            switch (node.type) {
                case 'folder': stats.folderCount++; break;
                case 'note': stats.noteCount++; break;
                case 'template': stats.templateCount++; break;
            }
            if (node.children) {
                traverse(node.children, depth + 1);
            }
        }
    }

    traverse(nodes, 1);
    return stats;
}

export interface CreateNodeOptions {
    id?: number | string;
    content?: string;
    businessData?: Record<string, unknown>;
    collapsed?: boolean;
}

export function createNode(
    type: 'folder' | 'template' | 'note',
    name: string,
    parentId?: number | string,
    options: CreateNodeOptions = {}
): TreeNode {
    const baseNode: TreeNode = {
        id: options.id ?? Date.now(),
        name,
        type,
        parentId,
        collapsed: options.collapsed ?? false,
        content: '',
        highlightsData: [],
        highlightCount: 0,
        createdAt: new Date().toISOString(),
    };

    if (type === 'folder') {
        baseNode.children = [];
    }

    if (type === 'note') {
        baseNode.content = options.content || '';
    }

    if (options.businessData) {
        baseNode.businessData = options.businessData;
    }

    return baseNode;
}