//! VRChat 写真フォルダの Read-Only 監視・一覧走査・メタデータ除去再エンコードサービス。

use crate::error::ExplorerError;
use crate::models::VrchatPhotoItem;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use chrono::{DateTime, Utc};
use image::ImageFormat;
use image::imageops::FilterType;
use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const LOCK_RETRY_INTERVAL: Duration = Duration::from_millis(100);
const LOCK_TIMEOUT: Duration = Duration::from_secs(5);
const DEDUP_WINDOW: Duration = Duration::from_secs(10);
const MAX_SCAN_DEPTH: usize = 8;
const MAX_SCANNED_FILES: usize = 5_000;
const MAX_CONCURRENT_FILE_WAITERS: usize = 8;
const MAX_PHOTO_READ_BYTES: u64 = 50 * 1024 * 1024;
const PNG_IEND_TAIL: [u8; 8] = [0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82];

/// 書き込み完了待機スレッドの同時稼働数を上限内へ制限するための RAII ガード
struct ActiveWaiterGuard {
    counter: Arc<AtomicUsize>,
}

impl ActiveWaiterGuard {
    fn try_acquire(counter: &Arc<AtomicUsize>, max: usize) -> Option<Self> {
        let mut current = counter.load(Ordering::Acquire);
        loop {
            if current >= max {
                return None;
            }
            match counter.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Some(Self {
                        counter: Arc::clone(counter),
                    });
                }
                Err(observed) => current = observed,
            }
        }
    }
}

impl Drop for ActiveWaiterGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

/// VRChat スクリーンショットフォルダの監視を担うサービス（完全に Read-Only）
pub struct WatcherService {
    _watcher: Option<RecommendedWatcher>,
    monitoring: Arc<AtomicBool>,
}

impl WatcherService {
    /// 停止状態の監視サービスを生成する
    pub fn new() -> Self {
        Self {
            _watcher: None,
            monitoring: Arc::new(AtomicBool::new(false)),
        }
    }

    /// 監視 ON/OFF を切り替える（OFF 時はイベントをすべて無視）
    pub fn set_monitoring(&self, enabled: bool) {
        self.monitoring.store(enabled, Ordering::SeqCst);
    }

    /// 現在監視が有効かどうかを返す
    pub fn is_monitoring(&self) -> bool {
        self.monitoring.load(Ordering::SeqCst)
    }

    /// 指定フォルダの監視を開始し、書き込み完了した新規画像パスをコールバックへ渡す
    ///
    /// VRChat 側の画像ファイルは絶対に移動・削除・書き込みオープンしない。
    pub fn start_watching<F>(
        &mut self,
        watch_dir: &Path,
        on_image_ready: F,
    ) -> Result<(), ExplorerError>
    where
        F: Fn(Result<PathBuf, ExplorerError>) + Send + Sync + 'static,
    {
        let monitoring = Arc::clone(&self.monitoring);
        let callback = Arc::new(on_image_ready);
        let recent_paths: Arc<Mutex<HashMap<PathBuf, Instant>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let active_waiters = Arc::new(AtomicUsize::new(0));

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if !monitoring.load(Ordering::SeqCst) {
                return;
            }

            let Ok(event) = res else { return };
            let is_rename = matches!(event.kind, EventKind::Modify(ModifyKind::Name(_)));
            if !matches!(event.kind, EventKind::Create(_)) && !is_rename {
                return;
            }

            for path in event.paths {
                if !is_supported_image(&path) {
                    continue;
                }
                if is_rename && !path.exists() {
                    continue;
                }

                let Some(waiter_guard) =
                    ActiveWaiterGuard::try_acquire(&active_waiters, MAX_CONCURRENT_FILE_WAITERS)
                else {
                    continue;
                };

                if let Ok(mut guard) = recent_paths.lock() {
                    let now = Instant::now();
                    guard.retain(|_, seen| now.duration_since(*seen) < DEDUP_WINDOW);
                    if guard.contains_key(&path) {
                        continue;
                    }
                    guard.insert(path.clone(), now);
                }

                let cb = Arc::clone(&callback);
                std::thread::spawn(move || {
                    let _guard = waiter_guard;
                    match wait_for_file_ready(&path, LOCK_TIMEOUT) {
                        Ok(()) => cb(Ok(path)),
                        Err(e) => cb(Err(e)),
                    }
                });
            }
        })?;

        watcher.watch(watch_dir, RecursiveMode::Recursive)?;
        self._watcher = Some(watcher);
        Ok(())
    }

    /// フォルダ監視自体を停止する
    pub fn stop_watching(&mut self) {
        self._watcher = None;
    }
}

impl Default for WatcherService {
    fn default() -> Self {
        Self::new()
    }
}

/// フラット保存と月別サブディレクトリ保存の双方を Read-Only 走査し、更新日時降順で一覧を返す
pub fn list_vrchat_photos(
    watch_dir: &Path,
    limit: usize,
) -> Result<Vec<VrchatPhotoItem>, ExplorerError> {
    if !watch_dir.exists() {
        return Ok(Vec::new());
    }
    if !watch_dir.is_dir() {
        return Err(ExplorerError::InvalidConfig(format!(
            "監視対象はディレクトリである必要があります: {}",
            watch_dir.display()
        )));
    }

    let mut entries: Vec<(SystemTime, VrchatPhotoItem)> = Vec::new();
    let mut scanned_files = 0usize;
    collect_photos_recursive(
        watch_dir,
        watch_dir,
        0,
        &mut scanned_files,
        MAX_SCANNED_FILES,
        &mut entries,
    )?;

    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    if limit > 0 && entries.len() > limit {
        entries.truncate(limit);
    }

    Ok(entries.into_iter().map(|(_, item)| item).collect())
}

fn collect_photos_recursive(
    root: &Path,
    dir: &Path,
    depth: usize,
    scanned_files: &mut usize,
    max_scanned_files: usize,
    out: &mut Vec<(SystemTime, VrchatPhotoItem)>,
) -> Result<(), ExplorerError> {
    if depth > MAX_SCAN_DEPTH || *scanned_files >= max_scanned_files {
        return Ok(());
    }

    let read_dir = fs::read_dir(dir)?;
    for entry_res in read_dir {
        if *scanned_files >= max_scanned_files {
            break;
        }
        let Ok(entry) = entry_res else {
            continue;
        };
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_photos_recursive(
                root,
                &path,
                depth + 1,
                scanned_files,
                max_scanned_files,
                out,
            )?;
            continue;
        }
        if !meta.is_file() {
            continue;
        }
        *scanned_files += 1;
        if !is_supported_preview_image(&path) {
            continue;
        }

        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let modified_at: DateTime<Utc> = DateTime::<Utc>::from(modified);
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let relative_path = path
            .strip_prefix(root)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|| file_name.clone());

        out.push((
            modified,
            VrchatPhotoItem {
                path: path.to_string_lossy().to_string(),
                file_name,
                relative_path,
                size_bytes: meta.len(),
                modified_at,
                pose_cached: false,
            },
        ));
    }

    Ok(())
}

/// 許可されたルートディレクトリ配下の画像ファイルであることを正規化パスで検証する
pub fn ensure_allowed_photo_path(
    photo_path: &Path,
    allowed_roots: &[PathBuf],
) -> Result<PathBuf, ExplorerError> {
    if !is_supported_preview_image(photo_path) {
        return Err(ExplorerError::InvalidConfig(format!(
            "サポートされていない画像形式です: {}",
            photo_path.display()
        )));
    }

    let symlink_meta = fs::symlink_metadata(photo_path).map_err(|err| {
        ExplorerError::InvalidConfig(format!(
            "写真ファイルの参照に失敗しました ({}): {err}",
            photo_path.display()
        ))
    })?;
    if symlink_meta.file_type().is_symlink() || !symlink_meta.is_file() {
        return Err(ExplorerError::InvalidConfig(format!(
            "通常ファイルではないため読み取れません: {}",
            photo_path.display()
        )));
    }

    let canonical_target = fs::canonicalize(photo_path)?;
    let is_allowed = allowed_roots.iter().any(|root| {
        fs::canonicalize(root)
            .map(|canonical_root| canonical_target.starts_with(&canonical_root))
            .unwrap_or(false)
    });
    if !is_allowed {
        return Err(ExplorerError::InvalidConfig(
            "指定された写真パスは監視フォルダまたは報告控えフォルダの配下ではありません"
                .to_string(),
        ));
    }

    Ok(canonical_target)
}

/// Read-Only で画像ファイルバイト列を読み込む（サイズ上限・通常ファイル検証付き）
pub fn read_photo_bytes_readonly(path: &Path) -> Result<Vec<u8>, ExplorerError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(ExplorerError::InvalidConfig(format!(
            "通常ファイルではないため読み取れません: {}",
            path.display()
        )));
    }
    if meta.len() == 0 || meta.len() > MAX_PHOTO_READ_BYTES {
        return Err(ExplorerError::InvalidConfig(format!(
            "画像サイズが許容範囲外です ({} bytes): {}",
            meta.len(),
            path.display()
        )));
    }

    let mut file = File::open(path)?;
    let mut buf = Vec::with_capacity(meta.len() as usize);
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

/// 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す
pub fn read_photo_preview_data_url(
    photo_path: &Path,
    allowed_roots: &[PathBuf],
    max_edge: u32,
) -> Result<String, ExplorerError> {
    let canonical = ensure_allowed_photo_path(photo_path, allowed_roots)?;
    let raw = read_photo_bytes_readonly(&canonical)?;
    let decoded = image::load_from_memory(&raw).map_err(|err| {
        ExplorerError::InvalidConfig(format!(
            "プレビュー用画像のデコードに失敗しました ({}): {err}",
            canonical.display()
        ))
    })?;

    let edge = max_edge.clamp(64, 1600);
    let resized = if decoded.width() > edge || decoded.height() > edge {
        decoded.resize(edge, edge, FilterType::Triangle)
    } else {
        decoded
    };

    let mut encoded = Cursor::new(Vec::new());
    resized
        .to_rgb8()
        .write_to(&mut encoded, ImageFormat::Jpeg)
        .map_err(|err| {
            ExplorerError::InvalidConfig(format!("プレビュー画像の生成に失敗しました: {err}"))
        })?;

    let b64 = BASE64_STANDARD.encode(encoded.into_inner());
    Ok(format!("data:image/jpeg;base64,{b64}"))
}

/// 画像バイト列をピクセルへデコードした上で、EXIF / XMP / PNG `tEXt`・`iTXt` 等のメタデータを
/// 一切含まないクリーンな PNG / JPEG / WebP バイト列へ再エンコードする
pub fn reencode_clean_photo_bytes(
    raw: &[u8],
    ext_hint: &str,
) -> Result<(String, Vec<u8>), ExplorerError> {
    let decoded = image::load_from_memory(raw).map_err(|err| {
        ExplorerError::Report(format!(
            "画像のデコード（メタデータ除去処理）に失敗しました: {err}"
        ))
    })?;

    let ext_lower = ext_hint.trim().trim_start_matches('.').to_ascii_lowercase();
    let mut cursor = Cursor::new(Vec::new());

    let out_ext = match ext_lower.as_str() {
        "jpg" | "jpeg" => {
            decoded
                .to_rgb8()
                .write_to(&mut cursor, ImageFormat::Jpeg)
                .map_err(|err| {
                    ExplorerError::Report(format!(
                        "クリーン JPEG 再エンコードに失敗しました: {err}"
                    ))
                })?;
            ext_lower
        }
        "webp" => {
            decoded
                .to_rgba8()
                .write_to(&mut cursor, ImageFormat::WebP)
                .map_err(|err| {
                    ExplorerError::Report(format!(
                        "クリーン WebP 再エンコードに失敗しました: {err}"
                    ))
                })?;
            "webp".to_string()
        }
        _ => {
            decoded
                .write_to(&mut cursor, ImageFormat::Png)
                .map_err(|err| {
                    ExplorerError::Report(format!("クリーン PNG 再エンコードに失敗しました: {err}"))
                })?;
            "png".to_string()
        }
    };

    Ok((out_ext, cursor.into_inner()))
}

fn wait_for_file_ready(path: &Path, timeout: Duration) -> Result<(), ExplorerError> {
    let deadline = Instant::now() + timeout;
    let mut last_size: Option<u64> = None;

    while Instant::now() < deadline {
        if let Some(current_size) = probe_ready_file_size(path) {
            if current_size > 0 && last_size == Some(current_size) {
                return Ok(());
            }
            last_size = Some(current_size);
        }
        std::thread::sleep(LOCK_RETRY_INTERVAL);
    }

    Err(ExplorerError::FileLockTimeout(path.to_path_buf()))
}

fn probe_ready_file_size(path: &Path) -> Option<u64> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    if is_png_path(path) && !has_png_iend(&mut file, size) {
        return None;
    }
    if is_jpeg_path(path) && !has_jpeg_eoi(&mut file, size) {
        return None;
    }
    if is_webp_path(path) && !has_valid_webp_riff(&mut file, size) {
        return None;
    }
    Some(size)
}

fn is_png_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
}

fn is_jpeg_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg"))
}

fn is_webp_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("webp"))
}

fn has_png_iend(file: &mut File, size: u64) -> bool {
    if size < 16 {
        return false;
    }
    if file.seek(SeekFrom::End(-8)).is_err() {
        return false;
    }
    let mut tail = [0u8; 8];
    if file.read_exact(&mut tail).is_err() {
        return false;
    }
    tail == PNG_IEND_TAIL
}

fn has_jpeg_eoi(file: &mut File, size: u64) -> bool {
    if size < 4 {
        return false;
    }
    if file.seek(SeekFrom::Start(0)).is_err() {
        return false;
    }
    let mut head = [0u8; 2];
    if file.read_exact(&mut head).is_err() || head != [0xFF, 0xD8] {
        return false;
    }
    if file.seek(SeekFrom::End(-2)).is_err() {
        return false;
    }
    let mut tail = [0u8; 2];
    if file.read_exact(&mut tail).is_err() {
        return false;
    }
    tail == [0xFF, 0xD9]
}

fn has_valid_webp_riff(file: &mut File, size: u64) -> bool {
    if size < 12 {
        return false;
    }
    if file.seek(SeekFrom::Start(0)).is_err() {
        return false;
    }
    let mut head = [0u8; 12];
    if file.read_exact(&mut head).is_err() {
        return false;
    }
    if &head[0..4] != b"RIFF" || &head[8..12] != b"WEBP" {
        return false;
    }
    let riff_size = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
    u64::from(riff_size).saturating_add(8) <= size
}

fn is_supported_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "jxl")
    )
}

fn is_supported_preview_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp")
    )
}

#[cfg(test)]
#[path = "watcher_tests.rs"]
mod tests;
