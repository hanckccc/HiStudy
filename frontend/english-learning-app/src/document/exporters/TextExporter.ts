// src/document/exporters/TextExporter.ts
import { BaseExporter } from '@/document/core/BaseExporter';
import type { ExportData, ExportResult, ExportFormat } from '@/document/core/types';
import type { HighlightColor } from '@/api/types';

export class MarkdownExporter extends BaseExporter {
    readonly format: ExportFormat = 'markdown';
    readonly mimeType = 'text/markdown';
    readonly extension = 'md';

    export(data: ExportData): ExportResult {
        const content = this.generateMarkdown(data);
        return {
            blob: this.createBlob(content, 'text/markdown;charset=utf-8'),
            filename: this.generateFilename(data.title),
            mimeType: this.mimeType,
        };
    }

    private generateMarkdown(data: ExportData): string {
        let md = `# ${data.title}\n\n`;
        md += `> 导出时间: ${new Date().toLocaleString('zh-CN')}\n\n`;
        md += `---\n\n`;
        md += data.content;

        if (data.highlights?.length) {
            md += `\n\n---\n\n## 重难点标记\n\n`;
            data.highlights.forEach((h, idx) => {
                const difficulty = this.mapColorToDifficulty(h.color);
                md += `${idx + 1}. **${difficulty}**: ${h.text}\n`;
            });
        }

        return md;
    }

    private mapColorToDifficulty(color: HighlightColor): string {
        const map: Record<HighlightColor, string> = {
            yellow: '基础',
            green: '进阶',
            red: '难点',
            blue: '自定义',
        };
        return map[color] || '其他';
    }
}

export class TxtExporter extends BaseExporter {
    readonly format: ExportFormat = 'txt';
    readonly mimeType = 'text/plain';
    readonly extension = 'txt';

    export(data: ExportData): ExportResult {
        const content = this.generateTxt(data);
        return {
            blob: this.createBlob(content, 'text/plain;charset=utf-8'),
            filename: this.generateFilename(data.title),
            mimeType: this.mimeType,
        };
    }

    private generateTxt(data: ExportData): string {
        let txt = `${data.title}\n`;
        txt += `导出时间: ${new Date().toLocaleString('zh-CN')}\n`;
        txt += `${'='.repeat(40)}\n\n`;
        txt += data.content;

        if (data.highlights?.length) {
            txt += `\n\n${'='.repeat(40)}\n`;
            txt += `重难点标记:\n`;
            txt += `${'-'.repeat(40)}\n`;
            data.highlights.forEach((h, idx) => {
                const difficulty = this.mapColorToDifficulty(h.color);
                txt += `${idx + 1}. [${difficulty}] ${h.text}\n`;
            });
        }

        return txt;
    }

    private mapColorToDifficulty(color: HighlightColor): string {
        const map: Record<HighlightColor, string> = {
            yellow: '基础',
            green: '进阶',
            red: '难点',
            blue: '自定义',
        };
        return map[color] || '其他';
    }
}