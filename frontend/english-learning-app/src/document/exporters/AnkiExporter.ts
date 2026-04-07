// src/document/exporters/AnkiExporter.ts
import { BaseExporter } from '@/document/core/BaseExporter';
import type { ExportData, ExportResult, ExportFormat } from '@/document/core/types';

export class AnkiExporter extends BaseExporter {
    readonly format: ExportFormat = 'anki';
    readonly mimeType = 'text/plain';
    readonly extension = 'txt';

    export(data: ExportData): ExportResult {
        const cards = this.generateAnkiCards(data);
        return {
            blob: this.createBlob(cards, 'text/plain;charset=utf-8'),
            filename: this.generateFilename(`${data.title}_anki`),
            mimeType: this.mimeType,
        };
    }

    private generateAnkiCards(data: ExportData): string {
        const lines: string[] = [];
        lines.push(`#deck:${data.title}`);
        data.highlights?.forEach((h) => {
            const front = this.extractContext(data.content, h.text);
            const back = h.text;
            const tag = this.mapColorToTag(h.color);
            lines.push(`${front}\t${back}\t${tag}`);
        });
        return lines.join('\n');
    }

    private extractContext(content: string, highlight: string): string {
        const index = content.indexOf(highlight);
        if (index === -1) return '...';
        const start = Math.max(0, index - 30);
        const end = Math.min(content.length, index + highlight.length + 30);
        return (start > 0 ? '...' : '') +
            content.slice(start, end).replace(highlight, '[...]') +
            (end < content.length ? '...' : '');
    }

    private mapColorToTag(color: string): string {
        const map: Record<string, string> = {
            yellow: 'basic',
            green: 'advanced',
            red: 'difficult',
            blue: 'custom',
        };
        return map[color] || 'general';
    }
}