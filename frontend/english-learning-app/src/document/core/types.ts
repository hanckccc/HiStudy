// src/document/core/types.ts
import type { HighlightColor } from '@/api/types';

export type ExportFormat = 'pdf' | 'word' | 'markdown' | 'txt' | 'anki';

export interface ExportData {
    title: string;
    content: string;
    highlights?: Array<{
        text: string;
        color: HighlightColor;
    }>;
    metadata?: Record<string, unknown>;
}

export interface ExportResult {
    blob: Blob;
    filename: string;
    mimeType: string;
}

export interface DocumentExporter {
    readonly format: ExportFormat;
    readonly mimeType: string;
    readonly extension: string;
    export(data: ExportData): Promise<ExportResult> | ExportResult;
}

export interface ExporterFactory {
    create(format: ExportFormat): DocumentExporter;
    supports(format: string): boolean;
    getSupportedFormats(): ExportFormat[];
}