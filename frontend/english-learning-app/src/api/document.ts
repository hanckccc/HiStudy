// src/api/document.ts
/**
 * 文档导入导出 API
 * 支持格式：
 * - 导入: .txt, .md, .docx
 * - 导出: .pdf, .docx, .md, .txt
 */

import { invoke } from '@tauri-apps/api/tauri';

// ==================== 类型定义 ====================

export interface HighlightInfo {
  text: string;
  color: string;
  difficulty: 'easy' | 'medium' | 'hard';
}

export interface LineContent {
  text: string;
  highlights: HighlightInfo[];
}

export interface ParagraphContent {
  lines: LineContent[];
}

export interface GenerateDocumentRequest {
  topic: string;
  format: 'pdf' | 'word';
  paragraphs: ParagraphContent[];
}

// 后端返回的完整响应结构
export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  message?: string;
}

// 文档生成响应数据结构
export interface DocumentResponse {
  data: string;      // Base64 编码的文件内容
  format: string;    // "pdf" 或 "word"
  filename: string;  // 建议的文件名
}

export interface ImportResult {
  content: string;
  title?: string;
}

// ==================== Base64 解码辅助函数 ====================

function base64ToArrayBuffer(base64: string): ArrayBuffer {
  // 清理 Base64 字符串：移除所有空白字符
  const cleanBase64 = base64.replace(/\s/g, '');

  // 检查是否是有效的 Base64 字符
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
    console.error('Base64 decode error:', e, 'Input:', base64.substring(0, 100));
    throw new Error('Failed to decode Base64: ' + String(e));
  }
}

// ==================== 颜色映射 ====================

export function mapColorToDifficulty(color: string): 'easy' | 'medium' | 'hard' {
  const map: Record<string, 'easy' | 'medium' | 'hard'> = {
    yellow: 'medium',
    green: 'easy',
    red: 'hard',
    blue: 'medium'
  };
  return map[color] || 'medium';
}

// ==================== 构建 paragraphs（划重点模式） ====================

export function buildParagraphsFromContent(
    content: string,
    highlights: { text: string; color: string }[]
): ParagraphContent[] {
  if (!content) return [];

  console.log('buildParagraphsFromContent 输入:', {
    contentLength: content.length,
    highlightsCount: highlights.length
  });

  // 清理内容
  const cleanContent = content
      .replace(/<br\s*\/?>/gi, '\n')
      .replace(/<\/p>/gi, '\n')
      .replace(/<[^>]+>/g, '')
      .replace(/&nbsp;/g, ' ')
      .replace(/&lt;/g, '<')
      .replace(/&gt;/g, '>')
      .replace(/&amp;/g, '&');

  const lines = cleanContent.split('\n').filter(line => line.trim() !== '');

  const paragraph: ParagraphContent = {
    lines: lines.map((lineText) => {
      const lineHighlights: HighlightInfo[] = [];

      for (const h of highlights) {
        const cleanHighlightText = h.text
            .replace(/&nbsp;/g, ' ')
            .replace(/&lt;/g, '<')
            .replace(/&gt;/g, '>')
            .replace(/&amp;/g, '&')
            .trim();

        if (cleanHighlightText && lineText.includes(cleanHighlightText)) {
          lineHighlights.push({
            text: cleanHighlightText,
            color: h.color,
            difficulty: mapColorToDifficulty(h.color)
          });
        }
      }

      return { text: lineText, highlights: lineHighlights };
    })
  };

  return [paragraph];
}

// ==================== 文档生成（关键修复版） ====================

export async function generateDocument(request: GenerateDocumentRequest): Promise<Blob> {
  try {
    console.log('[Document] 调用生成命令:', request);

    // 关键修复：调用 Tauri 命令获取 ApiResponse 包装的对象
    const apiResponse = await invoke<ApiResponse<DocumentResponse>>('generate_document_cmd', { request });

    console.log('[Document] 后端返回完整响应:', apiResponse);

    // 检查响应是否成功
    if (!apiResponse.success) {
      throw new Error(apiResponse.message || '生成文档失败');
    }

    // 获取 data 字段
    const responseData = apiResponse.data;
    if (!responseData) {
      throw new Error('后端返回的数据为空');
    }

    console.log('[Document] 解析后的数据:', {
      filename: responseData.filename,
      format: responseData.format,
      dataLength: responseData.data?.length,
      dataPreview: responseData.data?.substring(0, 50)
    });

    // 检查 data 字段
    const base64Data = responseData.data;
    if (!base64Data || typeof base64Data !== 'string') {
      throw new Error('Base64 数据为空或格式错误');
    }

    console.log('[Document] Base64 数据长度:', base64Data.length);
    console.log('[Document] Base64 数据前100字符:', base64Data.substring(0, 100));

    // Base64 解码为 ArrayBuffer
    const arrayBuffer = base64ToArrayBuffer(base64Data);

    console.log('[Document] Base64 解码成功，ArrayBuffer 大小:', arrayBuffer.byteLength);

    if (arrayBuffer.byteLength === 0) {
      throw new Error('解码后的数据为空');
    }

    // 创建 Blob
    const blobType = request.format === 'pdf'
        ? 'application/pdf'
        : 'application/vnd.openxmlformats-officedocument.wordprocessingml.document';

    const blob = new Blob([arrayBuffer], { type: blobType });

    console.log('[Document] 创建 Blob 成功，大小:', blob.size);

    if (blob.size === 0) {
      throw new Error('创建的 Blob 为空');
    }

    return blob;
  } catch (error) {
    console.error('生成文档失败:', error);
    throw new Error('生成文档失败: ' + String(error));
  }
}

// ==================== 下载辅助 ====================

export function downloadBlob(blob: Blob, filename: string): void {
  console.log('[Download] 开始下载:', filename, '大小:', blob.size);

  if (blob.size === 0) {
    throw new Error('文件内容为空');
  }

  const url = window.URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;

  document.body.appendChild(link);
  link.click();

  setTimeout(() => {
    document.body.removeChild(link);
    window.URL.revokeObjectURL(url);
    console.log('[Download] 下载完成');
  }, 100);
}

export function getFileExtension(format: 'pdf' | 'word'): string {
  return format === 'pdf' ? 'pdf' : 'docx';
}

// ==================== 文档导入 ====================

export async function parseImportFile(file: File): Promise<ImportResult> {
  const extension = file.name.split('.').pop()?.toLowerCase();

  switch (extension) {
    case 'txt':
      return parseTxtFile(file);
    case 'md':
      return parseMarkdownFile(file);
    case 'docx':
      return parseDocxFile(file);
    default:
      throw new Error(`不支持的文件格式: ${extension}`);
  }
}

function parseTxtFile(file: File): Promise<ImportResult> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = (e) => {
      const content = e.target?.result as string;
      resolve({
        content: content || '',
        title: file.name.replace('.txt', '')
      });
    };
    reader.onerror = () => reject(new Error('读取 TXT 文件失败'));
    reader.readAsText(file, 'UTF-8');
  });
}

function parseMarkdownFile(file: File): Promise<ImportResult> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = (e) => {
      const content = e.target?.result as string;
      const titleMatch = content.match(/^#\s+(.+)$/m);
      resolve({
        content: content || '',
        title: titleMatch?.[1] || file.name.replace('.md', '')
      });
    };
    reader.onerror = () => reject(new Error('读取 Markdown 文件失败'));
    reader.readAsText(file, 'UTF-8');
  });
}

async function parseDocxFile(file: File): Promise<ImportResult> {
  try {
    const arrayBuffer = await file.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);

    const result = await invoke<any>('parse_docx_cmd', {
      data: Array.from(uint8Array)
    });

    let parsedResult: ImportResult;

    if (result && typeof result === 'object') {
      if ('success' in result) {
        if (!result.success) {
          throw new Error(result.message || '解析 DOCX 失败');
        }
        parsedResult = {
          content: result.data?.content || '',
          title: result.data?.title || file.name.replace('.docx', '')
        };
      } else {
        parsedResult = {
          content: result.content || '',
          title: result.title || file.name.replace('.docx', '')
        };
      }
    } else {
      throw new Error('Invalid response format');
    }

    return parsedResult;
  } catch (error) {
    console.error('解析 DOCX 失败:', error);
    throw new Error('解析 DOCX 文件失败: ' + String(error));
  }
}

// ==================== 笔记导出 ====================

export function exportToMarkdown(
    title: string,
    content: string,
    highlights?: { text: string; color: string }[]
): string {
  let md = `# ${title}\n\n`;
  md += `> 导出时间: ${new Date().toLocaleString('zh-CN')}\n\n`;
  md += `---\n\n`;
  md += content;

  if (highlights && highlights.length > 0) {
    md += `\n\n---\n\n## 重难点标记\n\n`;
    highlights.forEach((h, idx) => {
      const difficultyMap: Record<string, string> = {
        yellow: '基础',
        green: '进阶',
        red: '难点',
        blue: '自定义'
      };
      md += `${idx + 1}. **${difficultyMap[h.color] || '其他'}**: ${h.text}\n`;
    });
  }

  return md;
}

export function exportToTxt(
    title: string,
    content: string,
    highlights?: { text: string; color: string }[]
): string {
  let txt = `${title}\n`;
  txt += `导出时间: ${new Date().toLocaleString('zh-CN')}\n`;
  txt += `${'='.repeat(40)}\n\n`;
  txt += content;

  if (highlights && highlights.length > 0) {
    txt += `\n\n${'='.repeat(40)}\n`;
    txt += `重难点标记:\n`;
    txt += `${'-'.repeat(40)}\n`;
    highlights.forEach((h, idx) => {
      const difficultyMap: Record<string, string> = {
        yellow: '基础',
        green: '进阶',
        red: '难点',
        blue: '自定义'
      };
      txt += `${idx + 1}. [${difficultyMap[h.color] || '其他'}] ${h.text}\n`;
    });
  }

  return txt;
}

export function downloadTextFile(
    content: string,
    filename: string,
    mimeType: string = 'text/plain'
): void {
  const blob = new Blob([content], { type: mimeType + ';charset=utf-8' });
  downloadBlob(blob, filename);
}

// ==================== 遮罩导出专用（美化完整版） ====================

/**
 * 从遮罩数据构建段落结构
 * 原文参考保留格式，挖空练习纯文本
 */
export function buildParagraphsFromMasks(
    htmlContent: string,
    masks: Array<{ text: string; color: string }>
): ParagraphContent[] {
  console.log('=== buildParagraphsFromMasks 输入 ===');
  console.log('HTML 长度:', htmlContent?.length);
  console.log('Masks 数量:', masks?.length);

  if (!masks || masks.length === 0) {
    throw new Error('没有可导出的遮罩');
  }

  // 预处理遮罩
  const uniqueMasks = [...new Map(masks.map(m => [m.text, m])).values()]
      .sort((a, b) => b.text.length - a.text.length);

  // @ts-ignore
  console.log('去重后 Masks:', uniqueMasks.map(m => ({
    text: m.text.substring(0, 50),
    color: m.color
  })));

  // 提取纯文本用于匹配
  const tmpDiv = document.createElement('div');
  tmpDiv.innerHTML = htmlContent;
  const plainText = tmpDiv.textContent || '';

  console.log('纯文本长度:', plainText.length);
  console.log('纯文本前200:', plainText.substring(0, 200));

  // 检查每个mask是否在文本中
  uniqueMasks.forEach((mask, idx) => {
    const found = plainText.includes(mask.text);
    console.log(`Mask ${idx} "${mask.text.substring(0, 30)}..." 找到=${found}`);

    if (!found) {
      // 尝试找到相似文本
      const searchText = mask.text.substring(0, 20);
      const similarIndex = plainText.indexOf(searchText);
      if (similarIndex !== -1) {
        console.log('  相似文本位置:', similarIndex);
        console.log('  实际文本:', plainText.substring(similarIndex, similarIndex + 50));
      }
    }
  });

  if (!masks || masks.length === 0) {
    throw new Error('没有可导出的遮罩');
  }

  // 解析HTML保留格式
  const paragraphs = parseHtmlWithFormat(htmlContent, uniqueMasks);

  return paragraphs;
}

/**
 * 解析HTML，保留格式标记
 */
function parseHtmlWithFormat(
    html: string,
    masks: Array<{ text: string; color: string }>
): ParagraphContent[] {
  if (!html) return [];

  // 标记格式
  const marked = html
      .replace(/<br\s*\/?>/gi, '\n')
      .replace(/<\/p>/gi, '</p>\n')
      .replace(/<\/div>/gi, '</div>\n')
      .replace(/<\/h1>/gi, '</h1>\n')
      .replace(/<\/h2>/gi, '</h2>\n')
      .replace(/<\/h3>/gi, '</h3>\n')
      .replace(/<\/li>/gi, '</li>\n');

  const withTags = marked
      .replace(/<h1[^>]*>/gi, '[H1]')
      .replace(/<\/h1>/gi, '[/H1]')
      .replace(/<h2[^>]*>/gi, '[H2]')
      .replace(/<\/h2>/gi, '[/H2]')
      .replace(/<h3[^>]*>/gi, '[H3]')
      .replace(/<\/h3>/gi, '[/H3]')
      .replace(/<p[^>]*style="[^"]*text-align:\s*center[^"]*"[^>]*>/gi, '[P_CENTER]')
      .replace(/<p[^>]*style="[^"]*text-align:\s*right[^"]*"[^>]*>/gi, '[P_RIGHT]')
      .replace(/<p[^>]*>/gi, '[P]')
      .replace(/<\/p>/gi, '[/P]')
      .replace(/<li[^>]*>/gi, '[LI]')
      .replace(/<\/li>/gi, '[/LI]')
      .replace(/<ul[^>]*>/gi, '[UL]')
      .replace(/<\/ul>/gi, '[/UL]')
      .replace(/<ol[^>]*>/gi, '[OL]')
      .replace(/<\/ol>/gi, '[/OL]')
      .replace(/<strong[^>]*>/gi, '[B]')
      .replace(/<\/strong>/gi, '[/B]')
      .replace(/<b[^>]*>/gi, '[B]')
      .replace(/<\/b>/gi, '[/B]')
      .replace(/<em[^>]*>/gi, '[I]')
      .replace(/<\/em>/gi, '[/I]')
      .replace(/<i[^>]*>/gi, '[I]')
      .replace(/<\/i>/gi, '[/I]');

  const cleanText = withTags
      .replace(/<[^>]+>/g, '')
      .replace(/&nbsp;/g, ' ')
      .replace(/&lt;/g, '<')
      .replace(/&gt;/g, '>')
      .replace(/&amp;/g, '&')
      .replace(/\n\s*\n+/g, '\n');

  const lines = cleanText.split('\n').filter(l => l.trim());

  return lines.map(line => {
    const trimmed = line.trim();

    // 识别格式
    let heading: number | undefined;
    let align: 'left' | 'center' | 'right' = 'left';
    let isList = false;
    let listBullet = '';
    let processText = trimmed;

    // 对齐
    if (trimmed.startsWith('[P_CENTER]')) {
      align = 'center';
      processText = trimmed.replace('[P_CENTER]', '[P]');
    } else if (trimmed.startsWith('[P_RIGHT]')) {
      align = 'right';
      processText = trimmed.replace('[P_RIGHT]', '[P]');
    }

    // 标题
    const hMatch = processText.match(/^\[H(\d)\](.*?)\[\/H\d\]$/);
    if (hMatch) {
      heading = parseInt(hMatch[1]);
      processText = hMatch[2];
    }

    // 列表
    const liMatch = processText.match(/^\[LI\](.*?)\[\/LI\]$/);
    if (liMatch) {
      isList = true;
      processText = liMatch[1];
      listBullet = /^\s*\d+[.)]/.test(processText) ? '' : '• ';
    }

    // 普通段落
    const pMatch = processText.match(/^\[P\](.*?)\[\/P\]$/);
    if (pMatch && !heading && !isList) {
      processText = pMatch[1];
    }

    // 清理内联标记
    processText = processText
        .replace(/\[B\]/g, '').replace(/\[\/B\]/g, '')
        .replace(/\[I\]/g, '').replace(/\[\/I\]/g, '')
        .trim();

    if (!processText) return { lines: [{ text: '', highlights: [] }] };

    // 分割遮罩
    const segments = splitByMasks(processText, masks);

    // 构建带格式标记的文本
    let finalText = processText;
    if (heading) {
      finalText = `[HEADING${heading}]${processText}[/HEADING${heading}]`;
    } else if (isList) {
      finalText = `[UL_ITEM]${listBullet}${processText}[/LIST_ITEM]`;
    }

    // 提取高亮
    const highlights: HighlightInfo[] = segments
        .filter(s => s.isMasked && s.color)
        .map(s => ({
          text: s.text,
          color: s.color!,
          difficulty: mapColorToDifficulty(s.color!)
        }));

    return {
      lines: [{ text: finalText, highlights }]
    };
  }).filter(p => p.lines[0].text.length > 0 || p.lines[0].highlights.length > 0);
}

/**
 * 分割文本识别遮罩
 */
// 在 buildParagraphsFromMasks 或 parseHtmlWithFormat 中
function splitByMasks(
    text: string,
    masks: Array<{ text: string; color: string; id?: string }>,
    usedRanges: Set<string> = new Set() // 已使用的文本范围
): Array<{ text: string; isMasked: boolean; color?: string }> {

  const segments: Array<{ text: string; isMasked: boolean; color?: string }> = [];
  let remaining = text;
  let globalOffset = 0;

  // 按位置排序masks，优先匹配先出现的
  const sortedMasks = [...masks].sort((a, b) => {
    const posA = text.indexOf(a.text);
    const posB = text.indexOf(b.text);
    return posA - posB;
  });

  for (const mask of sortedMasks) {
    const cleanMask = mask.text.replace(/&nbsp;/g, ' ').trim();
    if (!cleanMask) continue;

    // 找到第一个未使用的匹配
    let pos = remaining.indexOf(cleanMask);
    while (pos !== -1) {
      const rangeKey = `${globalOffset + pos}-${globalOffset + pos + cleanMask.length}`;

      if (!usedRanges.has(rangeKey)) {
        // 找到未使用的匹配
        if (pos > 0) {
          segments.push({ text: remaining.slice(0, pos), isMasked: false });
        }

        segments.push({
          text: cleanMask,
          isMasked: true,
          color: mask.color,
          maskId: mask.id
        });

        usedRanges.add(rangeKey);
        remaining = remaining.slice(pos + cleanMask.length);
        globalOffset += pos + cleanMask.length;
        break;
      }

      // 已使用，找下一个
      pos = remaining.indexOf(cleanMask, pos + 1);
    }
  }

  if (remaining.length > 0) {
    segments.push({ text: remaining, isMasked: false });
  }

  return segments;
}

/**
 * 导出遮罩为挖空Word文档（完整美化版）
 */
export async function exportMasksToWord(options: {
  topic: string;
  htmlContent: string;
  masks: Array<{ text: string; color: string }>;
}): Promise<void> {
  const { topic, htmlContent, masks } = options;

  if (!masks || masks.length === 0) {
    throw new Error('没有可导出的遮罩');
  }

  // 生成统计
  const stats = {
    easy: masks.filter(m => m.color === 'green').length,
    medium: masks.filter(m => m.color === 'yellow' || m.color === 'blue').length,
    hard: masks.filter(m => m.color === 'red').length
  };

  // 构建段落
  const contentParagraphs = buildParagraphsFromMasks(htmlContent, masks);

  // 组装完整文档结构
  const finalParagraphs: ParagraphContent[] = [
    // ===== 原文参考部分 =====
    { lines: [{ text: '[HEADING1]原文参考[/HEADING1]', highlights: [] }] },
    { lines: [{ text: '重点内容已用彩色背景标注', highlights: [] }] },
    { lines: [{ text: '', highlights: [] }] },
    ...contentParagraphs.map(p => ({
      lines: p.lines.map(l => ({
        text: l.text,
        highlights: l.highlights
      }))
    })),

    // 分页
    { lines: [{ text: '[PAGE_BREAK]', highlights: [] }] },

    // ===== 挖空练习部分 =====
    { lines: [{ text: '挖空练习', highlights: [] }] },
    { lines: [{ text: '请根据记忆填写空白处，完成后对照答案检查', highlights: [] }] },
    { lines: [{
        text: `题目分布：基础 ${stats.easy} 处  |  进阶 ${stats.medium} 处  |  难点 ${stats.hard} 处`,
        highlights: []
      }] },
    { lines: [{ text: '', highlights: [] }] },
    // 纯文本内容（去除格式标记）
    ...contentParagraphs.map(p => ({
      lines: p.lines.map(l => {
        // 去除所有格式标记，保留纯文本
        let cleanText = l.text
            .replace(/\[HEADING\d\]/g, '')
            .replace(/\[\/HEADING\d\]/g, '')
            .replace(/\[UL_ITEM\]/g, '')
            .replace(/\[\/LIST_ITEM\]/g, '')
            .replace(/• /g, '')
            .trim();

        return {
          text: cleanText,
          highlights: l.highlights
        };
      }).filter(l => l.text.length > 0)
    })).filter(p => p.lines.length > 0),

    // 分页
    { lines: [{ text: '[PAGE_BREAK]', highlights: [] }] },

    // ===== 答案对照部分 =====
    { lines: [{ text: '[HEADING1]答案对照表[/HEADING1]', highlights: [] }] },
    { lines: [{ text: '', highlights: [] }] },
    // 答案列表
    ...masks.map((m, idx) => ({
      lines: [{
        text: `[ANSWER_${idx + 1}]${m.text}[/ANSWER]`,
        highlights: [{
          text: m.text,
          color: m.color,
          difficulty: mapColorToDifficulty(m.color)
        }]
      }]
    }))
  ];

  const blob = await generateDocument({
    topic: `${topic}_遮罩挖空`,
    format: 'word',
    paragraphs: finalParagraphs
  });

  const filename = `${topic}_遮罩挖空_${new Date().toISOString().slice(0, 10)}.docx`;
  downloadBlob(blob, filename);
}