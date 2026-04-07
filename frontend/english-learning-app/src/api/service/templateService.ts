// src/api/services/templateService.ts
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type { PlanTemplate, CreateTemplatePayload, UpdateTemplatePayload } from '@/api/types';

export const templateService = {
    async getAll(): Promise<PlanTemplate[]> {
        const response = await tauriClient.invokeApi<PlanTemplate[]>(
            TAURI_COMMANDS.TEMPLATE.GET_ALL
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch templates');
        }
        return response.data;
    },

    async create(payload: CreateTemplatePayload): Promise<number> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TEMPLATE.CREATE,
            { request: payload }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to create template');
        }
        return response.data;
    },

    async update(payload: UpdateTemplatePayload): Promise<number> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TEMPLATE.UPDATE,
            { request: payload }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to update template');
        }
        return response.data;
    },

    async delete(id: number): Promise<void> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.TEMPLATE.DELETE,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to delete template');
        }
    },
};