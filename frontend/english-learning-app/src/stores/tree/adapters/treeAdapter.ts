// src/stores/tree/adapters/treeAdapter.ts
import type { RawTreeNode, TreeNode, Highlight, HighlightColor } from '@/api/types';

export interface ParseOptions {
    parseHighlights?: boolean;
    parseBusinessData?: boolean;
}

export class TreeAdapter {
    private options: ParseOptions;

    constructor(options: ParseOptions = {}) {
        this.options = {
            parseHighlights: true,
            parseBusinessData: true,
            ...options,
        };
    }

    parseNode(raw: RawTreeNode): TreeNode {
        const nodeType = this.extractNodeType(raw);

        return {
            id: raw.id,
            name: raw.name,
            nodeType: nodeType,
            parentId: raw.parentId,
            children: raw.children?.map(child => this.parseNode(child)),
            collapsed: raw.collapsed ?? false,
            content: raw.content || '',
            highlightsData: this.options.parseHighlights
                ? this.parseHighlights(raw.highlights)
                : [],
            highlightCount: this.calculateHighlightCount(raw),
            businessData: this.options.parseBusinessData
                ? this.parseBusinessData(raw.businessData)
                : undefined,
            refId: raw.refId,
            createdAt: raw.createdAt,
            updatedAt: raw.updatedAt,
        };
    }

    parseNodeList(rawNodes: RawTreeNode[]): TreeNode[] {
        return rawNodes.map(node => this.parseNode(node));
    }

    buildTree(nodes: TreeNode[]): TreeNode[] {
        const nodeMap = new Map<string | number, TreeNode>();
        const roots: TreeNode[] = [];

        nodes.forEach(node => {
            nodeMap.set(node.id, { ...node, children: [] });
        });

        nodes.forEach(node => {
            const treeNode = nodeMap.get(node.id)!;
            if (node.parentId && nodeMap.has(node.parentId)) {
                const parent = nodeMap.get(node.parentId)!;
                parent.children = parent.children || [];
                parent.children.push(treeNode);
            } else {
                roots.push(treeNode);
            }
        });

        const cleanEmptyChildren = (node: TreeNode): TreeNode => {
            if (node.children?.length === 0) {
                delete node.children;
            } else if (node.children) {
                node.children = node.children.map(cleanEmptyChildren);
            }
            return node;
        };

        return roots.map(cleanEmptyChildren);
    }

    buildTreeFromRaw(rawNodes: RawTreeNode[]): TreeNode[] {
        const parsedNodes = this.parseNodeList(rawNodes);
        return this.buildTree(parsedNodes);
    }

    serializeHighlights(highlights: Highlight[]): string {
        return JSON.stringify(highlights);
    }

    serializeBusinessData(data: Record<string, unknown>): string {
        return JSON.stringify(data);
    }

    private extractNodeType(raw: RawTreeNode): 'folder' | 'template' | 'note' {
        const type = raw.nodeType || raw.type || 'note';
        if (type === 'folder' || type === 'template' || type === 'note') {
            return type;
        }
        console.warn(`Unknown node type: ${type}, defaulting to 'note'`);
        return 'note';
    }

    private parseHighlights(highlights: string | Highlight[] | undefined): Highlight[] {
        if (!highlights) return [];
        if (Array.isArray(highlights)) {
            return highlights.map(h => this.normalizeHighlight(h));
        }
        if (typeof highlights === 'string') {
            try {
                const parsed = JSON.parse(highlights);
                return Array.isArray(parsed)
                    ? parsed.map(h => this.normalizeHighlight(h))
                    : [];
            } catch (e) {
                console.warn('Failed to parse highlights:', highlights);
                return [];
            }
        }
        return [];
    }

    private normalizeHighlight(h: Partial<Highlight>): Highlight {
        return {
            id: h.id ?? Date.now() + Math.random(),
            text: h.text || '',
            color: this.validateColor(h.color),
            timestamp: h.timestamp || new Date().toISOString(),
            contextBefore: h.contextBefore,
            contextAfter: h.contextAfter,
            startPos: h.startPos,
            endPos: h.endPos,
        };
    }

    private validateColor(color: string | undefined): HighlightColor {
        const validColors: HighlightColor[] = ['yellow', 'green', 'red', 'blue'];
        return validColors.includes(color as HighlightColor)
            ? (color as HighlightColor)
            : 'yellow';
    }

    private calculateHighlightCount(raw: RawTreeNode): number {
        if (typeof raw.highlightCount === 'number') return raw.highlightCount;
        const highlights = this.parseHighlights(raw.highlights);
        return highlights.length;
    }

    private parseBusinessData(data: string | Record<string, unknown> | undefined): Record<string, unknown> | undefined {
        if (!data) return undefined;
        if (typeof data === 'object') return data;
        try {
            return JSON.parse(data) as Record<string, unknown>;
        } catch (e) {
            console.warn('Failed to parse businessData:', data);
            return undefined;
        }
    }
}

export const treeAdapter = new TreeAdapter();