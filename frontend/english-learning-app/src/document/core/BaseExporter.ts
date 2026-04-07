// src/document/core/BaseExporter.ts
import type { DocumentExporter, ExportData, ExportResult, ExportFormat } from '@/document/core/types';

export abstract class BaseExporter implements DocumentExporter {
    abstract readonly format: ExportFormat;
    abstract readonly mimeType: string;
    abstract readonly extension: string;

    abstract export(data: ExportData): Promise<ExportResult> | ExportResult;

    protected generateFilename(title: string): string {
        const sanitized = title.replace(/[^a-z0-9\u4e00-\u9fa5]/gi, '_');
        return `${sanitized}_${new Date().toISOString().slice(0, 10)}.${this.extension}`;
    }

    protected createBlob(content: string | ArrayBuffer, type?: string): Blob {
        return new Blob([content], {
            type: type || this.mimeType
        });
    }
}