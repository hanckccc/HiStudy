// src-tauri/src/document.rs
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::io::BufWriter;
use std::collections::HashMap;

use docx_rs::{
    Paragraph as DocxParagraph,
    Run as DocxRun,
    read_docx,
    DocumentChild,
    ParagraphChild,
    RunChild,
    Table,
    TableRow,
    TableCell,
    AlignmentType,
};
use printpdf::{PdfDocument, PdfDocumentReference, PdfPageIndex, PdfLayerIndex, Mm, BuiltinFont, Line, Point};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightInfo {
    pub text: String,
    pub color: String,
    pub difficulty: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineContent {
    pub text: String,
    pub highlights: Vec<HighlightInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphContent {
    pub lines: Vec<LineContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateDocumentRequest {
    pub topic: String,
    pub format: String,
    pub paragraphs: Vec<ParagraphContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseResult {
    pub content: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentResponse {
    pub data: String,
    pub format: String,
    pub filename: String,
}

pub fn generate_document(request: &GenerateDocumentRequest) -> Result<Vec<u8>, String> {
    log::info!("=== 生成文档请求 ===");
    log::info!("主题: {}", request.topic);
    log::info!("格式: {}", request.format);
    log::info!("段落数: {}", request.paragraphs.len());

    match request.format.as_str() {
        "pdf" => generate_pdf(request),
        "word" | "docx" => generate_word(request),
        _ => Err(format!("不支持的格式: {}", request.format)),
    }
}

// ==================== PDF 生成 ====================

fn generate_pdf(request: &GenerateDocumentRequest) -> Result<Vec<u8>, String> {
    let (doc, page1_idx, layer1_idx) = PdfDocument::new(
        &request.topic,
        Mm(210.0),
        Mm(297.0),
        "Layer 1"
    );

    let font = doc.add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| format!("添加字体失败: {}", e))?;

    let bold_font = doc.add_builtin_font(BuiltinFont::CourierBold)
        .map_err(|e| format!("添加粗体字体失败: {}", e))?;

    let (page_idx, layer_idx) = add_pdf_cover(&doc, page1_idx, layer1_idx, &request.topic, &font, &bold_font)?;
    let (page_idx, layer_idx) = add_pdf_original(&doc, page_idx, layer_idx, request, &font, &bold_font)?;
    let (page_idx, layer_idx) = add_pdf_cloze(&doc, page_idx, layer_idx, request, &font, &bold_font)?;
    let (_page_idx, _layer_idx) = add_pdf_answer_key(&doc, page_idx, layer_idx, request, &font, &bold_font)?;

    let mut buffer = Vec::new();
    {
        let cursor = Cursor::new(&mut buffer);
        let mut buf_writer = BufWriter::new(cursor);
        doc.save(&mut buf_writer)
            .map_err(|e| format!("保存PDF失败: {}", e))?;
    }

    log::info!("PDF 生成成功，大小: {} 字节", buffer.len());
    Ok(buffer)
}

fn add_pdf_cover(
    doc: &PdfDocumentReference,
    page_idx: PdfPageIndex,
    layer_idx: PdfLayerIndex,
    topic: &str,
    _font: &printpdf::IndirectFontRef,
    bold_font: &printpdf::IndirectFontRef,
) -> Result<(PdfPageIndex, PdfLayerIndex), String> {
    let layer = doc.get_page(page_idx).get_layer(layer_idx);

    let mut y = Mm(250.0);

    layer.use_text(topic.to_string(), 32.0, Mm(105.0), y, bold_font);
    y -= Mm(20.0);

    layer.use_text("挖空记忆练习".to_string(), 18.0, Mm(105.0), y, bold_font);
    y -= Mm(30.0);

    let line = Line {
        points: vec![
            (Point::new(Mm(50.0), y), false),
            (Point::new(Mm(160.0), y), false),
        ],
        is_closed: false,
    };
    layer.add_line(line);
    y -= Mm(20.0);

    layer.use_text("本练习包含：原文参考 | 挖空练习 | 答案对照".to_string(), 11.0, Mm(105.0), y, bold_font);

    Ok(doc.add_page(Mm(210.0), Mm(297.0), "Layer 1"))
}

fn add_pdf_original(
    doc: &PdfDocumentReference,
    mut page_idx: PdfPageIndex,
    mut layer_idx: PdfLayerIndex,
    request: &GenerateDocumentRequest,
    font: &printpdf::IndirectFontRef,
    bold_font: &printpdf::IndirectFontRef,
) -> Result<(PdfPageIndex, PdfLayerIndex), String> {
    let mut y = Mm(280.0);
    let line_height = Mm(8.0);
    let margin = Mm(20.0);
    let page_bottom = Mm(30.0);

    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    layer.use_text("原文参考".to_string(), 16.0, margin, y, bold_font);
    y -= Mm(10.0);

    layer.use_text("重点内容已用彩色背景标注".to_string(), 9.0, margin, y, font);
    y -= Mm(15.0);

    for para in &request.paragraphs {
        for line in &para.lines {
            if y < page_bottom {
                let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                page_idx = new_page;
                layer_idx = new_layer;
                y = Mm(280.0);
            }

            let layer = doc.get_page(page_idx).get_layer(layer_idx);

            let text = &line.text;
            let mut highlights = line.highlights.clone();
            highlights.sort_by_key(|h| text.find(&h.text).unwrap_or(usize::MAX));

            let mut x = margin;
            let mut last_end = 0;

            for h in highlights {
                if let Some(start) = text[last_end..].find(&h.text) {
                    let start = start + last_end;

                    if start > last_end {
                        let normal_text = &text[last_end..start];
                        let len = normal_text.len();
                        layer.use_text(normal_text.to_string(), 11.0, x, y, font);
                        x += Mm(len as f32 * 2.5);
                    }

                    let highlight_text = &h.text;
                    let len = highlight_text.len();
                    layer.use_text(highlight_text.to_string(), 11.0, x, y, bold_font);
                    x += Mm(len as f32 * 2.5);

                    last_end = start + highlight_text.len();
                }
            }

            if last_end < text.len() {
                let remaining = &text[last_end..];
                layer.use_text(remaining.to_string(), 11.0, x, y, font);
            }

            y -= line_height;
        }
        y -= Mm(5.0);
    }

    Ok(doc.add_page(Mm(210.0), Mm(297.0), "Layer 1"))
}

fn add_pdf_cloze(
    doc: &PdfDocumentReference,
    mut page_idx: PdfPageIndex,
    mut layer_idx: PdfLayerIndex,
    request: &GenerateDocumentRequest,
    font: &printpdf::IndirectFontRef,
    bold_font: &printpdf::IndirectFontRef,
) -> Result<(PdfPageIndex, PdfLayerIndex), String> {
    let mut y = Mm(280.0);
    let line_height = Mm(10.0);
    let margin = Mm(20.0);
    let page_bottom = Mm(30.0);

    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    layer.use_text("挖空练习".to_string(), 16.0, margin, y, bold_font);
    y -= Mm(10.0);

    layer.use_text("请根据记忆填写空白处，完成后对照答案检查".to_string(), 9.0, margin, y, font);
    y -= Mm(15.0);

    let all_highlights: Vec<&HighlightInfo> = request.paragraphs
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.highlights)
        .collect();

    let stats = calculate_stats(&all_highlights);
    let stats_text = format!(
        "题目分布：基础 {} 处  |  进阶 {} 处  |  难点 {} 处",
        stats.get("easy").unwrap_or(&0),
        stats.get("medium").unwrap_or(&0),
        stats.get("hard").unwrap_or(&0)
    );
    layer.use_text(stats_text, 10.0, margin, y, font);
    y -= Mm(20.0);

    let mut blank_num = 1;

    for para in &request.paragraphs {
        for line in &para.lines {
            if y < page_bottom {
                let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                page_idx = new_page;
                layer_idx = new_layer;
                y = Mm(280.0);
            }

            let layer = doc.get_page(page_idx).get_layer(layer_idx);

            let text = &line.text;
            let mut highlights = line.highlights.clone();
            highlights.sort_by_key(|h| text.find(&h.text).unwrap_or(usize::MAX));

            let mut x = margin;
            let mut last_end = 0;
            let mut current_blank = blank_num;

            for h in highlights {
                if let Some(start) = text[last_end..].find(&h.text) {
                    let start = start + last_end;

                    if start > last_end {
                        let normal_text = &text[last_end..start];
                        let len = normal_text.len();
                        layer.use_text(normal_text.to_string(), 11.0, x, y, font);
                        x += Mm(len as f32 * 2.5);
                    }

                    let blank_len = (h.text.len() * 2 + 2).max(10);
                    let blank_text = format!("({}){}", current_blank, "_".repeat(blank_len));
                    let len = blank_text.len();
                    layer.use_text(blank_text, 11.0, x, y, bold_font);
                    x += Mm(len as f32 * 2.5);

                    current_blank += 1;
                    last_end = start + h.text.len();
                }
            }

            if last_end < text.len() {
                let remaining = &text[last_end..];
                layer.use_text(remaining.to_string(), 11.0, x, y, font);
            }

            blank_num = current_blank;
            y -= line_height;
        }
        y -= Mm(5.0);
    }

    Ok(doc.add_page(Mm(210.0), Mm(297.0), "Layer 1"))
}

fn add_pdf_answer_key(
    doc: &PdfDocumentReference,
    mut page_idx: PdfPageIndex,
    mut layer_idx: PdfLayerIndex,
    request: &GenerateDocumentRequest,
    font: &printpdf::IndirectFontRef,
    bold_font: &printpdf::IndirectFontRef,
) -> Result<(PdfPageIndex, PdfLayerIndex), String> {
    let mut y = Mm(280.0);
    let line_height = Mm(8.0);
    let margin = Mm(20.0);
    let page_bottom = Mm(30.0);
    let col_width = Mm(45.0);

    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    layer.use_text("答案对照表".to_string(), 16.0, margin, y, bold_font);
    y -= Mm(20.0);

    let headers = ["序号", "答案内容", "难度", "掌握情况"];
    let mut x = margin;
    for header in &headers {
        layer.use_text((*header).to_string(), 11.0, x, y, bold_font);
        x += col_width;
    }
    y -= Mm(10.0);

    let line = Line {
        points: vec![
            (Point::new(margin, y + Mm(5.0)), false),
            (Point::new(Mm(200.0), y + Mm(5.0)), false),
        ],
        is_closed: false,
    };
    layer.add_line(line);

    let all_highlights: Vec<&HighlightInfo> = request.paragraphs
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.highlights)
        .collect();

    for (i, h) in all_highlights.iter().enumerate() {
        if y < page_bottom {
            let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            page_idx = new_page;
            layer_idx = new_layer;
            y = Mm(280.0);

            let layer = doc.get_page(page_idx).get_layer(layer_idx);
            let mut x = margin;
            for header in &headers {
                layer.use_text((*header).to_string(), 11.0, x, y, bold_font);
                x += col_width;
            }
            y -= Mm(10.0);
        }

        let layer = doc.get_page(page_idx).get_layer(layer_idx);

        let num = (i + 1).to_string();
        let answer = &h.text;
        let difficulty = get_difficulty_text(&h.difficulty);
        let check = "[ ]已掌握  [ ]需复习";

        layer.use_text(num, 10.0, margin, y, font);
        layer.use_text(answer.to_string(), 10.0, margin + col_width, y, bold_font);
        layer.use_text(difficulty, 10.0, margin + col_width * 2.0, y, font);
        layer.use_text(check.to_string(), 10.0, margin + col_width * 2.8, y, font);

        y -= line_height;
    }

    y -= Mm(10.0);
    if y > page_bottom {
        let layer = doc.get_page(page_idx).get_layer(layer_idx);
        layer.use_text("提示：建议将掌握情况为\"需复习\"的题目加入错题本，重点复习".to_string(), 9.0, margin, y, font);
    }

    Ok((page_idx, layer_idx))
}

// ==================== Word 生成（完整版） ====================

fn generate_word(request: &GenerateDocumentRequest) -> Result<Vec<u8>, String> {
    println!("[Document] 生成 Word 文档: {}", request.topic);
    let mut docx = docx_rs::Docx::new();

    // 遍历段落，根据内容类型处理
    let mut is_original_section = true;
    let mut is_cloze_section = false;
    let mut is_answer_section = false;
    let mut blank_counter = 1;

    for para in &request.paragraphs {
        for line in &para.lines {
            let text = &line.text;

            // 检测分页标记
            if text == "[PAGE_BREAK]" {
                docx = docx.add_paragraph(DocxParagraph::new().page_break_before(true));
                continue;
            }

            // 检测章节标题
            if text == "[HEADING1]原文参考[/HEADING1]" {
                is_original_section = true;
                is_cloze_section = false;
                is_answer_section = false;

                let header = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text("原文参考")
                            .bold()
                            .size(32)
                            .color("303133")
                    );
                docx = docx.add_paragraph(header);
                continue;
            }

            if text == "挖空练习" && !text.contains('[') {
                is_original_section = false;
                is_cloze_section = true;
                is_answer_section = false;
                blank_counter = 1;

                // 添加标题
                let header = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text("挖空练习")
                            .bold()
                            .size(32)
                            .color("303133")
                    );
                docx = docx.add_paragraph(header);

                // 添加说明
                let tip = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text("请根据记忆填写空白处，完成后对照答案检查")
                            .italic()
                            .size(18)
                            .color("909399")
                    );
                docx = docx.add_paragraph(tip);
                continue;
            }

            if text == "[HEADING1]答案对照表[/HEADING1]" {
                is_original_section = false;
                is_cloze_section = false;
                is_answer_section = true;

                let header = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text("答案对照表")
                            .bold()
                            .size(32)
                            .color("303133")
                    );
                docx = docx.add_paragraph(header);
                continue;
            }

            // 检测统计信息行
            if text.starts_with("题目分布：") {
                let stats_para = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text(text)
                            .size(20)
                            .color("606266")
                    );
                docx = docx.add_paragraph(stats_para);
                continue;
            }

            // 处理答案行
            if text.starts_with("[ANSWER_") {
                let answer_text = text
                    .replace(&format!("[ANSWER_{}]", blank_counter), "")
                    .replace("[/ANSWER]", "");

                // 这里简化处理，实际应该构建表格
                let answer_para = DocxParagraph::new()
                    .add_run(
                        DocxRun::new()
                            .add_text(&format!("{}.", blank_counter))
                            .size(20)
                    )
                    .add_run(
                        DocxRun::new()
                            .add_text(&answer_text)
                            .bold()
                            .size(20)
                    );
                docx = docx.add_paragraph(answer_para);
                blank_counter += 1;
                continue;
            }

            // 根据当前章节选择处理方式
            if is_original_section {
                // 原文参考：保留格式，高亮显示
                let paragraph = process_word_line_with_format(line, ProcessMode::Original)?;
                docx = docx.add_paragraph(paragraph);
            } else if is_cloze_section {
                // 挖空练习：纯文本，变长下划线
                let paragraph = process_word_line_with_format(line, ProcessMode::Cloze)?;
                docx = docx.add_paragraph(paragraph);
            }
            // 答案部分已在上面处理
        }
    }

    // 如果没有检测到章节标记，使用默认处理
    if !is_original_section && !is_cloze_section && !is_answer_section {
        docx = add_word_cover(docx, &request.topic);
        docx = add_word_original_legacy(docx, request)?;
        docx = add_word_cloze_legacy(docx, request)?;
        docx = add_word_answer_key_legacy(docx, request)?;
    }

    let mut buffer = Vec::new();
    {
        let mut cursor = Cursor::new(&mut buffer);
        docx.build().pack(&mut cursor)
            .map_err(|e| format!("保存Word失败: {}", e))?;
    }

    log::info!("Word 生成成功，大小: {} 字节", buffer.len());
    println!("Word 生成成功，大小: {} 字节", buffer.len());
    Ok(buffer)
}

/// 处理模式
#[derive(Clone, Copy)]
enum ProcessMode {
    Original,  // 原文参考：高亮显示，不挖空
    Cloze,     // 挖空练习：变长下划线挖空
}

/// 统一处理函数：支持格式标记和两种模式
fn process_word_line_with_format(
    line: &LineContent,
    mode: ProcessMode
) -> Result<DocxParagraph, String> {
    let text = &line.text;

    // 解析格式标记
    let (actual_text, heading_level, is_list_item, list_bullet) = parse_format_markers(text);

    let mut highlights = line.highlights.clone();
    highlights.sort_by_key(|h| actual_text.find(&h.text).unwrap_or(usize::MAX));

    let mut paragraph = DocxParagraph::new();

    // 标题处理
    if let Some(level) = heading_level {
        let font_size = match level {
            1 => 48,
            2 => 36,
            3 => 28,
            4 => 24,
            _ => 22,
        };

        paragraph = paragraph.align(AlignmentType::Left);
        let mut last_end = 0;
        let mut blank_num = 1;

        for h in highlights {
            if let Some(start) = actual_text[last_end..].find(&h.text) {
                let start = start + last_end;

                if start > last_end {
                    paragraph = paragraph.add_run(
                        DocxRun::new()
                            .add_text(&actual_text[last_end..start])
                            .bold()
                            .size(font_size)
                    );
                }

                match mode {
                    ProcessMode::Original => {
                        let color = get_word_highlight_color(&h.color);
                        paragraph = paragraph.add_run(
                            DocxRun::new()
                                .add_text(&h.text)
                                .bold()
                                .size(font_size)
                                .highlight(color)
                        );
                    }
                    ProcessMode::Cloze => {
                        let underscore_len = calculate_underscore_length(&h.text);
                        let blank_text = format!("({}){}", blank_num, "_".repeat(underscore_len));

                        paragraph = paragraph.add_run(
                            DocxRun::new()
                                .add_text(&blank_text)
                                .bold()
                                .size(font_size)
                                .color("409EFF")
                                .underline("single")
                        );
                        blank_num += 1;
                    }
                }

                last_end = start + h.text.len();
            }
        }

        if last_end < actual_text.len() {
            paragraph = paragraph.add_run(
                DocxRun::new()
                    .add_text(&actual_text[last_end..])
                    .bold()
                    .size(font_size)
            );
        }

        return Ok(paragraph);
    }

    // 列表项前缀
    if is_list_item {
        paragraph = paragraph.add_run(
            DocxRun::new()
                .add_text(&list_bullet)
                .size(22)
        );
    }

    // 普通段落
    let mut last_end = 0;
    let mut blank_num = 1;

    for h in highlights {
        if let Some(start) = actual_text[last_end..].find(&h.text) {
            let start = start + last_end;

            if start > last_end {
                paragraph = add_run_with_format(paragraph, &actual_text[last_end..start], false);
            }

            match mode {
                ProcessMode::Original => {
                    let color = get_word_highlight_color(&h.color);
                    paragraph = paragraph.add_run(
                        DocxRun::new()
                            .add_text(&h.text)
                            .bold()
                            .size(22)
                            .highlight(color)
                    );
                }
                ProcessMode::Cloze => {
                    let underscore_len = calculate_underscore_length(&h.text);
                    let blank_text = format!("({}){}", blank_num, "_".repeat(underscore_len));

                    paragraph = paragraph.add_run(
                        DocxRun::new()
                            .add_text(&blank_text)
                            .bold()
                            .size(22)
                            .color("409EFF")
                            .underline("single")
                    );
                    blank_num += 1;
                }
            }

            last_end = start + h.text.len();
        }
    }

    if last_end < actual_text.len() {
        paragraph = add_run_with_format(paragraph, &actual_text[last_end..], false);
    }

    Ok(paragraph)
}

/// 计算下划线长度（根据字符宽度）
fn calculate_underscore_length(text: &str) -> usize {
    let mut width = 0;
    for ch in text.chars() {
        // 中文字符和全角字符算2个宽度
        if ch as u32 >= 0x4E00 && ch as u32 <= 0x9FFF || ch as u32 > 127 {
            width += 2;
        } else {
            width += 1;
        }
    }
    // 最小长度3，加一些余量
    width.max(3) + 2
}

/// 解析格式标记
fn parse_format_markers(text: &str) -> (String, Option<i32>, bool, String) {
    // 标题 [HEADING1]...[/HEADING1]
    for level in 1..=6 {
        let open_tag = format!("[HEADING{}]", level);
        let close_tag = format!("[/HEADING{}]", level);

        if text.starts_with(&open_tag) && text.ends_with(&close_tag) {
            let content = &text[open_tag.len()..text.len() - close_tag.len()];
            return (content.to_string(), Some(level), false, String::new());
        }
    }

    // 无序列表 [UL_ITEM]...
    if text.starts_with("[UL_ITEM]") {
        let content = text.replace("[UL_ITEM]", "").replace("[/LIST_ITEM]", "");
        let bullet = if content.starts_with("• ") {
            "• "
        } else {
            "• "
        };
        let clean_content = content.trim_start_matches("• ").trim();
        return (clean_content.to_string(), None, true, bullet.to_string());
    }

    // 有序列表 [OL_ITEM]...
    if text.starts_with("[OL_ITEM]") {
        let content = text.replace("[OL_ITEM]", "").replace("[/LIST_ITEM]", "");
        // 提取序号
        let bullet = if let Some(pos) = content.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ' ') {
            let num = content[..pos].trim();
            format!("{} ", num)
        } else {
            "".to_string()
        };
        return (content.trim().to_string(), None, true, bullet);
    }

    // 普通文本，清理可能的残留标记
    let clean = text
        .replace("[P]", "").replace("[/P]", "")
        .replace("[B]", "").replace("[/B]", "")
        .replace("[I]", "").replace("[/I]", "")
        .replace("[UL]", "").replace("[/UL]", "")
        .replace("[OL]", "").replace("[/OL]", "")
        .replace("[LI]", "").replace("[/LI]", "");

    (clean, None, false, String::new())
}

/// 添加带格式解析的文本运行
fn add_run_with_format(paragraph: DocxParagraph, text: &str, _in_bold: bool) -> DocxParagraph {
    let mut result = paragraph;
    let mut remaining = text.to_string();

    while !remaining.is_empty() {
        if let Some(start) = remaining.find("[B]") {
            if start > 0 {
                result = result.add_run(
                    DocxRun::new()
                        .add_text(&remaining[..start])
                        .size(22)
                );
            }

            let content_start = start + 3;
            if let Some(end) = remaining[content_start..].find("[/B]") {
                let bold_text = &remaining[content_start..content_start + end];
                result = result.add_run(
                    DocxRun::new()
                        .add_text(bold_text)
                        .bold()
                        .size(22)
                );
                remaining = remaining[content_start + end + 4..].to_string();
            } else {
                result = result.add_run(
                    DocxRun::new()
                        .add_text(&remaining[start..])
                        .size(22)
                );
                break;
            }
        } else if let Some(start) = remaining.find("[I]") {
            if start > 0 {
                result = result.add_run(
                    DocxRun::new()
                        .add_text(&remaining[..start])
                        .size(22)
                );
            }

            let content_start = start + 3;
            if let Some(end) = remaining[content_start..].find("[/I]") {
                let italic_text = &remaining[content_start..content_start + end];
                result = result.add_run(
                    DocxRun::new()
                        .add_text(italic_text)
                        .italic()
                        .size(22)
                );
                remaining = remaining[content_start + end + 4..].to_string();
            } else {
                result = result.add_run(
                    DocxRun::new()
                        .add_text(&remaining[start..])
                        .size(22)
                );
                break;
            }
        } else {
            result = result.add_run(
                DocxRun::new()
                    .add_text(&remaining)
                    .size(22)
            );
            break;
        }
    }

    result
}

// ==================== 遗留函数（兼容旧格式） ====================

fn add_word_cover(mut docx: docx_rs::Docx, topic: &str) -> docx_rs::Docx {
    for _ in 0..8 {
        docx = docx.add_paragraph(DocxParagraph::new());
    }

    let title = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text(topic)
                .bold()
                .size(72)
                .color("667EEA")
        )
        .align(AlignmentType::Center);
    docx = docx.add_paragraph(title);

    let subtitle = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("挖空记忆练习")
                .size(40)
                .color("764BA2")
        )
        .align(AlignmentType::Center);
    docx = docx.add_paragraph(subtitle);

    let line = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("━━━━━━━━━━━━━━━━━━━━━━")
                .size(24)
                .color("CCCCCC")
        )
        .align(AlignmentType::Center);
    docx = docx.add_paragraph(line);

    let info = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("本练习包含：原文参考 | 挖空练习 | 答案对照")
                .size(22)
                .color("999999")
        )
        .align(AlignmentType::Center);
    docx = docx.add_paragraph(info);

    docx.add_paragraph(DocxParagraph::new().page_break_before(true))
}

fn add_word_original_legacy(
    mut docx: docx_rs::Docx,
    request: &GenerateDocumentRequest
) -> Result<docx_rs::Docx, String> {
    let header = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("原文参考")
                .bold()
                .size(32)
                .color("303133")
        );
    docx = docx.add_paragraph(header);

    let tip = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("重点内容已用彩色背景标注")
                .italic()
                .size(18)
                .color("909399")
        );
    docx = docx.add_paragraph(tip);

    for para in &request.paragraphs {
        for line in &para.lines {
            // 解构元组，只取 Paragraph
            let (paragraph, _blank_num) = process_word_line_with_blanks_legacy(line, false)?;
            docx = docx.add_paragraph(paragraph);
        }
    }

    Ok(docx.add_paragraph(DocxParagraph::new().page_break_before(true)))
}

fn add_word_cloze_legacy(
    mut docx: docx_rs::Docx,
    request: &GenerateDocumentRequest
) -> Result<docx_rs::Docx, String> {
    let header = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("挖空练习")
                .bold()
                .size(32)
                .color("303133")
        );
    docx = docx.add_paragraph(header);

    let tip = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("请根据记忆填写空白处，完成后对照答案检查")
                .italic()
                .size(18)
                .color("909399")
        );
    docx = docx.add_paragraph(tip);

    let all_highlights: Vec<&HighlightInfo> = request.paragraphs
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.highlights)
        .collect();

    let stats = calculate_stats(&all_highlights);
    let stats_text = format!(
        "题目分布：基础 {} 处  |  进阶 {} 处  |  难点 {} 处",
        stats.get("easy").unwrap_or(&0),
        stats.get("medium").unwrap_or(&0),
        stats.get("hard").unwrap_or(&0)
    );

    let stats_para = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text(&stats_text)
                .size(20)
                .color("606266")
        );
    docx = docx.add_paragraph(stats_para);

    let mut blank_num = 1;
    for para in &request.paragraphs {
        for line in &para.lines {
            let (paragraph, new_blank_num) = process_word_line_with_blanks_legacy(line, true)?;
            blank_num = new_blank_num; // 更新 blank_num
            docx = docx.add_paragraph(paragraph);
        }
    }

    Ok(docx.add_paragraph(DocxParagraph::new().page_break_before(true)))
}

fn add_word_answer_key_legacy(
    mut docx: docx_rs::Docx,
    request: &GenerateDocumentRequest
) -> Result<docx_rs::Docx, String> {
    let header = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("答案对照表")
                .bold()
                .size(32)
                .color("303133")
        );
    docx = docx.add_paragraph(header);

    let all_highlights: Vec<&HighlightInfo> = request.paragraphs
        .iter()
        .flat_map(|p| &p.lines)
        .flat_map(|l| &l.highlights)
        .collect();

    let mut table = Table::new(vec![]);

    let header_cells = vec![
        TableCell::new()
            .add_paragraph(
                DocxParagraph::new()
                    .add_run(DocxRun::new().add_text("序号").bold().size(22))
                    .align(AlignmentType::Center)
            ),
        TableCell::new()
            .add_paragraph(
                DocxParagraph::new()
                    .add_run(DocxRun::new().add_text("答案内容").bold().size(22))
                    .align(AlignmentType::Center)
            ),
        TableCell::new()
            .add_paragraph(
                DocxParagraph::new()
                    .add_run(DocxRun::new().add_text("难度").bold().size(22))
                    .align(AlignmentType::Center)
            ),
        TableCell::new()
            .add_paragraph(
                DocxParagraph::new()
                    .add_run(DocxRun::new().add_text("掌握情况").bold().size(22))
                    .align(AlignmentType::Center)
            ),
    ];

    table = table.add_row(TableRow::new(header_cells));

    for (i, h) in all_highlights.iter().enumerate() {
        let cells = vec![
            TableCell::new()
                .add_paragraph(
                    DocxParagraph::new()
                        .add_run(DocxRun::new().add_text(&(i + 1).to_string()).size(20))
                        .align(AlignmentType::Center)
                ),
            TableCell::new()
                .add_paragraph(
                    DocxParagraph::new()
                        .add_run(DocxRun::new().add_text(&h.text).bold().size(20))
                ),
            TableCell::new()
                .add_paragraph(
                    DocxParagraph::new()
                        .add_run(DocxRun::new().add_text(&get_difficulty_text(&h.difficulty)).size(20))
                        .align(AlignmentType::Center)
                ),
            TableCell::new()
                .add_paragraph(
                    DocxParagraph::new()
                        .add_run(DocxRun::new().add_text("☐ 已掌握    ☐ 需复习").size(20))
                        .align(AlignmentType::Center)
                ),
        ];

        table = table.add_row(TableRow::new(cells));
    }

    docx = docx.add_table(table);

    let note = DocxParagraph::new()
        .add_run(
            DocxRun::new()
                .add_text("提示：建议将掌握情况为\"需复习\"的题目加入错题本，重点复习")
                .italic()
                .size(18)
                .color("909399")
        );
    docx = docx.add_paragraph(note);

    Ok(docx)
}

fn process_word_line_with_blanks_legacy(
    line: &LineContent,
    is_cloze: bool,
) -> Result<(DocxParagraph, i32), String> {
    let text = &line.text;
    let mut highlights = line.highlights.clone();
    highlights.sort_by_key(|h| text.find(&h.text).unwrap_or(usize::MAX));

    let mut paragraph = DocxParagraph::new();
    let mut blank_num = 1;
    let mut last_end = 0;

    for h in highlights {
        if let Some(start) = text[last_end..].find(&h.text) {
            let start = start + last_end;

            if start > last_end {
                paragraph = paragraph.add_run(
                    DocxRun::new()
                        .add_text(&text[last_end..start])
                        .size(22)
                );
            }

            if is_cloze {
                let blank_len = (h.text.len() * 2 + 2).max(10);
                let blank_text = format!("({}){}", blank_num, "_".repeat(blank_len));

                paragraph = paragraph.add_run(
                    DocxRun::new()
                        .add_text(&blank_text)
                        .size(22)
                        .color("409EFF")
                        .bold()
                        .underline("single")
                );
            } else {
                let color = get_word_highlight_color(&h.color);
                paragraph = paragraph.add_run(
                    DocxRun::new()
                        .add_text(&h.text)
                        .bold()
                        .size(22)
                        .highlight(color)
                );
            }

            blank_num += 1;
            last_end = start + h.text.len();
        }
    }

    if last_end < text.len() {
        paragraph = paragraph.add_run(
            DocxRun::new()
                .add_text(&text[last_end..])
                .size(22)
        );
    }

    Ok((paragraph, blank_num))
}

// ==================== 辅助函数 ====================

fn calculate_stats(highlights: &[&HighlightInfo]) -> HashMap<String, i32> {
    let mut stats = HashMap::new();
    for h in highlights {
        let diff = if h.difficulty.is_empty() { "medium" } else { &h.difficulty };
        *stats.entry(diff.to_string()).or_insert(0) += 1;
    }
    stats
}

fn get_difficulty_text(difficulty: &str) -> String {
    match difficulty {
        "easy" => "⭐ 基础".to_string(),
        "hard" => "⭐⭐⭐ 难点".to_string(),
        _ => "⭐⭐ 进阶".to_string(),
    }
}

fn get_word_highlight_color(color: &str) -> &'static str {
    match color {
        "yellow" => "yellow",
        "green" => "green",
        "red" => "red",
        "blue" => "blue",
        _ => "yellow",
    }
}

// ==================== 文档解析 ====================

pub fn parse_docx(data: &[u8]) -> Result<ParseResult, String> {
    let doc = read_docx(data)
        .map_err(|e| format!("读取DOCX失败: {}", e))?;

    let mut content = String::new();
    let mut title: Option<String> = None;

    for child in &doc.document.children {
        if let DocumentChild::Paragraph(para) = child {
            let para_text = extract_paragraph_text(para);
            if !para_text.is_empty() {
                if title.is_none() && !para_text.trim().is_empty() {
                    title = Some(para_text.trim().to_string());
                }
                content.push_str(&para_text);
                content.push('\n');
            }
        }
    }

    Ok(ParseResult {
        content: content.trim().to_string(),
        title,
    })
}

fn extract_paragraph_text(para: &docx_rs::Paragraph) -> String {
    let mut text = String::new();

    for child in &para.children {
        if let ParagraphChild::Run(run) = child {
            for run_child in &run.children {
                if let RunChild::Text(t) = run_child {
                    text.push_str(&t.text);
                }
            }
        }
    }

    text
}