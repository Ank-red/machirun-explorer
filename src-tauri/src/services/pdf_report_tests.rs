//! 汎用公文書 PDF 生成サービスの単体テスト。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use flate2::read::ZlibDecoder;
use image::{ImageBuffer, ImageFormat, Rgb};
use std::io::{Cursor, Read};

fn make_sample_png_bytes() -> Vec<u8> {
    let img = ImageBuffer::from_pixel(120, 90, Rgb([30u8, 120u8, 210u8]));
    let mut cursor = Cursor::new(Vec::new());
    img.write_to(&mut cursor, ImageFormat::Png)
        .expect("サンプル PNG エンコード失敗");
    cursor.into_inner()
}

fn extract_pdf_flate_streams(pdf: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let needle = b"stream\n";
    let end_needle = b"\nendstream";
    let mut pos = 0;

    while let Some(rel) = pdf[pos..].windows(needle.len()).position(|w| w == needle) {
        let start = pos + rel + needle.len();
        if let Some(end_rel) = pdf[start..]
            .windows(end_needle.len())
            .position(|w| w == end_needle)
        {
            let end = start + end_rel;
            let mut decoder = ZlibDecoder::new(&pdf[start..end]);
            let mut decoded = Vec::new();
            if decoder.read_to_end(&mut decoded).is_ok() {
                out.push(decoded);
            }
            pos = end + end_needle.len();
        } else {
            break;
        }
    }
    out
}

#[test]
fn generates_generic_japanese_pdf_with_custom_template_and_no_coordinates() {
    let secret_x = "123.4567";
    let secret_y = "-89.0123";
    let secret_world_id = "wrld_confidential_never_render";

    let input = PdfReportInput {
        template: ReportTemplateSettings {
            organization_name: "サンプル都市調査会".to_string(),
            recipient_title: "運営委員会 各位".to_string(),
            document_title: "巡回確認報告書".to_string(),
            stamp_top: "確認".to_string(),
            stamp_bottom: "済".to_string(),
            footer_name: "Machirun Explorer".to_string(),
        },
        document_number: "DOC-2026-007".to_string(),
        report_date: "2026-12-20".to_string(),
        title: "北側歩道の段差および案内板視認性の確認".to_string(),
        reporter: "調査担当".to_string(),
        area: "第一調査区画".to_string(),
        summary: "該当箇所において歩道境界の視覚誘導を確認した。照明視認性は良好である。"
            .to_string(),
        source_photo_name: Some("VRChat_2026-12-20_sample.png".to_string()),
        photo_bytes: Some(make_sample_png_bytes()),
    };

    let generated = generate_official_report_pdf(&input).expect("PDF 生成失敗");
    assert_eq!(generated.page_count, 1);
    assert!(generated.bytes.starts_with(b"%PDF-1.4\n"));
    assert!(generated.bytes.ends_with(b"%%EOF\n"));

    let streams = extract_pdf_flate_streams(&generated.bytes);
    assert_eq!(streams.len(), 1);
    let has_red_stamp_ink = streams[0]
        .as_chunks::<3>()
        .0
        .iter()
        .any(|px| px[0] > 150 && px[1] < 80 && px[2] < 80);
    assert!(
        has_red_stamp_ink,
        "受付印の赤色ピクセルが描画されていません"
    );

    let pdf_lossy = String::from_utf8_lossy(&generated.bytes);
    assert!(pdf_lossy.contains("Machirun Explorer"));
    assert!(!pdf_lossy.contains(secret_x));
    assert!(!pdf_lossy.contains(secret_y));
    assert!(!pdf_lossy.contains(secret_world_id));
}

#[test]
fn omits_stamp_when_both_stamp_labels_are_empty() {
    let input = PdfReportInput {
        template: ReportTemplateSettings {
            organization_name: "".to_string(),
            recipient_title: "".to_string(),
            document_title: "現地調査報告書".to_string(),
            stamp_top: "".to_string(),
            stamp_bottom: "".to_string(),
            footer_name: "Machirun Explorer".to_string(),
        },
        document_number: "DOC-001".to_string(),
        report_date: "2026-12-20".to_string(),
        title: "スタンプなし確認".to_string(),
        reporter: "担当".to_string(),
        area: "全域".to_string(),
        summary: "スタンプ領域に赤インクが出力されないことを確認する。".to_string(),
        source_photo_name: None,
        photo_bytes: None,
    };

    let generated = generate_official_report_pdf(&input).expect("PDF 生成失敗");
    let streams = extract_pdf_flate_streams(&generated.bytes);
    let has_red_stamp_ink = streams[0]
        .as_chunks::<3>()
        .0
        .iter()
        .any(|px| px[0] > 150 && px[1] < 80 && px[2] < 80);
    assert!(!has_red_stamp_ink, "スタンプ空欄時は赤インクが出ないべき");
}

#[test]
fn splits_long_findings_and_caps_pages_at_twenty() {
    let long_summary = std::iter::repeat_n(
        "これは最大ページ数上限の検証用長文行です。現地確認記録として複数ページ分割を検証します。",
        1_400,
    )
    .collect::<Vec<_>>()
    .join("\n");

    let input = PdfReportInput {
        template: ReportTemplateSettings::default(),
        document_number: "長文番号".repeat(30),
        report_date: "2026-12-20".to_string(),
        title: "上限検証".to_string(),
        reporter: "長い報告者".repeat(20),
        area: "長い地区".repeat(20),
        summary: long_summary,
        source_photo_name: None,
        photo_bytes: None,
    };

    let generated = generate_official_report_pdf(&input).expect("上限付き PDF 生成失敗");
    assert_eq!(generated.page_count, MAX_PDF_PAGES);
}

#[test]
fn clamps_recipient_width_away_from_stamp_and_scales_long_stamp_labels() {
    assert_eq!(stamp_label_font_size("受付"), 20.0);
    assert_eq!(stamp_label_font_size("確認済です"), 15.0);
    assert_eq!(stamp_label_font_size("確認完了印鑑"), 15.0);
    assert_eq!(stamp_label_font_size("1234"), 20.0);

    let input = PdfReportInput {
        template: ReportTemplateSettings {
            organization_name: "非常に長い名前のサンプル調査委員会テスト組織".to_string(),
            recipient_title: "非常に長い宛先名テスト運営管理委員会御中および関係者各位様一同"
                .to_string(),
            document_title: "現地調査報告書".to_string(),
            stamp_top: "確認完了印鑑".to_string(),
            stamp_bottom: "受理済テスト".to_string(),
            footer_name: "Machirun Explorer".to_string(),
        },
        document_number: "DOC-OVERLAP-001".to_string(),
        report_date: "2026-12-22".to_string(),
        title: "宛先と受付印の重なり回避検証".to_string(),
        reporter: "担当".to_string(),
        area: "全域".to_string(),
        summary:
            "長文の宛先名が受付印領域へ侵入しないこと、5〜6文字の印影が枠内に収まることを確認する。"
                .to_string(),
        source_photo_name: None,
        photo_bytes: None,
    };

    let generated = generate_official_report_pdf(&input).expect("重なり検証用 PDF 生成失敗");
    let streams = extract_pdf_flate_streams(&generated.bytes);
    let rgb = &streams[0];
    let width = PAGE_WIDTH as usize;

    // 宛先名描画行（MARGIN_TOP + 110..MARGIN_TOP + 144）のうち、受付印予約領域（right_edge 以降）に黒系インクがないこと
    let stamp_guard_x = (MARGIN_X + CONTENT_WIDTH - 148) as usize;
    let frame_inner_right = (MARGIN_X + CONTENT_WIDTH - 2) as usize;
    for y in (MARGIN_TOP + 108) as usize..(MARGIN_TOP + 144) as usize {
        for x in stamp_guard_x..frame_inner_right {
            let idx = (y * width + x) * 3;
            let [r, g, b] = [rgb[idx], rgb[idx + 1], rgb[idx + 2]];
            let is_dark_ink = r < 100 && g < 100 && b < 100;
            assert!(
                !is_dark_ink,
                "宛先名インクが受付印領域 ({x}, {y}) へはみ出しています: rgb=({r},{g},{b})"
            );
        }
    }

    // 5〜6 文字の印影文字が 15.0px に縮小され、円枠（stamp_cx ± 58）外に赤インクが出ないこと
    let stamp_cx = MARGIN_X + CONTENT_WIDTH - 64;
    let stamp_cy = MARGIN_TOP + 62;
    let stamp_outer_right = (stamp_cx + 58) as usize;
    let stamp_outer_left = (stamp_cx - 58) as usize;
    for y in (stamp_cy - 48) as usize..(stamp_cy + 48) as usize {
        for x in [stamp_outer_left - 2, stamp_outer_right + 2] {
            let idx = (y * width + x) * 3;
            let [r, g, b] = [rgb[idx], rgb[idx + 1], rgb[idx + 2]];
            let is_red = r > 150 && g < 80 && b < 80;
            assert!(
                !is_red,
                "印影文字の赤インクが外枠外 ({x}, {y}) へはみ出しています"
            );
        }
    }
}

#[test]
fn truncates_long_or_multiline_metadata_values_with_ellipsis() {
    let font = bundled_font().expect("同梱フォント読込失敗");
    let mut glyphs = GlyphCache::new(font);

    let long_value = "とても長い調査件名と対象地区の説明テキスト".repeat(6);
    let truncated = truncate_metadata_value(&mut glyphs, &long_value, 23.0, 260);
    assert!(
        truncated.ends_with('…'),
        "長文メタデータが省略記号で保護されていません: {truncated}"
    );
    assert!(glyphs.measure_text(&truncated, 23.0) <= 260.0 + 1.0);

    let multiline = "1行目のテキスト\n2行目のテキスト".repeat(4);
    let truncated_multi = truncate_metadata_value(&mut glyphs, &multiline, 23.0, 260);
    assert!(!truncated_multi.contains('\n'));
    assert!(truncated_multi.ends_with('…'));
}
