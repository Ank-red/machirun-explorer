//! 汎用公文書 PDF レンダリングサービス（純 Rust オフライン生成）。
//!
//! 同梱フォント (`NotoSansJP-Medium.woff2`) を `wuff` で展開して `fontdue` でラスタライズし、
//! `image` + `flate2` を用いて Windows / Linux 問わず文字化けゼロの A4 公文書風 PDF 1.4 を生成する。
//! **設計上の最重要原則**:
//! - 特定の都市名・組織名を直書きせず、[`ReportTemplateSettings`] からすべて動的に描画する。
//! - 内部座標 (`x, y, z, rx, ry, rz`) および `world_id` は一切扱わない。

#[path = "pdf_report_canvas.rs"]
mod canvas;

use self::canvas::{GlyphCache, RgbCanvas};
use crate::error::ExplorerError;
use crate::models::ReportTemplateSettings;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use fontdue::{Font, FontSettings};
use image::imageops::FilterType;
use std::io::Write;
use std::sync::OnceLock;

/// 同梱日本語フォント (Noto Sans JP Medium WOFF2)
const BUNDLED_FONT_WOFF2: &[u8] = include_bytes!("../../assets/fonts/NotoSansJP-Medium.woff2");

/// A4 200DPI キャンバスサイズ (210mm x 297mm)
const PAGE_WIDTH: u32 = 1654;
const PAGE_HEIGHT: u32 = 2339;
/// A4 PDF ポイント寸法
const PDF_PAGE_WIDTH_PT: f32 = 595.28;
const PDF_PAGE_HEIGHT_PT: f32 = 841.89;

/// 極端な長文入力によるメモリ肥大化・DoS を防ぐ最大生成ページ数
const MAX_PDF_PAGES: usize = 20;

const MARGIN_X: i32 = 128;
const MARGIN_TOP: i32 = 116;
const MARGIN_BOTTOM: i32 = 112;
const CONTENT_WIDTH: i32 = PAGE_WIDTH as i32 - MARGIN_X * 2;

const COLOR_WHITE: [u8; 3] = [255, 255, 255];
const COLOR_INK: [u8; 3] = [24, 30, 38];
const COLOR_MUTED: [u8; 3] = [92, 102, 118];
const COLOR_BORDER: [u8; 3] = [68, 78, 92];
const COLOR_LIGHT_BORDER: [u8; 3] = [196, 204, 214];
const COLOR_HEADER_BG: [u8; 3] = [28, 52, 78];
const COLOR_TABLE_LABEL_BG: [u8; 3] = [238, 242, 246];
const COLOR_PHOTO_BG: [u8; 3] = [248, 250, 252];
const COLOR_STAMP_RED: [u8; 3] = [186, 36, 36];

static FONT_CACHE: OnceLock<Result<Font, String>> = OnceLock::new();

/// オフライン PDF 生成用の公開入力（内部座標フィールドを持たない）
#[derive(Debug, Clone)]
pub struct PdfReportInput {
    /// 汎用テンプレート設定（組織名・宛先・表題・受付印・フッター）
    pub template: ReportTemplateSettings,
    /// 文書番号（任意）
    pub document_number: String,
    /// 報告日（`YYYY-MM-DD`）
    pub report_date: String,
    /// 調査件名
    pub title: String,
    /// 報告者名
    pub reporter: String,
    /// 対象地区・区分
    pub area: String,
    /// 調査所見・報告本文
    pub summary: String,
    /// 参考写真ファイル名（ファイル名のみ・座標やフルパスは含めない）
    pub source_photo_name: Option<String>,
    /// 添付する現場写真の生バイト列（Read-Only で読み込み済み）
    pub photo_bytes: Option<Vec<u8>>,
}

/// 生成済み PDF のメタ情報付きバイト列
pub struct GeneratedPdf {
    /// PDF 1.4 バイナリ本体
    pub bytes: Vec<u8>,
    /// 生成された総ページ数
    pub page_count: usize,
}

fn bundled_font() -> Result<&'static Font, ExplorerError> {
    let res = FONT_CACHE.get_or_init(|| {
        let sfnt = wuff::decompress_woff2(BUNDLED_FONT_WOFF2)
            .map_err(|e| format!("同梱 WOFF2 フォントの展開に失敗しました: {e:?}"))?;
        Font::from_bytes(sfnt, FontSettings::default())
            .map_err(|e| format!("同梱フォントの初期化に失敗しました: {e}"))
    });
    match res {
        Ok(font) => Ok(font),
        Err(msg) => Err(ExplorerError::Report(msg.clone())),
    }
}

/// A4 公文書スタイルの汎用オフライン PDF 1.4 バイト列を生成する（座標・`world_id` 非含有）
pub fn generate_official_report_pdf(input: &PdfReportInput) -> Result<GeneratedPdf, ExplorerError> {
    let font = bundled_font()?;
    let mut glyphs = GlyphCache::new(font);
    let template = input.template.sanitized();

    let mut pages = Vec::new();
    let mut page = RgbCanvas::new(PAGE_WIDTH, PAGE_HEIGHT);

    draw_official_page_frame(&mut page);
    draw_header_block(&mut page, &mut glyphs, input, &template);
    let after_table_y = draw_metadata_table(&mut page, &mut glyphs, input, 540);
    let after_photo_y = draw_photo_section(&mut page, &mut glyphs, input, after_table_y + 26)?;

    let body_size = 24.0;
    let line_height = 38;
    let body_text_width = CONTENT_WIDTH - 48;
    let summary_text = if input.summary.trim().is_empty() {
        "（所見・報告事項の記載なし）".to_string()
    } else {
        input.summary.trim().to_string()
    };
    let wrapped_lines = glyphs.wrap_text(&summary_text, body_size, body_text_width);

    let section_top_y = after_photo_y + 24;
    let first_box_top = section_top_y + 48;
    let first_page_bottom = PAGE_HEIGHT as i32 - MARGIN_BOTTOM - 56;
    let first_capacity = ((first_page_bottom - (first_box_top + 20)) / line_height).max(4) as usize;

    page.fill_rect(
        MARGIN_X,
        section_top_y,
        CONTENT_WIDTH,
        44,
        COLOR_TABLE_LABEL_BG,
    );
    page.stroke_rect(MARGIN_X, section_top_y, CONTENT_WIDTH, 44, 2, COLOR_BORDER);
    glyphs.draw_text(
        &mut page,
        "4. 調査報告内容・所見",
        MARGIN_X + 18,
        section_top_y + 8,
        24.0,
        COLOR_INK,
    );

    let first_slice_end = wrapped_lines.len().min(first_capacity);
    let first_box_h = first_page_bottom - first_box_top;
    page.stroke_rect(
        MARGIN_X,
        first_box_top,
        CONTENT_WIDTH,
        first_box_h,
        2,
        COLOR_BORDER,
    );

    for (idx, line) in wrapped_lines[..first_slice_end].iter().enumerate() {
        let ly = first_box_top + 18 + (idx as i32) * line_height;
        glyphs.draw_text(&mut page, line, MARGIN_X + 24, ly, body_size, COLOR_INK);
    }

    if first_slice_end == wrapped_lines.len() {
        glyphs.draw_text(
            &mut page,
            "以 上",
            MARGIN_X + CONTENT_WIDTH - 92,
            first_box_top + first_box_h + 10,
            24.0,
            COLOR_INK,
        );
    }
    pages.push(page);

    append_continuation_pages(
        &mut pages,
        &mut glyphs,
        input,
        &template,
        &wrapped_lines,
        first_slice_end,
        body_size,
        line_height,
    );
    draw_page_footers(&mut pages, &mut glyphs, &template);

    let total_pages = pages.len();
    let pdf_bytes = build_pdf_1_4(&pages, &template.footer_name)?;
    Ok(GeneratedPdf {
        bytes: pdf_bytes,
        page_count: total_pages,
    })
}

#[allow(clippy::too_many_arguments)]
fn append_continuation_pages(
    pages: &mut Vec<RgbCanvas>,
    glyphs: &mut GlyphCache<'_>,
    input: &PdfReportInput,
    template: &ReportTemplateSettings,
    wrapped_lines: &[String],
    initial_cursor: usize,
    body_size: f32,
    line_height: i32,
) {
    let mut cursor = initial_cursor;
    while cursor < wrapped_lines.len() && pages.len() < MAX_PDF_PAGES {
        let mut next_page = RgbCanvas::new(PAGE_WIDTH, PAGE_HEIGHT);
        draw_official_page_frame(&mut next_page);
        let raw_title_str = format!(
            "{}（別紙続き）  文書番号: {}",
            template.document_title,
            display_or_dash(&input.document_number)
        );
        let title_str = glyphs.truncate_to_width(&raw_title_str, 24.0, CONTENT_WIDTH);
        glyphs.draw_text(
            &mut next_page,
            &title_str,
            MARGIN_X,
            MARGIN_TOP + 12,
            24.0,
            COLOR_INK,
        );
        next_page.fill_rect(MARGIN_X, MARGIN_TOP + 54, CONTENT_WIDTH, 3, COLOR_INK);

        let box_top = MARGIN_TOP + 76;
        let box_bottom = PAGE_HEIGHT as i32 - MARGIN_BOTTOM - 56;
        let capacity = ((box_bottom - (box_top + 20)) / line_height).max(4) as usize;
        let is_last_allowed_page = pages.len() + 1 == MAX_PDF_PAGES;
        let raw_end = (cursor + capacity).min(wrapped_lines.len());
        let truncated = is_last_allowed_page && raw_end < wrapped_lines.len();
        let end = if truncated {
            (cursor + capacity.saturating_sub(1)).min(wrapped_lines.len())
        } else {
            raw_end
        };
        let box_h = box_bottom - box_top;

        next_page.stroke_rect(MARGIN_X, box_top, CONTENT_WIDTH, box_h, 2, COLOR_BORDER);
        for (idx, line) in wrapped_lines[cursor..end].iter().enumerate() {
            let ly = box_top + 18 + (idx as i32) * line_height;
            glyphs.draw_text(
                &mut next_page,
                line,
                MARGIN_X + 24,
                ly,
                body_size,
                COLOR_INK,
            );
        }

        if truncated {
            let notice_idx = end.saturating_sub(cursor) as i32;
            let ly = box_top + 18 + notice_idx * line_height;
            glyphs.draw_text(
                &mut next_page,
                "…（最大 20 ページ上限のため以降省略）",
                MARGIN_X + 24,
                ly,
                body_size,
                COLOR_MUTED,
            );
        } else if end == wrapped_lines.len() {
            glyphs.draw_text(
                &mut next_page,
                "以 上",
                MARGIN_X + CONTENT_WIDTH - 92,
                box_top + box_h + 10,
                24.0,
                COLOR_INK,
            );
        }
        pages.push(next_page);
        if truncated {
            break;
        }
        cursor = end;
    }
}

fn draw_page_footers(
    pages: &mut [RgbCanvas],
    glyphs: &mut GlyphCache<'_>,
    template: &ReportTemplateSettings,
) {
    let footer_left = build_footer_label(template);
    let total_pages = pages.len();
    for (idx, p) in pages.iter_mut().enumerate() {
        let clamped_footer = glyphs.truncate_to_width(&footer_left, 19.0, CONTENT_WIDTH - 120);
        glyphs.draw_text(
            p,
            &clamped_footer,
            MARGIN_X,
            PAGE_HEIGHT as i32 - MARGIN_BOTTOM + 22,
            19.0,
            COLOR_MUTED,
        );
        let footer_right = format!("{} / {}", idx + 1, total_pages);
        let rw = glyphs.measure_text(&footer_right, 19.0).ceil() as i32;
        glyphs.draw_text(
            p,
            &footer_right,
            MARGIN_X + CONTENT_WIDTH - rw,
            PAGE_HEIGHT as i32 - MARGIN_BOTTOM + 22,
            19.0,
            COLOR_MUTED,
        );
    }
}

fn build_footer_label(template: &ReportTemplateSettings) -> String {
    if template.organization_name.is_empty() {
        format!(
            "{}（{} オフライン生成）",
            template.document_title, template.footer_name
        )
    } else {
        format!(
            "{}  {}（{} オフライン生成）",
            template.organization_name, template.document_title, template.footer_name
        )
    }
}

fn format_banner_heading(title: &str) -> String {
    let char_count = title.chars().count();
    if char_count <= 9 && !title.contains(' ') {
        title
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        title.to_string()
    }
}

fn display_or_dash(val: &str) -> &str {
    let trimmed = val.trim();
    if trimmed.is_empty() { "-" } else { trimmed }
}

fn stamp_label_font_size(label: &str) -> f32 {
    if label.chars().count() >= 5 {
        15.0
    } else {
        20.0
    }
}

fn truncate_metadata_value(
    glyphs: &mut GlyphCache<'_>,
    value: &str,
    size_px: f32,
    max_width_px: i32,
) -> String {
    let single_line = value.replace("\r\n", " ").replace(['\r', '\n'], " ");
    glyphs.truncate_to_width(&single_line, size_px, max_width_px)
}

fn draw_official_page_frame(page: &mut RgbCanvas) {
    page.stroke_rect(
        MARGIN_X - 24,
        MARGIN_TOP - 24,
        CONTENT_WIDTH + 48,
        PAGE_HEIGHT as i32 - MARGIN_TOP - MARGIN_BOTTOM + 48,
        2,
        COLOR_LIGHT_BORDER,
    );
}

fn draw_receipt_stamp(
    page: &mut RgbCanvas,
    glyphs: &mut GlyphCache<'_>,
    template: &ReportTemplateSettings,
) {
    let stamp_cx = MARGIN_X + CONTENT_WIDTH - 64;
    let stamp_cy = MARGIN_TOP + 62;
    page.draw_circle_outline(stamp_cx, stamp_cy, 54, 4, COLOR_STAMP_RED);
    page.fill_rect(stamp_cx - 48, stamp_cy - 1, 96, 2, COLOR_STAMP_RED);

    if !template.stamp_top.is_empty() {
        let font_size = stamp_label_font_size(&template.stamp_top);
        let top_label = glyphs.truncate_to_width(&template.stamp_top, font_size, 88);
        let tw = glyphs.measure_text(&top_label, font_size).ceil() as i32;
        let top_y = if font_size <= 15.0 {
            stamp_cy - 28
        } else {
            stamp_cy - 34
        };
        glyphs.draw_text(
            page,
            &top_label,
            stamp_cx - tw / 2,
            top_y,
            font_size,
            COLOR_STAMP_RED,
        );
    }
    if !template.stamp_bottom.is_empty() {
        let font_size = stamp_label_font_size(&template.stamp_bottom);
        let bottom_label = glyphs.truncate_to_width(&template.stamp_bottom, font_size, 88);
        let bw = glyphs.measure_text(&bottom_label, font_size).ceil() as i32;
        let bottom_y = if font_size <= 15.0 {
            stamp_cy + 10
        } else {
            stamp_cy + 8
        };
        glyphs.draw_text(
            page,
            &bottom_label,
            stamp_cx - bw / 2,
            bottom_y,
            font_size,
            COLOR_STAMP_RED,
        );
    }
}

fn draw_header_block(
    page: &mut RgbCanvas,
    glyphs: &mut GlyphCache<'_>,
    input: &PdfReportInput,
    template: &ReportTemplateSettings,
) {
    let show_stamp = !template.stamp_top.is_empty() || !template.stamp_bottom.is_empty();
    let right_edge = if show_stamp {
        MARGIN_X + CONTENT_WIDTH - 148
    } else {
        MARGIN_X + CONTENT_WIDTH
    };
    let top_right_max_w = (right_edge - MARGIN_X).max(160);

    let doc_label = glyphs.truncate_to_width(
        &format!("文書番号：{}", display_or_dash(&input.document_number)),
        22.0,
        top_right_max_w,
    );
    let date_label = glyphs.truncate_to_width(
        &format!("報告日：{}", display_or_dash(&input.report_date)),
        22.0,
        top_right_max_w,
    );
    let doc_w = glyphs.measure_text(&doc_label, 22.0).ceil() as i32;
    let date_w = glyphs.measure_text(&date_label, 22.0).ceil() as i32;
    glyphs.draw_text(
        page,
        &doc_label,
        (right_edge - doc_w).max(MARGIN_X),
        MARGIN_TOP + 8,
        22.0,
        COLOR_INK,
    );
    glyphs.draw_text(
        page,
        &date_label,
        (right_edge - date_w).max(MARGIN_X),
        MARGIN_TOP + 42,
        22.0,
        COLOR_INK,
    );

    if show_stamp {
        draw_receipt_stamp(page, glyphs, template);
    }

    let left_max_w = (right_edge - MARGIN_X - 16).max(200);
    if !template.organization_name.is_empty() {
        let org_label = glyphs.truncate_to_width(&template.organization_name, 22.0, left_max_w);
        glyphs.draw_text(
            page,
            &org_label,
            MARGIN_X,
            MARGIN_TOP + 76,
            22.0,
            COLOR_MUTED,
        );
    }

    if !template.recipient_title.is_empty() {
        let recipient_label = glyphs.truncate_to_width(&template.recipient_title, 28.0, left_max_w);
        glyphs.draw_text(
            page,
            &recipient_label,
            MARGIN_X,
            MARGIN_TOP + 110,
            28.0,
            COLOR_INK,
        );
    }

    let reporter_line = glyphs.truncate_to_width(
        &format!("報告者：{}", display_or_dash(&input.reporter)),
        23.0,
        CONTENT_WIDTH,
    );
    let area_line = glyphs.truncate_to_width(
        &format!("対象区分：{}", display_or_dash(&input.area)),
        23.0,
        CONTENT_WIDTH,
    );
    let rw = glyphs.measure_text(&reporter_line, 23.0).ceil() as i32;
    let aw = glyphs.measure_text(&area_line, 23.0).ceil() as i32;
    glyphs.draw_text(
        page,
        &reporter_line,
        (MARGIN_X + CONTENT_WIDTH - rw).max(MARGIN_X),
        MARGIN_TOP + 156,
        23.0,
        COLOR_INK,
    );
    glyphs.draw_text(
        page,
        &area_line,
        (MARGIN_X + CONTENT_WIDTH - aw).max(MARGIN_X),
        MARGIN_TOP + 190,
        23.0,
        COLOR_INK,
    );

    draw_header_banner(page, glyphs, &template.document_title);
}

fn draw_header_banner(page: &mut RgbCanvas, glyphs: &mut GlyphCache<'_>, document_title: &str) {
    let banner_y = MARGIN_TOP + 252;
    let banner_h = 84;
    page.fill_rect(MARGIN_X, banner_y, CONTENT_WIDTH, banner_h, COLOR_HEADER_BG);
    let heading_raw = format_banner_heading(document_title);
    let heading = glyphs.truncate_to_width(&heading_raw, 40.0, CONTENT_WIDTH - 48);
    let hw = glyphs.measure_text(&heading, 40.0).ceil() as i32;
    glyphs.draw_text(
        page,
        &heading,
        MARGIN_X + (CONTENT_WIDTH - hw) / 2,
        banner_y + 19,
        40.0,
        COLOR_WHITE,
    );

    glyphs.draw_text(
        page,
        "下記のとおり現地調査を実施しましたので、記録を添えて報告いたします。",
        MARGIN_X,
        banner_y + banner_h + 24,
        23.0,
        COLOR_INK,
    );
    glyphs.draw_text(
        page,
        "記",
        MARGIN_X + (CONTENT_WIDTH / 2) - 12,
        banner_y + banner_h + 58,
        24.0,
        COLOR_INK,
    );
}

fn draw_metadata_table(
    page: &mut RgbCanvas,
    glyphs: &mut GlyphCache<'_>,
    input: &PdfReportInput,
    start_y: i32,
) -> i32 {
    let label_col_w = 270;
    let val_col_w = CONTENT_WIDTH - label_col_w;
    let row_h = 56;
    let photo_name = input
        .source_photo_name
        .as_deref()
        .map_or("（選択写真なし）", display_or_dash);

    let rows = [
        ("1. 調査件名", display_or_dash(&input.title)),
        ("2. 対象地区・区分", display_or_dash(&input.area)),
        ("3. 参考現場写真", photo_name),
    ];

    let mut y = start_y;
    for (label, value) in rows {
        page.fill_rect(MARGIN_X, y, label_col_w, row_h, COLOR_TABLE_LABEL_BG);
        page.stroke_rect(MARGIN_X, y, label_col_w, row_h, 2, COLOR_BORDER);
        page.stroke_rect(MARGIN_X + label_col_w, y, val_col_w, row_h, 2, COLOR_BORDER);

        glyphs.draw_text(page, label, MARGIN_X + 18, y + 14, 23.0, COLOR_INK);

        let single_line_val = truncate_metadata_value(glyphs, value, 23.0, val_col_w - 36);
        glyphs.draw_text(
            page,
            &single_line_val,
            MARGIN_X + label_col_w + 18,
            y + 14,
            23.0,
            COLOR_INK,
        );
        y += row_h;
    }

    y
}

fn draw_photo_section(
    page: &mut RgbCanvas,
    glyphs: &mut GlyphCache<'_>,
    input: &PdfReportInput,
    start_y: i32,
) -> Result<i32, ExplorerError> {
    let box_h = 580;
    page.fill_rect(MARGIN_X, start_y, CONTENT_WIDTH, box_h, COLOR_PHOTO_BG);
    page.stroke_rect(MARGIN_X, start_y, CONTENT_WIDTH, box_h, 2, COLOR_BORDER);

    let Some(bytes) = input.photo_bytes.as_deref() else {
        let placeholder = "（現場写真の添付なし）";
        let pw = glyphs.measure_text(placeholder, 24.0).ceil() as i32;
        glyphs.draw_text(
            page,
            placeholder,
            MARGIN_X + (CONTENT_WIDTH - pw) / 2,
            start_y + (box_h / 2) - 16,
            24.0,
            COLOR_MUTED,
        );
        return Ok(start_y + box_h);
    };

    let decoded = image::load_from_memory(bytes).map_err(|err| {
        ExplorerError::Report(format!("PDF 埋め込み用写真のデコードに失敗しました: {err}"))
    })?;

    let pad = 22;
    let avail_w = (CONTENT_WIDTH - pad * 2) as u32;
    let avail_h = (box_h - pad * 2) as u32;
    let fitted = decoded
        .resize(avail_w, avail_h, FilterType::Triangle)
        .to_rgb8();

    let fw = fitted.width() as i32;
    let fh = fitted.height() as i32;
    let px = MARGIN_X + (CONTENT_WIDTH - fw) / 2;
    let py = start_y + (box_h - fh) / 2;

    page.blit_rgb_image(px, py, fw, fh, fitted.as_raw());
    page.stroke_rect(px - 1, py - 1, fw + 2, fh + 2, 1, COLOR_LIGHT_BORDER);

    Ok(start_y + box_h)
}

fn compress_zlib(raw: &[u8]) -> Result<Vec<u8>, ExplorerError> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(raw)?;
    Ok(encoder.finish()?)
}

fn escape_pdf_literal(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii() && !c.is_control())
        .map(|c| match c {
            '(' => "\\(".to_string(),
            ')' => "\\)".to_string(),
            '\\' => "\\\\".to_string(),
            other => other.to_string(),
        })
        .collect()
}

fn build_pdf_1_4(pages: &[RgbCanvas], footer_name: &str) -> Result<Vec<u8>, ExplorerError> {
    if pages.is_empty() {
        return Err(ExplorerError::Report("PDF ページが空です".to_string()));
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets: Vec<usize> = Vec::new();
    let total_objects = 3 + pages.len() * 3;
    offsets.resize(total_objects + 1, 0);

    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 4 + i * 3 + 2))
        .collect();

    offsets[1] = out.len();
    out.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

    offsets[2] = out.len();
    let pages_obj = format!(
        "2 0 obj\n<< /Type /Pages /Kids [ {} ] /Count {} >>\nendobj\n",
        kids.join(" "),
        pages.len()
    );
    out.extend_from_slice(pages_obj.as_bytes());

    offsets[3] = out.len();
    let safe_producer = escape_pdf_literal(footer_name);
    let producer_label = if safe_producer.is_empty() {
        "Machirun Explorer".to_string()
    } else {
        safe_producer
    };
    let info_obj = format!(
        "3 0 obj\n<< /Title (Field Survey Official Report) /Producer ({producer_label} Pure Rust PDF 1.4) >>\nendobj\n"
    );
    out.extend_from_slice(info_obj.as_bytes());

    for (idx, page) in pages.iter().enumerate() {
        let img_obj_id = 4 + idx * 3;
        let content_obj_id = img_obj_id + 1;
        let page_obj_id = img_obj_id + 2;

        let compressed = compress_zlib(&page.data)?;
        offsets[img_obj_id] = out.len();
        let img_header = format!(
            "{img_obj_id} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            page.width,
            page.height,
            compressed.len()
        );
        out.extend_from_slice(img_header.as_bytes());
        out.extend_from_slice(&compressed);
        out.extend_from_slice(b"\nendstream\nendobj\n");

        let content_cmd =
            format!("q\n{PDF_PAGE_WIDTH_PT:.2} 0 0 {PDF_PAGE_HEIGHT_PT:.2} 0 0 cm\n/Im0 Do\nQ\n");
        offsets[content_obj_id] = out.len();
        let content_obj = format!(
            "{content_obj_id} 0 obj\n<< /Length {} >>\nstream\n{content_cmd}endstream\nendobj\n",
            content_cmd.len()
        );
        out.extend_from_slice(content_obj.as_bytes());

        offsets[page_obj_id] = out.len();
        let page_obj = format!(
            "{page_obj_id} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PDF_PAGE_WIDTH_PT:.2} {PDF_PAGE_HEIGHT_PT:.2}] /Resources << /XObject << /Im0 {img_obj_id} 0 R >> >> /Contents {content_obj_id} 0 R >>\nendobj\n"
        );
        out.extend_from_slice(page_obj.as_bytes());
    }

    let xref_offset = out.len();
    let xref_head = format!("xref\n0 {}\n0000000000 65535 f \n", total_objects + 1);
    out.extend_from_slice(xref_head.as_bytes());
    for offset in offsets.iter().skip(1) {
        let entry = format!("{offset:010} 00000 n \n");
        out.extend_from_slice(entry.as_bytes());
    }

    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
        total_objects + 1
    );
    out.extend_from_slice(trailer.as_bytes());

    Ok(out)
}

#[cfg(test)]
#[path = "pdf_report_tests.rs"]
mod tests;
