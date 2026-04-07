// src/api/service/ragService.ts

import { invoke } from '@tauri-apps/api/tauri';
import type { SearchRequest, SearchResponse } from '@/api/types';

const ragService = {
    /**
     * 索引笔记到向量库
     */
    async indexNote(nodeId: number, title: string, content: string): Promise<string[]> {
        const response = await invoke<{
            success: boolean;
            data?: string[];
            message?: string;
        }>('rag_index_note', {
            nodeId,
            title,
            content
        });

        if (!response.success) {
            throw new Error(response.message || '索引失败');
        }
        return response.data || [];
    },

    /**
     * 语义检索
     */
    async search(request: SearchRequest): Promise<SearchResponse> {
        const response = await invoke<{
            success: boolean;
            data?: SearchResponse;
            message?: string;
        }>('rag_search_cmd', {  // ✅ 对应后端命令
            query: request.query,
            topK: request.topK || 5,
            filterNodeIds: request.filterNodeIds
        });

        if (!response.success) {
            throw new Error(response.message || '检索失败');
        }
        return response.data!;
    },

    /**
     * 删除笔记索引
     */
    async deleteNodeIndex(nodeId: number): Promise<boolean> {
        const response = await invoke<{
            success: boolean;
            data?: boolean;
            message?: string;
        }>('rag_delete_node_index', { nodeId });

        if (!response.success) {
            throw new Error(response.message || '删除失败');
        }
        return response.data || false;
    },

    /**
     * 健康检查
     */
    async healthCheck(): Promise<boolean | undefined> {
        const response = await invoke<{
            success: boolean;
            data?: boolean;
            message?: string;
        }>('rag_health_check', {});
        return response.success && response.data;
    }
};
export default ragService