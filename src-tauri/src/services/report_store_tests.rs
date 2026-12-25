//! ローカル報告書控え保存・パス安全検証サービスの単体テスト。
#![allow(clippy::unwrap_used, clippy::expect_used)]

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

fn try_create_dir_link(link_path: &Path, target_dir: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target_dir, link_path).is_ok()
    }
    #[cfg(windows)]
    {
        if std::os::windows::fs::symlink_dir(target_dir, link_path).is_ok() {
            return true;
        }
        // 一般ユーザー権限では symlink_dir が失敗するため、権限不要のディレクトリジャンクションで検証する
        std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link_path)
            .arg(target_dir)
            .status()
            .is_ok_and(|s| s.success())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (link_path, target_dir);
        false
    }
}

fn try_create_file_symlink(link_path: &Path, target_file: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target_file, link_path).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target_file, link_path).is_ok()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (link_path, target_file);
        false
    }
}

#[test]
fn validate_open_directory_allows_root_and_real_subdirs_only() {
    let base = make_temp_dir("open_dir_ok");
    let allowed_root = base.join("allowed");
    let nested_dir = allowed_root.join("20261223_sample");
    let pdf_file = allowed_root.join("report.pdf");
    let exe_file = allowed_root.join("payload.exe");
    let outside_dir = base.join("outside");
    let sibling_prefix_dir = base.join("allowed-evil");

    fs::create_dir_all(&nested_dir).expect("許可サブディレクトリ作成失敗");
    fs::create_dir_all(&outside_dir).expect("許可外ディレクトリ作成失敗");
    fs::create_dir_all(&sibling_prefix_dir).expect("兄弟プレフィックス衝突ディレクトリ作成失敗");
    fs::write(&pdf_file, b"%PDF-1.4\n%%EOF\n").expect("PDF 作成失敗");
    fs::write(&exe_file, b"MZ").expect("擬似 EXE 作成失敗");

    let allowed_roots = vec![allowed_root.clone()];

    // 許可ルート自体および配下サブディレクトリは許可される
    let validated_root =
        validate_open_directory_in_roots(&allowed_root.to_string_lossy(), &allowed_roots)
            .expect("許可ルート自体が開けるべき");
    assert_eq!(
        validated_root,
        fs::canonicalize(&allowed_root).expect("canonicalize 失敗")
    );

    let validated_nested =
        validate_open_directory_in_roots(&nested_dir.to_string_lossy(), &allowed_roots)
            .expect("許可配下サブディレクトリが開けるべき");
    assert_eq!(
        validated_nested,
        fs::canonicalize(&nested_dir).expect("canonicalize 失敗")
    );

    // 配下外・兄弟プレフィックス衝突 (foo vs foo-evil)・ファイル指定はすべて拒否
    assert!(
        validate_open_directory_in_roots(&outside_dir.to_string_lossy(), &allowed_roots).is_err()
    );
    assert!(
        validate_open_directory_in_roots(&sibling_prefix_dir.to_string_lossy(), &allowed_roots)
            .is_err()
    );
    assert!(validate_open_directory_in_roots(&pdf_file.to_string_lossy(), &allowed_roots).is_err());
    assert!(validate_open_directory_in_roots(&exe_file.to_string_lossy(), &allowed_roots).is_err());

    // 空文字・空白のみ・制御文字・相対パス・.. トラバーサルはすべて拒否
    assert!(validate_open_directory_in_roots("", &allowed_roots).is_err());
    assert!(validate_open_directory_in_roots("   ", &allowed_roots).is_err());
    assert!(
        validate_open_directory_in_roots(&format!("{}\0", allowed_root.display()), &allowed_roots)
            .is_err()
    );
    assert!(
        validate_open_directory_in_roots(&format!("{}\n", allowed_root.display()), &allowed_roots)
            .is_err()
    );
    assert!(
        validate_open_directory_in_roots(&format!("{}\r", allowed_root.display()), &allowed_roots)
            .is_err()
    );
    assert!(validate_open_directory_in_roots("allowed/20261223_sample", &allowed_roots).is_err());
    assert!(validate_open_directory_in_roots("./allowed", &allowed_roots).is_err());
    assert!(
        validate_open_directory_in_roots(
            &format!("{}/../outside", allowed_root.display()),
            &allowed_roots
        )
        .is_err()
    );
    assert!(
        validate_open_directory_in_roots(
            &format!("{}/../allowed", nested_dir.display()),
            &allowed_roots
        )
        .is_err()
    );

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn validate_open_directory_rejects_symlinks_and_reparse_ancestors() {
    let base = make_temp_dir("open_dir_symlink");
    let allowed_root = base.join("allowed");
    let real_inside = allowed_root.join("real");
    let real_inside_child = real_inside.join("child");
    let outside_dir = base.join("outside");
    let outside_child = outside_dir.join("secret");

    fs::create_dir_all(&real_inside_child).expect("許可内実ディレクトリ作成失敗");
    fs::create_dir_all(&outside_child).expect("許可外実ディレクトリ作成失敗");

    let link_to_outside = allowed_root.join("link_outside");
    let link_to_inside = allowed_root.join("link_inside");
    let outside_link_to_allowed = base.join("outside_link_to_allowed");
    let allowed_link_root = base.join("allowed_link_root");

    let created_outside = try_create_dir_link(&link_to_outside, &outside_dir);
    let created_inside = try_create_dir_link(&link_to_inside, &real_inside);
    let created_reverse = try_create_dir_link(&outside_link_to_allowed, &allowed_root);
    let created_root_link = try_create_dir_link(&allowed_link_root, &outside_dir);

    let allowed_roots = vec![allowed_root.clone(), allowed_link_root.clone()];

    if created_outside {
        // 対象自体が許可外への symlink / ジャンクション
        assert!(
            validate_open_directory_in_roots(&link_to_outside.to_string_lossy(), &allowed_roots)
                .is_err()
        );
        // 祖先ディレクトリが許可外へ抜ける symlink / ジャンクション
        assert!(
            validate_open_directory_in_roots(
                &link_to_outside.join("secret").to_string_lossy(),
                &allowed_roots
            )
            .is_err()
        );
    }

    if created_inside {
        // 対象自体が許可内を指す symlink / ジャンクションでも拒否
        assert!(
            validate_open_directory_in_roots(&link_to_inside.to_string_lossy(), &allowed_roots)
                .is_err()
        );
        // 途中に symlink / ジャンクションを含む経路も拒否
        assert!(
            validate_open_directory_in_roots(
                &link_to_inside.join("child").to_string_lossy(),
                &allowed_roots
            )
            .is_err()
        );
    }

    if created_reverse {
        // 許可ルート外側の symlink 経由で許可ルート内へ到達するパスも拒否
        assert!(
            validate_open_directory_in_roots(
                &outside_link_to_allowed.join("real").to_string_lossy(),
                &allowed_roots
            )
            .is_err()
        );
    }

    if created_root_link {
        // 許可ルート自体が symlink / ジャンクションの場合はその配下を拒否
        assert!(
            validate_open_directory_in_roots(
                &allowed_link_root.join("secret").to_string_lossy(),
                &allowed_roots
            )
            .is_err()
        );
    }

    // リンクのみ先に削除してから実ディレクトリを掃除する（Windows ジャンクション安全削除）
    if created_outside {
        let _ = fs::remove_dir(&link_to_outside);
    }
    if created_inside {
        let _ = fs::remove_dir(&link_to_inside);
    }
    if created_reverse {
        let _ = fs::remove_dir(&outside_link_to_allowed);
    }
    if created_root_link {
        let _ = fs::remove_dir(&allowed_link_root);
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn validate_open_pdf_in_roots_enforces_root_extension_and_non_symlink() {
    let base = make_temp_dir("open_pdf");
    let allowed_root = base.join("reports");
    let sibling_dir = base.join("reports-evil");
    let outside_dir = base.join("outside");
    let report_dir = allowed_root.join("20261223_case");
    fs::create_dir_all(&report_dir).expect("報告書フォルダ作成失敗");
    fs::create_dir_all(&sibling_dir).expect("兄弟フォルダ作成失敗");
    fs::create_dir_all(&outside_dir).expect("許可外フォルダ作成失敗");

    let valid_pdf = report_dir.join("report.pdf");
    let upper_pdf = report_dir.join("SUMMARY.PDF");
    let exe_file = report_dir.join("payload.exe");
    let sibling_pdf = sibling_dir.join("report.pdf");
    let outside_pdf = outside_dir.join("secret.pdf");

    fs::write(&valid_pdf, b"%PDF-1.4\n%%EOF\n").expect("PDF 作成失敗");
    fs::write(&upper_pdf, b"%PDF-1.4\n%%EOF\n").expect("大文字 PDF 作成失敗");
    fs::write(&exe_file, b"MZ").expect("EXE 作成失敗");
    fs::write(&sibling_pdf, b"%PDF-1.4\n%%EOF\n").expect("兄弟 PDF 作成失敗");
    fs::write(&outside_pdf, b"%PDF-1.4\n%%EOF\n").expect("許可外 PDF 作成失敗");

    let allowed_roots = vec![allowed_root.clone()];

    assert!(validate_open_pdf_in_roots(&valid_pdf.to_string_lossy(), &allowed_roots).is_ok());
    assert!(validate_open_pdf_in_roots(&upper_pdf.to_string_lossy(), &allowed_roots).is_ok());
    assert!(validate_open_pdf_in_roots(&report_dir.to_string_lossy(), &allowed_roots).is_err());
    assert!(validate_open_pdf_in_roots(&exe_file.to_string_lossy(), &allowed_roots).is_err());
    assert!(validate_open_pdf_in_roots(&sibling_pdf.to_string_lossy(), &allowed_roots).is_err());
    assert!(validate_open_pdf_in_roots(&outside_pdf.to_string_lossy(), &allowed_roots).is_err());
    assert!(
        validate_open_pdf_in_roots(
            &format!("{}/../../outside/secret.pdf", report_dir.display()),
            &allowed_roots
        )
        .is_err()
    );

    let symlink_pdf = report_dir.join("link.pdf");
    let created_symlink_pdf = try_create_file_symlink(&symlink_pdf, &outside_pdf);
    if created_symlink_pdf {
        assert!(
            validate_open_pdf_in_roots(&symlink_pdf.to_string_lossy(), &allowed_roots).is_err()
        );
        let _ = fs::remove_file(&symlink_pdf);
    }

    let _ = fs::remove_dir_all(&base);
}

#[cfg(windows)]
#[test]
fn to_opener_path_strips_windows_verbatim_prefixes() {
    assert_eq!(
        to_opener_path(Path::new(r"\\?\C:\Users\sample\Documents")),
        PathBuf::from(r"C:\Users\sample\Documents")
    );
    assert_eq!(
        to_opener_path(Path::new(r"\\?\UNC\server\share\reports")),
        PathBuf::from(r"\\server\share\reports")
    );
}
