// src/document/exporters/BinaryExporter.ts
import { BaseExporter } from '@/document/core/BaseExporter';
import { tauriClient } from '@/api/client';
import { TAURI_COMMANDS } from '@/api/commands';
import type { ExportData, ExportResult, ExportFormat } from '@/document/core/types';
import type { HighlightColor } from '@/api/types';
import type { DocumentGenerationRequest, DocumentGenerationResponse } from '@/api/types';

export abstract class BinaryExporter extends BaseExporter {
    protected async generateViaTauri(
        data: ExportData,
        format: 'pdf' | 'word'
    ): Promise<ExportResult> {
        const request = this.buildRequest(data, format);
        const response = await tauriClient.invokeApi<DocumentGenerationResponse>(
            TAURI_COMMANDS.DOCUMENT.GENERATE,
            { request }
        );

        if (!response.success) {
            throw new Error(response.message || `Failed to generate ${format}`);
        }

        const arrayBuffer = this.base64ToArrayBuffer(response.data.data);

        return {
            blob: new Blob([arrayBuffer], { type: this.mimeType }),
            filename: response.data.filename || this.generateFilename(data.title),
            mimeType: this.mimeType,
        };
    }

    private buildRequest(
        data: ExportData,
        format: 'pdf' | 'word'
    ): DocumentGenerationRequest {
        return {
            topic: data.title,
            format,
            paragraphs: this.buildParagraphs(data),
        };
    }

    private buildParagraphs(data: ExportData): DocumentGenerationRequest['paragraphs'] {
        if (!data.content) return [];
        const cleanContent = this.cleanContent(data.content);
        const lines = cleanContent.split('\n').filter(line => line.trim() !== '');

        return [{
            lines: lines.map(lineText => ({
                text: lineText,
                highlights: (data.highlights || [])
                    .filter(h => lineText.includes(h.text))
                    .map(h => ({
                        text: h.text,
                        color: h.color,
                        difficulty: this.mapColorToDifficulty(h.color),
                    })),
            })),
        }];
    }

    private cleanContent(content: string): string {
        return content
            .replace(/<br\s*\/?>/gi, '\n')
            .replace(/<\/p>/gi, '\n')
            .replace(/<[^>]+>/g, '')
            .replace(/&nbsp;/g, ' ')
            .replace(/&lt;/g, '<')
            .replace(/&gt;/g, '>')
            .replace(/&amp;/g, '&');
    }

    private mapColorToDifficulty(color: HighlightColor): 'easy' | 'medium' | 'hard' {
        const map: Record<HighlightColor, 'easy' | 'medium' | 'hard'> = {
            yellow: 'easy',
            green: 'medium',
            red: 'hard',
            blue: 'medium',
        };
        return map[color] || 'medium';
    }

    private base64ToArrayBuffer(base64: string): ArrayBuffer {
        const cleanBase64 = base64.replace(/\s/g, '');
        if (!/^[A-Za-z0-9+/]*={0,2}$/.test(cleanBase64)) {
            throw new Error('Invalid Base64 string');
        }
        try {
            const binaryString = atob(cleanBase64);
            const bytes = new Uint8Array(binaryString.length);
            for (let i = 0; i < binaryString.length; i++) {
                bytes[i] = binaryString.charCodeAt(i);
            }
            return bytes.buffer;
        } catch (e) {
            throw new Error(`Failed to decode Base64: ${String(e)}`);
        }
    }
}

export class PdfExporter extends BinaryExporter {
    readonly format: ExportFormat = 'pdf';
    readonly mimeType = 'application/pdf';
    readonly extension = 'pdf';

    async export(data: ExportData): Promise<ExportResult> {
        return this.generateViaTauri(data, 'pdf');
    }
}

export class WordExporter extends BinaryExporter {
    readonly format: ExportFormat = 'word';
    readonly mimeType = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document';
    readonly extension = 'docx';

    async export(data: ExportData): Promise<ExportResult> {
        return this.generateViaTauri(data, 'word');
    }
}