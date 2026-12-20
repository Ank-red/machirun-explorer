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

/// OS 既定アプリで開く対象パスを検証する（シンボリックリンク・`..`・任意実行ファイル起動を拒否）
pub fn validate_open_target(raw_path: &str) -> Result<PathBuf, ExplorerError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(ExplorerError::InvalidConfig(
            "開くパスが指定されていません".to_string(),
        ));
    }

    let target = PathBuf::from(trimmed);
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
            "指定されたフォルダまたは PDF が見つかりません: {}",
            target.display()
        ))
    })?;

    if meta.file_type().is_symlink() {
        return Err(ExplorerError::InvalidConfig(format!(
            "シンボリックリンクは開けません: {}",
            target.display()
        )));
    }

    if meta.is_dir() {
        return Ok(target);
    }

    if meta.is_file() {
        let is_pdf = target
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        if is_pdf {
            return Ok(target);
        }
        return Err(ExplorerError::InvalidConfig(format!(
            "開けるファイルは実在する PDF (.pdf) またはディレクトリのみです: {}",
            target.display()
        )));
    }

    Err(ExplorerError::InvalidConfig(format!(
        "開けないファイル種別です: {}",
        target.display()
    )))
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
