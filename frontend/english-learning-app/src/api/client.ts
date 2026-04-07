// src/api/client.ts
import { invoke } from '@tauri-apps/api/tauri';
import type { ApiResponse } from '@/api/types';

export class TauriClientError extends Error {
    constructor(
        message: string,
        public readonly command: string,
        public readonly cause?: unknown
    ) {
        super(message);
        this.name = 'TauriClientError';
    }
}

interface ClientConfig {
    enableLogging?: boolean;
    onError?: (error: TauriClientError) => void;
}

class TauriClient {
    private config: ClientConfig;

    constructor(config: ClientConfig = {}) {
        this.config = {
            enableLogging: true,
            ...config,
        };
    }

    async invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
        if (this.config.enableLogging) {
            console.log(`[Tauri] → ${command}`, args);
        }

        try {
            const result = await invoke<T>(command, args);
            if (this.config.enableLogging) {
                console.log(`[Tauri] ← ${command}:`, result);
            }
            return result;
        } catch (error) {
            const clientError = new TauriClientError(
                `Command "${command}" failed: ${String(error)}`,
                command,
                error
            );
            if (this.config.enableLogging) {
                console.error(`[Tauri] ✖ ${command}:`, error);
            }
            this.config.onError?.(clientError);
            throw clientError;
        }
    }

    async invokeApi<T>(command: string, args?: Record<string, unknown>): Promise<ApiResponse<T>> {
        try {
            const result = await this.invoke<ApiResponse<T>>(command, args);
            if (result && typeof result === 'object' && 'success' in result) {
                return result;
            }
            return { success: true, data: result as T };
        } catch (error) {
            return {
                success: false,
                message: error instanceof Error ? error.message : String(error),
            };
        }
    }
}

export const tauriClient = new TauriClient();

export function createTauriClient(config?: ClientConfig): TauriClient {
    return new TauriClient(config);
}