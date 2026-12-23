//! ローカル報告書控え保存・一覧取得・パス安全検証サービス。
//!
//! 厳守事項:
//! - VRChat 写真フォルダからファイルを絶対移動・削除・書き込みオープンしない。
//! - 保存する `report_record.json`・`report.pdf`・控え写真には
//!   内部座標 (`x, y, z, rx, ry, rz`) および `world_id` を一切含めない。

use crate::error::ExplorerError;
use crate::models::{ReportCoreFields, ReportRecord, ReportRecordSummary, ReportTemplateSettings};
use crate::services::watcher::{read_photo_bytes_readonly, reencode_clean_photo_bytes};
use chrono::{Local, Utc};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// ローカル控え JSON ファイル名（座標非含有）
pub const REPORT_RECORD_FILE: &str = "report_record.json";

/// オフライン公文書 PDF ファイル名（座標非含有）
pub const REPORT_PDF_FILE: &str = "report.pdf";

/// `report_record.json` に記録する座標キャッシュ状態文字列（数値は一切保存しない）
pub const POSE_STATUS_CACHED: &str = "cached";
/// 座標未取得時の状態文字列
pub const POSE_STATUS_NOT_FOUND: &str = "not_found";

/// ローカル控え保存パラメータ（座標情報を含めない）
pub struct LocalReportArchiveParams<'a> {
    /// 報告書控えの保存先ベースディレクトリ
    pub reports_base_dir: &'a Path,
    /// サニタイズ済みテンプレート設定
    pub template: &'a ReportTemplateSettings,
    /// 文書番号
    pub document_number: &'a str,
    /// 報告日
    pub report_date: &'a str,
    /// 調査件名
    pub title: &'a str,
    /// 報告者名
    pub reporter: &'a str,
    /// 対象地区・区分
    pub area: &'a str,
    /// 調査所見
    pub summary: &'a str,
    /// 生成済み PDF バイト列
    pub pdf_bytes: &'a [u8],
    /// 添付元の写真パス（Read-Only 参照）
    pub source_photo_path: Option<&'a Path>,
    /// メタデータ除去済み写真コピーを保存するかどうか
    pub copy_photo_locally: bool,
    /// シャッター検知時の座標キャッシュが存在したかどうか
    pub pose_cached: bool,
}

/// 生成済み PDF と座標非含有の控え JSON（任意でメタ除去済み写真）を新規フォルダへ保存する
pub fn create_local_report_archive(
    params: &LocalReportArchiveParams<'_>,
) -> Result<ReportRecordSummary, ExplorerError> {
    fs::create_dir_all(params.reports_base_dir)?;

    let safe_title = sanitize_name(params.title);
    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let (id, root_dir) =
        allocate_unique_report_dir(params.reports_base_dir, &timestamp, &safe_title)?;
    fs::create_dir_all(&root_dir)?;

    let pdf_path = root_dir.join(REPORT_PDF_FILE);
    fs::write(&pdf_path, params.pdf_bytes)?;

    let source_photo_name = params
        .source_photo_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .map(ToString::to_string);

    let copied_photo_file = if params.copy_photo_locally {
        if let Some(src_path) = params.source_photo_path {
            let ext_hint = src_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .filter(|s| matches!(s.as_str(), "png" | "jpg" | "jpeg" | "webp"))
                .unwrap_or_else(|| "png".to_string());
            let raw_bytes = read_photo_bytes_readonly(src_path)?;
            let (clean_ext, clean_bytes) = reencode_clean_photo_bytes(&raw_bytes, &ext_hint)?;
            let dst_name = format!("photo.{clean_ext}");
            let dst_path = root_dir.join(&dst_name);
            fs::write(&dst_path, clean_bytes)?;
            Some(dst_name)
        } else {
            None
        }
    } else {
        None
    };

    let created_at = Utc::now();
    let record = ReportRecord {
        id,
        core: ReportCoreFields {
            document_number: params.document_number.trim().to_string(),
            report_date: params.report_date.trim().to_string(),
            title: params.title.trim().to_string(),
            reporter: params.reporter.trim().to_string(),
            area: params.area.trim().to_string(),
            summary: params.summary.trim().to_string(),
        },
        organization_name: params.template.organization_name.clone(),
        recipient_title: params.template.recipient_title.clone(),
        document_title: params.template.document_title.clone(),
        source_photo_name,
        copied_photo_file,
        pose_status: if params.pose_cached {
            POSE_STATUS_CACHED.to_string()
        } else {
            POSE_STATUS_NOT_FOUND.to_string()
        },
        created_at,
    };

    let record_path = root_dir.join(REPORT_RECORD_FILE);
    let json = serde_json::to_vec_pretty(&record)?;
    fs::write(&record_path, json)?;

    summarize_report_dir(&root_dir, record)
}

/// 報告控えフォルダから `report_record.json` を読み込む
pub fn read_report_record(report_dir: &Path) -> Result<ReportRecord, ExplorerError> {
    let path = report_dir.join(REPORT_RECORD_FILE);
    let raw = fs::read_to_string(&path)?;
    Ok(serde_json::from_str::<ReportRecord>(&raw)?)
}

/// 指定ベースディレクトリ配下の全ローカル報告書控えを新しい順で一覧取得する
pub fn list_report_records(base_dir: &Path) -> Result<Vec<ReportRecordSummary>, ExplorerError> {
    if !base_dir.exists() {
        return Ok(Vec::new());
    }

    let mut summaries = Vec::new();
    for entry in fs::read_dir(base_dir)? {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Ok(record) = read_report_record(&path) else {
            continue;
        };
        if let Ok(summary) = summarize_report_dir(&path, record) {
            summaries.push(summary);
        }
    }

    summaries.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.id.cmp(&a.id))
    });
    Ok(summaries)
}

/// OS 既定アプリで開く対象パスの許可種別
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenTargetKind {
    /// 非シンボリックリンクの実ディレクトリのみ許可
    Directory,
    /// 非シンボリックリンクの実 PDF ファイル（`.pdf`）のみ許可
    PdfFile,
}

/// 指定した許可ベースディレクトリ配下にある非シンボリックリンク実ディレクトリかを厳格検証する
pub fn validate_open_directory_in_roots(
    raw_path: &str,
    allowed_roots: &[PathBuf],
) -> Result<PathBuf, ExplorerError> {
    validate_target_path_in_roots(raw_path, allowed_roots, OpenTargetKind::Directory)
}

/// 指定した許可ベースディレクトリ配下にある非シンボリックリンク実 PDF ファイルかを厳格検証する
pub fn validate_open_pdf_in_roots(
    raw_path: &str,
    allowed_roots: &[PathBuf],
) -> Result<PathBuf, ExplorerError> {
    validate_target_path_in_roots(raw_path, allowed_roots, OpenTargetKind::PdfFile)
}

/// OS 既定アプリ (`opener`) へ渡すためのパス形式へ変換する
///
/// Windows では `fs::canonicalize` が付与する Verbatim プレフィックスを除去して Shell 互換性を確保する。
pub fn to_opener_path(canonical_path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw = canonical_path.to_string_lossy();
        if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = raw.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    canonical_path.to_path_buf()
}

/// パスがシンボリックリンクまたは Windows リパースポイント（ジャンクション等）か判定する
pub(crate) fn is_symlink_or_reparse_point(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

/// 入力文字列・メタデータ・許可ベース境界・祖先経路のシンボリックリンクを総合検証する
fn validate_target_path_in_roots(
    raw_path: &str,
    allowed_roots: &[PathBuf],
    kind: OpenTargetKind,
) -> Result<PathBuf, ExplorerError> {
    if raw_path.chars().any(char::is_control) {
        return Err(ExplorerError::InvalidConfig(
            "制御文字を含むパスは開けません".to_string(),
        ));
    }
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(ExplorerError::InvalidConfig(
            "開くパスが指定されていません".to_string(),
        ));
    }

    let target = PathBuf::from(trimmed);
    #[cfg(windows)]
    if has_disallowed_windows_prefix(&target) {
        return Err(ExplorerError::InvalidConfig(
            "デバイスパスまたは不正な形式のパスは開けません".to_string(),
        ));
    }
    if !target.is_absolute() {
        return Err(ExplorerError::InvalidConfig(
            "相対パスは開けません（絶対パスを指定してください）".to_string(),
        ));
    }
    if target
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(ExplorerError::InvalidConfig(
            "上位ディレクトリ参照 (..) を含むパスは開けません".to_string(),
        ));
    }

    let meta = fs::symlink_metadata(&target).map_err(|_| {
        ExplorerError::InvalidConfig(format!(
            "指定された対象が見つかりません: {}",
            target.display()
        ))
    })?;

    if is_symlink_or_reparse_point(&meta) {
        return Err(ExplorerError::InvalidConfig(format!(
            "シンボリックリンクまたはリパースポイントは開けません: {}",
            target.display()
        )));
    }

    match kind {
        OpenTargetKind::Directory => {
            if !meta.is_dir() {
                return Err(ExplorerError::InvalidConfig(format!(
                    "開ける対象は実在するディレクトリのみです: {}",
                    target.display()
                )));
            }
        }
        OpenTargetKind::PdfFile => {
            let is_pdf = target
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
            if !meta.is_file() || !is_pdf {
                return Err(ExplorerError::InvalidConfig(format!(
                    "開けるファイルは実在する PDF (.pdf) のみです: {}",
                    target.display()
                )));
            }
        }
    }

    let canonical_target = fs::canonicalize(&target).map_err(|_| {
        ExplorerError::InvalidConfig(format!(
            "対象パスの正規化に失敗しました: {}",
            target.display()
        ))
    })?;

    let is_allowed = allowed_roots.iter().any(|root| {
        if !root.is_absolute() {
            return false;
        }
        let Ok(root_meta) = fs::symlink_metadata(root) else {
            return false;
        };
        if is_symlink_or_reparse_point(&root_meta) || !root_meta.is_dir() {
            return false;
        }
        let Ok(canonical_root) = fs::canonicalize(root) else {
            return false;
        };
        if !canonical_target.starts_with(&canonical_root) {
            return false;
        }
        has_no_symlink_components_under_root(root, &target)
            || has_no_symlink_components_under_root(&canonical_root, &target)
    });

    if !is_allowed {
        return Err(ExplorerError::InvalidConfig(
            "許可されたディレクトリ配下ではないか、経路にシンボリックリンクが含まれています"
                .to_string(),
        ));
    }

    Ok(canonical_target)
}

#[cfg(windows)]
fn has_disallowed_windows_prefix(path: &Path) -> bool {
    use std::path::Prefix;
    for comp in path.components() {
        if let Component::Prefix(prefix) = comp {
            return matches!(prefix.kind(), Prefix::DeviceNS(_) | Prefix::Verbatim(_));
        }
        if let Component::Normal(part) = comp
            && part.to_string_lossy().contains(':')
        {
            return true;
        }
    }
    false
}

fn has_no_symlink_components_under_root(root: &Path, target: &Path) -> bool {
    let Some(relative) = strip_prefix_compat(target, root) else {
        return false;
    };
    let mut current = root.to_path_buf();
    for comp in relative.components() {
        match comp {
            Component::CurDir => continue,
            Component::Normal(part) => {
                current.push(part);
                let Ok(meta) = fs::symlink_metadata(&current) else {
                    return false;
                };
                if is_symlink_or_reparse_point(&meta) {
                    return false;
                }
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

fn strip_prefix_compat(target: &Path, root: &Path) -> Option<PathBuf> {
    let mut target_iter = target.components().peekable();
    let mut root_iter = root.components();

    for root_comp in root_iter.by_ref() {
        if matches!(root_comp, Component::CurDir) {
            continue;
        }
        while matches!(target_iter.peek(), Some(Component::CurDir)) {
            target_iter.next();
        }
        let target_comp = target_iter.next()?;
        if !components_equal_compat(&target_comp, &root_comp) {
            return None;
        }
    }

    let mut relative = PathBuf::new();
    for comp in target_iter {
        if matches!(comp, Component::CurDir) {
            continue;
        }
        relative.push(comp.as_os_str());
    }
    Some(relative)
}

fn components_equal_compat(a: &Component<'_>, b: &Component<'_>) -> bool {
    #[cfg(windows)]
    {
        use std::path::Prefix;
        match (a, b) {
            (Component::Prefix(pa), Component::Prefix(pb)) => match (pa.kind(), pb.kind()) {
                (Prefix::Disk(da), Prefix::Disk(db)) => da.eq_ignore_ascii_case(&db),
                (Prefix::VerbatimDisk(da), Prefix::VerbatimDisk(db)) => {
                    da.eq_ignore_ascii_case(&db)
                }
                _ => pa
                    .as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&pb.as_os_str().to_string_lossy()),
            },
            (Component::Normal(na), Component::Normal(nb)) => na
                .to_string_lossy()
                .eq_ignore_ascii_case(&nb.to_string_lossy()),
            _ => a == b,
        }
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

/// フォルダ名・ファイル名に使用できない文字とパストラバーサル要素を除去する
pub fn sanitize_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return "report".to_string();
    }

    let replaced: String = trimmed
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();

    let safe = replaced.trim_matches(|c| c == '.' || c == ' ').to_string();
    if safe.is_empty() {
        "report".to_string()
    } else {
        safe.chars().take(64).collect()
    }
}

fn allocate_unique_report_dir(
    base_dir: &Path,
    timestamp: &str,
    safe_title: &str,
) -> Result<(String, PathBuf), ExplorerError> {
    let base_id = format!("{timestamp}_{safe_title}");
    let first = base_dir.join(&base_id);
    if !first.exists() {
        return Ok((base_id, first));
    }
    for n in 2..=999u32 {
        let candidate_id = format!("{base_id}_{n}");
        let candidate_dir = base_dir.join(&candidate_id);
        if !candidate_dir.exists() {
            return Ok((candidate_id, candidate_dir));
        }
    }
    Err(ExplorerError::Report(
        "報告書フォルダの一意名確保に失敗しました".to_string(),
    ))
}

fn summarize_report_dir(
    root_dir: &Path,
    record: ReportRecord,
) -> Result<ReportRecordSummary, ExplorerError> {
    let pdf_path = root_dir.join(REPORT_PDF_FILE);
    let has_pdf = pdf_path.is_file();
    let total_bytes = compute_dir_size(root_dir)?;

    Ok(ReportRecordSummary {
        id: record.id,
        root_dir: root_dir.to_path_buf(),
        pdf_path,
        has_pdf,
        core: record.core,
        organization_name: record.organization_name,
        recipient_title: record.recipient_title,
        document_title: record.document_title,
        source_photo_name: record.source_photo_name,
        copied_photo_file: record.copied_photo_file,
        pose_status: record.pose_status,
        total_bytes,
        created_at: record.created_at,
    })
}

fn compute_dir_size(dir: &Path) -> Result<u64, ExplorerError> {
    let mut total = 0u64;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let meta = fs::symlink_metadata(entry.path())?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_file() {
            total = total.saturating_add(meta.len());
        }
    }
    Ok(total)
}

#[cfg(test)]
#[path = "report_store_tests.rs"]
mod tests;
