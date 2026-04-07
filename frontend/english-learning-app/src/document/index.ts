// src/document/index.ts
import { exporterRegistry } from './core/ExporterRegistry';
import { MarkdownExporter, TxtExporter } from './exporters/TextExporter';
import { PdfExporter, WordExporter } from './exporters/BinaryExporter';
import {
    buildParagraphsFromContent,
    downloadBlob,
    downloadTextFile,
    exportToMarkdown, exportToTxt,
    generateDocument
} from "@/api/document.ts";

exporterRegistry.register(new MarkdownExporter());
exporterRegistry.register(new TxtExporter());
exporterRegistry.register(new PdfExporter());
exporterRegistry.register(new WordExporter());

export { exporterRegistry } from './core/ExporterRegistry';
export type {
    ExportData,
    ExportResult,
    ExportFormat,
    DocumentExporter,
    ExporterFactory
} from './core/types';
export { BaseExporter } from './core/BaseExporter';
export { MarkdownExporter, TxtExporter } from './exporters/TextExporter';
export { PdfExporter, WordExporter } from './exporters/BinaryExporter';

// ==================== 统一导出接口 ====================

export interface ExportOptions {
    title: string;
    content: string;
    highlights?: { text: string; color: string }[];
}

/**
 * 统一导出方法 - 支持所有格式
 */
export async function exportDocument(
    format: 'markdown' | 'txt' | 'word' | 'pdf',
    options: ExportOptions
): Promise<{ data: Blob; filename: string } | string> {
    const { title, content, highlights = [] } = options;

    switch (format) {
        case 'markdown':
            return exportToMarkdown(title, content, highlights);

        case 'txt':
            return exportToTxt(title, content, highlights);

        case 'word':
            const paragraphs = buildParagraphsFromContent(content, highlights);
            const wordBlob = await generateDocument({
                topic: title,
                format: 'word',
                paragraphs
            });
            return {
                data: wordBlob,
                filename: `${title}.docx`
            };

        case 'pdf':
            const pdfParagraphs = buildParagraphsFromContent(content, highlights);
            const pdfBlob = await generateDocument({
                topic: title,
                format: 'pdf',
                paragraphs: pdfParagraphs
            });
            return {
                data: pdfBlob,
                filename: `${title}.pdf`
            };

        default:
            throw new Error(`不支持的导出格式: ${format}`);
    }
}

/**
 * 统一下载方法
 */
export function downloadExport(result: { data: Blob; filename: string } | string, filename?: string): void {
    if (typeof result === 'string') {
        // Markdown 或 TXT - 文本内容
        const finalFilename = filename || 'export.txt';
        const mimeType = finalFilename.endsWith('.md') ? 'text/markdown' : 'text/plain';
        downloadTextFile(result, finalFilename, mimeType);
    } else {
        // Word 或 PDF - Blob 数据
        downloadBlob(result.data, result.filename);
    }
}