// src/api/services/studyService.ts
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type { StudyRecord, CreateStudyPayload } from '@/api/types';

export const studyService = {
    async getAll(): Promise<StudyRecord[]> {
        const response = await tauriClient.invokeApi<StudyRecord[]>(
            TAURI_COMMANDS.STUDY.GET_ALL
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to fetch studies');
        }
        return response.data || [];
    },

    async create(payload: CreateStudyPayload): Promise<number> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.STUDY.CREATE,
            { request: payload }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to create study record');
        }
        return response.data || 0;
    },

    async delete(id: number): Promise<void> {
        const response = await tauriClient.invokeApi<number>(
            TAURI_COMMANDS.STUDY.DELETE,
            { id }
        );
        if (!response.success) {
            throw new Error(response.message || 'Failed to delete study record');
        }
    },
};