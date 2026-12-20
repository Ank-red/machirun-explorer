//! ローカル報告書控え保存・パス安全検証サービスの単体テスト。

use super::*;
use crate::services::pdf_report::{PdfReportInput, generate_official_report_pdf};
use image::{ImageBuffer, Rgb};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_temp_dir(prefix: &str) -> PathBuf {
    let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "explorer_store_test_{prefix}_{}_{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("一時テストディレクトリの作成に失敗");
    dir
}

fn build_tainted_png_with_text_chunk(secret_payload: &[u8]) -> Vec<u8> {
    let img = ImageBuffer::from_pixel(24, 24, Rgb([40u8, 120u8, 180u8]));
    let mut cursor = std::io::Cursor::new(Vec::new());
    img.write_to(&mut cursor, image::ImageFormat::Png)
        .expect("テスト用基準 PNG エンコード失敗");
    let base_png = cursor.into_inner();

    let mut crc = flate2::Crc::new();
    crc.update(b"tEXt");
    crc.update(secret_payload);

    let mut tainted = Vec::with_capacity(base_png.len() + secret_payload.len() + 12);
    tainted.extend_from_slice(&base_png[..base_png.len() - 12]);
    tainted.extend_from_slice(&(secret_payload.len() as u32).to_be_bytes());
    tainted.extend_from_slice(b"tEXt");
    tainted.extend_from_slice(secret_payload);
    tainted.extend_from_slice(&crc.sum().to_be_bytes());
    tainted.extend_from_slice(&base_png[base_png.len() - 12..]);
    tainted
}

#[test]
fn sanitize_name_blocks_path_traversal_and_trailing_dots() {
    assert_eq!(sanitize_name(""), "report");
    assert_eq!(sanitize_name(".."), "report");
    assert_eq!(sanitize_name("route/1:test."), "route_1_test");
}

#[test]
fn creates_local_report_without_touching_source_and_strips_metadata() {
    let root = make_temp_dir("nondestructive");
    let vrchat_dir = root.join("vrchat_pictures/2026-12");
    let reports_dir = root.join("reports");
    fs::create_dir_all(&vrchat_dir).expect("仮想写真フォルダ作成失敗");

    let secret_x = "412.789";
    let secret_world_id = "wrld_secret";

    let source_photo = vrchat_dir.join("VRChat_2026-12-20_01.png");
    let tainted_png = build_tainted_png_with_text_chunk(
        format!("Description\0{secret_world_id} x={secret_x}").as_bytes(),
    );
    fs::write(&source_photo, &tainted_png).expect("仮想写真保存失敗");
    let before = fs::read(&source_photo).expect("元写真読込失敗");

    let template = ReportTemplateSettings {
        organization_name: "任意調査グループ".to_string(),
        recipient_title: "関係各位".to_string(),
        document_title: "現地確認書".to_string(),
        stamp_top: "受付".to_string(),
        stamp_bottom: "済".to_string(),
        footer_name: "Machirun Explorer".to_string(),
    };

    let pdf = generate_official_report_pdf(&PdfReportInput {
        template: template.clone(),
        document_number: "DOC-2026-011".to_string(),
        report_date: "2026-12-20".to_string(),
        title: "照明状況確認".to_string(),
        reporter: "調査員".to_string(),
        area: "第一調査区".to_string(),
        summary: "点灯状態および見通し良好。".to_string(),
        source_photo_name: Some("VRChat_2026-12-20_01.png".to_string()),
        photo_bytes: Some(before.clone()),
    })
    .expect("PDF 生成失敗");

    let created = create_local_report_archive(&LocalReportArchiveParams {
        reports_base_dir: &reports_dir,
        template: &template,
        document_number: "DOC-2026-011",
        report_date: "2026-12-20",
        title: "照明状況確認",
        reporter: "調査員",
        area: "第一調査区",
        summary: "点灯状態および見通し良好。",
        pdf_bytes: &pdf.bytes,
        source_photo_path: Some(&source_photo),
        copy_photo_locally: true,
        pose_cached: true,
    })
    .expect("ローカル報告保存失敗");

    assert_eq!(fs::read(&source_photo).expect("元写真再読込失敗"), before);
    assert!(created.has_pdf);
    assert_eq!(created.copied_photo_file.as_deref(), Some("photo.png"));
    assert_eq!(created.organization_name, "任意調査グループ");
    assert_eq!(created.document_title, "現地確認書");

    let copied_bytes = fs::read(created.root_dir.join("photo.png")).expect("控え写真読込失敗");
    assert!(
        !copied_bytes
            .windows(secret_world_id.len())
            .any(|w| w == secret_world_id.as_bytes())
    );
    assert!(!copied_bytes.windows(b"tEXt".len()).any(|w| w == b"tEXt"));

    let record_raw =
        fs::read_to_string(created.root_dir.join(REPORT_RECORD_FILE)).expect("JSON 読込失敗");
    assert!(!record_raw.contains(secret_x));
    assert!(!record_raw.contains(secret_world_id));
    assert!(!record_raw.contains("\"pose\""));
    assert!(!record_raw.contains("worldId"));

    let listed = list_report_records(&reports_dir).expect("一覧取得失敗");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].core.document_number, "DOC-2026-011");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn validate_open_target_rejects_traversal_and_non_pdf_files() {
    let root = make_temp_dir("open_target");
    let real_pdf = root.join("report.pdf");
    let exe_file = root.join("payload.exe");
    fs::write(&real_pdf, b"%PDF-1.4\n%%EOF\n").expect("PDF 作成失敗");
    fs::write(&exe_file, b"MZ").expect("擬似 EXE 作成失敗");

    assert!(validate_open_target(&root.to_string_lossy()).is_ok());
    assert!(validate_open_target(&real_pdf.to_string_lossy()).is_ok());
    assert!(validate_open_target(&exe_file.to_string_lossy()).is_err());
    assert!(validate_open_target(&format!("{}/../report.pdf", root.display())).is_err());

    let _ = fs::remove_dir_all(&root);
}
