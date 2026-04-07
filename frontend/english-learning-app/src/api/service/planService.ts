// src/api/services/planService.ts
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type { PlanTemplate } from '@/api/types';

export const planService = {
    async getAll(): Promise<PlanTemplate[]> {
        const response = await tauriClient.invokeApi<PlanTemplate[]>(
            TAURI_COMMANDS.TEMPLATE.GET_ALL
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch plans');
        }
        return response.data || [];
    },

    async getById(id: number | string): Promise<PlanTemplate> {
        const response = await tauriClient.invokeApi<PlanTemplate>(
            TAURI_COMMANDS.TEMPLATE.GET_BY_ID,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch plan');
        }
        return response.data!;
    },
};