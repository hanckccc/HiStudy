// src/document/core/ExporterRegistry.ts
import type { DocumentExporter, ExportFormat, ExporterFactory } from '@/document/core/types';

export class ExporterRegistry implements ExporterFactory {
    private exporters = new Map<ExportFormat, DocumentExporter>();

    register(exporter: DocumentExporter): void {
        this.exporters.set(exporter.format, exporter);
    }

    create(format: ExportFormat): DocumentExporter {
        const exporter = this.exporters.get(format);
        if (!exporter) {
            throw new Error(`No exporter registered for format: ${format}`);
        }
        return exporter;
    }

    supports(format: string): format is ExportFormat {
        return this.exporters.has(format as ExportFormat);
    }

    getSupportedFormats(): ExportFormat[] {
        return Array.from(this.exporters.keys());
    }

    unregister(format: ExportFormat): boolean {
        return this.exporters.delete(format);
    }
}

export const exporterRegistry = new ExporterRegistry();