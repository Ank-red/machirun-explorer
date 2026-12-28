//! `VRChat` 写真フォルダ監視・メタデータ除去再エンコードサービスの単体テスト。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use image::{ImageBuffer, Rgb};

#[test]
fn detects_png_iend_tail_accurately() {
    let dir = std::env::temp_dir().join(format!("explorer_watcher_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("一時テストディレクトリの作成に失敗");

    let valid_path = dir.join("complete.png");
    let mut valid_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
    valid_bytes.extend_from_slice(&PNG_IEND_TAIL);
    fs::write(&valid_path, &valid_bytes).expect("テスト PNG 書き込み失敗");

    let mut valid_file = File::open(&valid_path).expect("テスト PNG オープン失敗");
    assert!(is_png_path(&valid_path));
    assert!(has_png_iend(&mut valid_file, valid_bytes.len() as u64));

    let truncated_path = dir.join("incomplete.png");
    fs::write(&truncated_path, &valid_bytes[..valid_bytes.len() - 2])
        .expect("途中切れ PNG 書き込み失敗");
    let mut truncated_file = File::open(&truncated_path).expect("途中切れ PNG オープン失敗");
    assert!(!has_png_iend(
        &mut truncated_file,
        (valid_bytes.len() - 2) as u64
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lists_flat_and_nested_vrchat_photos_readonly_and_generates_preview() {
    let dir =
        std::env::temp_dir().join(format!("explorer_watcher_list_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let subdir = dir.join("2026-12");
    fs::create_dir_all(&subdir).expect("一時テストサブディレクトリ作成失敗");

    let img = ImageBuffer::from_pixel(32, 24, Rgb([20u8, 100u8, 180u8]));
    let flat_path = dir.join("flat_shot.png");
    let nested_path = subdir.join("nested_shot.png");
    img.save(&flat_path).expect("フラット PNG 保存失敗");
    std::thread::sleep(Duration::from_millis(20));
    img.save(&nested_path)
        .expect("サブディレクトリ PNG 保存失敗");

    let flat_before = fs::read(&flat_path).expect("フラット PNG 読込失敗");
    let photos = list_vrchat_photos(&dir, 50).expect("写真一覧取得失敗");
    assert_eq!(photos.len(), 2);

    let data_url = read_photo_preview_data_url(&nested_path, std::slice::from_ref(&dir), 160)
        .expect("プレビュー生成失敗");
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    assert_eq!(fs::read(&flat_path).expect("再読込"), flat_before);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reencode_clean_photo_bytes_strips_png_text_metadata_and_supports_jpeg_webp() {
    let img = ImageBuffer::from_pixel(16, 12, Rgb([45u8, 130u8, 200u8]));
    let mut base_png = Cursor::new(Vec::new());
    img.write_to(&mut base_png, ImageFormat::Png)
        .expect("基準 PNG 生成失敗");
    let base_png = base_png.into_inner();

    let payload = b"Comment\0wrld_secret X=412.789 Y=-19.456";
    let mut crc = flate2::Crc::new();
    crc.update(b"tEXt");
    crc.update(payload);
    let mut tainted = Vec::with_capacity(base_png.len() + payload.len() + 12);
    tainted.extend_from_slice(&base_png[..base_png.len() - 12]);
    tainted.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    tainted.extend_from_slice(b"tEXt");
    tainted.extend_from_slice(payload);
    tainted.extend_from_slice(&crc.sum().to_be_bytes());
    tainted.extend_from_slice(&base_png[base_png.len() - 12..]);

    let (png_ext, clean_png) =
        reencode_clean_photo_bytes(&tainted, "png").expect("PNG 再エンコード失敗");
    assert_eq!(png_ext, "png");
    assert!(
        !clean_png
            .windows(b"wrld_secret".len())
            .any(|w| w == b"wrld_secret")
    );
    assert!(!clean_png.windows(b"tEXt".len()).any(|w| w == b"tEXt"));

    let (jpg_ext, clean_jpg) =
        reencode_clean_photo_bytes(&tainted, "jpg").expect("JPEG 再エンコード失敗");
    assert_eq!(jpg_ext, "jpg");
    assert!(clean_jpg.starts_with(&[0xFF, 0xD8]));

    let (webp_ext, clean_webp) =
        reencode_clean_photo_bytes(&tainted, "webp").expect("WebP 再エンコード失敗");
    assert_eq!(webp_ext, "webp");
    assert!(clean_webp.starts_with(b"RIFF"));
}
