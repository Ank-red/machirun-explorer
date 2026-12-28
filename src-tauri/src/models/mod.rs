//! フロントエンド連携用 DTO およびドメインデータモデル定義（`camelCase` JSON 契約）。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub use toolkit_machirun::{OscBindMode, OscConfig, OscRelayRole, OscRuntimeInfo, Pose};

/// シャッター検知時点でバックエンドのメモリ内にキャッシュする写真座標エントリ
#[derive(Debug, Clone)]
pub struct CachedPhotoPose {
    /// 検知時の OSC 座標（未受信時は `None`）
    pub pose: Option<Pose>,
}

/// `VRChat` 写真フォルダから検出・一覧取得した画像メタ情報（座標なし・Read-Only）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VrchatPhotoItem {
    /// 画像ファイルの絶対パス
    pub path: String,
    /// 画像ファイル名
    pub file_name: String,
    /// 写真ルートからの相対パス
    pub relative_path: String,
    /// ファイルサイズ（バイト）
    pub size_bytes: u64,
    /// 最終更新日時（UTC）
    pub modified_at: DateTime<Utc>,
    /// シャッター検知時の座標がメモリ上にあるかどうか
    pub pose_cached: bool,
}

/// シャッター検知時にフロントエンドへ通知するイベント（生座標は含めない）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoDetectedEvent {
    /// 検出された写真の絶対パス
    pub path: String,
    /// 検出された写真ファイル名
    pub file_name: String,
    /// 有効な OSC 座標をキャッシュできたか
    pub pose_cached: bool,
    /// キャッシュ内の有効座標保持写真件数
    pub cached_photo_count: usize,
    /// 検知日時（UTC）
    pub detected_at: DateTime<Utc>,
}

/// 汎用公文書 PDF テンプレート設定（組織名・宛先・文書表題・受付印ラベル・フッター名）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportTemplateSettings {
    /// 発行・所属組織名（空欄時は PDF ヘッダー／フッターから省略）
    pub organization_name: String,
    /// 宛先名・役職（例: "関係各位" / "管理者 殿"）
    pub recipient_title: String,
    /// 文書表題（既定: "現地調査報告書"）
    pub document_title: String,
    /// 受付印スタンプ上段ラベル（既定: "受付"、上下とも空欄時はスタンプ非描画）
    pub stamp_top: String,
    /// 受付印スタンプ下段ラベル（既定: "済"）
    pub stamp_bottom: String,
    /// フッターに表示する生成ツール表記（既定: "Machirun Explorer"）
    pub footer_name: String,
}

impl Default for ReportTemplateSettings {
    fn default() -> Self {
        Self {
            organization_name: String::new(),
            recipient_title: String::new(),
            document_title: "現地調査報告書".to_string(),
            stamp_top: "受付".to_string(),
            stamp_bottom: "済".to_string(),
            footer_name: "Machirun Explorer".to_string(),
        }
    }
}

impl ReportTemplateSettings {
    /// 各テンプレート項目から制御文字を除去し、表示上限文字数へ安全に丸める
    pub fn sanitized(&self) -> Self {
        let clean = |raw: &str, max_chars: usize| -> String {
            raw.chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .trim()
                .chars()
                .take(max_chars)
                .collect()
        };
        let document_title = clean(&self.document_title, 40);
        let footer_name = clean(&self.footer_name, 48);
        Self {
            organization_name: clean(&self.organization_name, 64),
            recipient_title: clean(&self.recipient_title, 64),
            document_title: if document_title.is_empty() {
                "現地調査報告書".to_string()
            } else {
                document_title
            },
            stamp_top: clean(&self.stamp_top, 6),
            stamp_bottom: clean(&self.stamp_bottom, 6),
            footer_name: if footer_name.is_empty() {
                "Machirun Explorer".to_string()
            } else {
                footer_name
            },
        }
    }
}

/// 報告書メタデータの共通コア項目（座標は一切含めない）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportCoreFields {
    /// 文書番号（任意）
    #[serde(default)]
    pub document_number: String,
    /// 報告日（`YYYY-MM-DD`）
    #[serde(default)]
    pub report_date: String,
    /// 調査件名（必須）
    pub title: String,
    /// 報告者名（任意）
    pub reporter: String,
    /// 対象地区・区分（任意）
    pub area: String,
    /// 調査報告内容・所見（任意）
    pub summary: String,
}

/// 報告書作成コマンドの入力ペイロード（座標非含有）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReportInput {
    /// 報告書控えの保存先親ディレクトリ
    pub reports_base_dir: String,
    /// 報告書メタデータコア項目
    #[serde(flatten)]
    pub core: ReportCoreFields,
    /// 公文書テンプレート設定
    #[serde(default)]
    pub template: ReportTemplateSettings,
    /// 選択された `VRChat` 写真ファイルの絶対パス（未添付時は `None`）
    pub selected_photo_path: Option<String>,
    /// 控えフォルダへメタデータ除去済み写真ファイルを複製するか
    pub copy_photo_locally: bool,
}

/// ローカル控え JSON（`report_record.json`）へ保存する座標非含有レコード
///
/// **厳守**: 本構造体に `x`, `y`, `z`, `rx`, `ry`, `rz`, `world_id` などの座標系情報は一切定義しない。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRecord {
    /// 報告書ディレクトリ ID（`YYYYMMDD_HHMMSS_<件名>`）
    pub id: String,
    /// 報告書メタデータコア項目
    #[serde(flatten)]
    pub core: ReportCoreFields,
    /// 生成時の組織名スナップショット
    #[serde(default)]
    pub organization_name: String,
    /// 生成時の宛先名スナップショット
    #[serde(default)]
    pub recipient_title: String,
    /// 生成時の文書表題スナップショット
    #[serde(default)]
    pub document_title: String,
    /// 参照した元写真ファイル名（フルパス・座標なし）
    pub source_photo_name: Option<String>,
    /// 控えフォルダへ保存したメタデータ除去済み写真ファイル名
    pub copied_photo_file: Option<String>,
    /// `"cached"` または `"not_found"` の状態文字列のみ（数値座標は保存しない）
    pub pose_status: String,
    /// 作成日時（UTC）
    pub created_at: DateTime<Utc>,
}

/// ローカル報告書一覧で返すサマリー情報（座標情報なし）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRecordSummary {
    /// 報告書ディレクトリ ID
    pub id: String,
    /// 報告書控えフォルダの絶対パス
    pub root_dir: PathBuf,
    /// 生成済み PDF ファイルの絶対パス
    pub pdf_path: PathBuf,
    /// PDF ファイルが実在するかどうか
    pub has_pdf: bool,
    /// 報告書メタデータコア項目
    #[serde(flatten)]
    pub core: ReportCoreFields,
    /// 生成時の組織名スナップショット
    #[serde(default)]
    pub organization_name: String,
    /// 生成時の宛先名スナップショット
    #[serde(default)]
    pub recipient_title: String,
    /// 生成時の文書表題スナップショット
    #[serde(default)]
    pub document_title: String,
    /// 参照した元写真ファイル名
    pub source_photo_name: Option<String>,
    /// 控えフォルダへ保存したメタデータ除去済み写真ファイル名
    pub copied_photo_file: Option<String>,
    /// `"cached"` または `"not_found"`
    pub pose_status: String,
    /// 控えフォルダ内合計バイトサイズ
    pub total_bytes: u64,
    /// 作成日時（UTC）
    pub created_at: DateTime<Utc>,
}

/// 「報告書作成」コマンド実行結果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReportResult {
    /// 保存されたローカル報告書サマリー
    pub record: ReportRecordSummary,
    /// 生成された PDF の総ページ数
    pub page_count: usize,
}

/// OS 標準の既定フォルダパス情報
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultPaths {
    /// 報告書控え保存先ルートディレクトリ
    pub reports_base_dir: PathBuf,
    /// `VRChat` スクリーンショット監視先ディレクトリ
    pub watch_dir: PathBuf,
}

/// フロントエンドへ返す OSC 受信サービスの稼働ステータス
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OscStatus {
    /// UDP 受信ループが稼働中かどうか
    pub is_listening: bool,
    /// 実効または設定済みのポート割当方式（`auto` / `manual`）
    pub mode: OscBindMode,
    /// バインド対象ホスト
    pub host: String,
    /// 固定設定の受信ポート番号
    pub recv_port: u16,
    /// 実際にバインド中のローカル UDP ポート番号（稼働中のみ）
    pub bound_port: Option<u16>,
    /// 共有受信上の現在役割（`stopped` / `oscquery` / `leader` / `follower` / `conflict`）
    pub relay_role: OscRelayRole,
    /// 直近で受信した座標・姿勢（インメモリのみ）
    pub latest_pose: Option<Pose>,
    /// 最終受信日時（UTC）
    pub last_received_at: Option<DateTime<Utc>>,
}

/// OSC 座標受信時にフロントエンドへ通知するイベントペイロード
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OscPoseEvent {
    /// 受信した座標・姿勢
    pub pose: Pose,
    /// 受信日時（UTC）
    pub received_at: DateTime<Utc>,
}

/// 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurveyStatus {
    /// 調査中モードが ON かどうか
    pub survey_mode: bool,
    /// `VRChat` 写真フォルダ監視が稼働中かどうか
    pub is_monitoring: bool,
    /// 現在監視対象のディレクトリパス
    pub watch_dir: Option<PathBuf>,
    /// バックエンドメモリに保持中の有効な写真座標キャッシュ件数
    pub cached_photo_count: usize,
    /// OSC 受信サービスの現在状態
    pub osc: OscStatus,
}

/// 調査中モード切替コマンドの実行結果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurveyModeResult {
    /// 切替後の最新ステータス
    pub status: SurveyStatus,
    /// 監視フォルダ未存在などの非致命警告メッセージ
    pub warning: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_settings_sanitizes_control_chars_and_falls_back_for_required_labels() {
        let raw = ReportTemplateSettings {
            organization_name: "  サンプル\n調査団  ".to_string(),
            recipient_title: "管理者\t殿".to_string(),
            document_title: "   ".to_string(),
            stamp_top: "確認完了テスト上限超".to_string(),
            stamp_bottom: String::new(),
            footer_name: " ".to_string(),
        };
        let sanitized = raw.sanitized();
        assert_eq!(sanitized.organization_name, "サンプル調査団");
        assert_eq!(sanitized.recipient_title, "管理者殿");
        assert_eq!(sanitized.document_title, "現地調査報告書");
        assert_eq!(sanitized.stamp_top.chars().count(), 6);
        assert_eq!(sanitized.stamp_bottom, "");
        assert_eq!(sanitized.footer_name, "Machirun Explorer");
    }
}
