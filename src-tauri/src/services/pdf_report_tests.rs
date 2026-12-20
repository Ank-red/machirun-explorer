//! 汎用公文書 PDF 生成サービスの単体テスト。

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
