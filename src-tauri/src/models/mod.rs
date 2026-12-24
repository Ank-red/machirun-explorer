//! フロントエンド連携用 DTO およびドメインデータモデル定義（`camelCase` JSON 契約）。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// カメラの空間座標・姿勢（VRChat OSC Read-Only 生値・インメモリ保持のみ）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pose {
    /// ワールド X 座標
    pub x: f32,
    /// ワールド Y 座標
    pub y: f32,
    /// ワールド Z 座標
    pub z: f32,
    /// X 軸回転角（度）
    pub rx: f32,
    /// Y 軸回転角（度）
    pub ry: f32,
    /// Z 軸回転角（度）
    pub rz: f32,
}

/// シャッター検知時点でバックエンドのメモリ内にキャッシュする写真座標エントリ
#[derive(Debug, Clone)]
pub struct CachedPhotoPose {
    /// 検知時の OSC 座標（未受信時は `None`）
    pub pose: Option<Pose>,
}

/// VRChat 写真フォルダから検出・一覧取得した画像メタ情報（座標なし・Read-Only）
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
    /// 選択された VRChat 写真ファイルの絶対パス（未添付時は `None`）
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
    /// VRChat スクリーンショット監視先ディレクトリ
    pub watch_dir: PathBuf,
}

/// OSC 受信の接続設定（ループバック限定・Read-Only）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OscConfig {
    /// バインド先ループバックホスト（`127.0.0.1` または `::1`）
    pub host: String,
    /// VRChat からの OSC 受信 UDP ポート（既定: `9001`）
    pub recv_port: u16,
}

impl Default for OscConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            recv_port: 9001,
        }
    }
}

/// ローカルループバック OSC 共有リレー上の稼働役割
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OscRelayRole {
    /// 受信停止中
    #[default]
    Stopped,
    /// UDP ポートを排他バインドして直接受信・他アプリへ転送中
    Leader,
    /// 既存リーダーからループバック経由で共有受信中
    Follower,
    /// 外部の非 Machirun アプリにポートを占有され開始できなかった状態
    Conflict,
}

/// フロントエンドへ返す OSC 受信サービスの稼働ステータス
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OscStatus {
    /// UDP 受信ループが稼働中かどうか
    pub is_listening: bool,
    /// バインド対象ホスト
    pub host: String,
    /// 受信ポート番号
    pub recv_port: u16,
    /// 共有リレー上の現在役割（`stopped` / `leader` / `follower` / `conflict`）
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
    /// VRChat 写真フォルダ監視が稼働中かどうか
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

/// マウント位置・角度の微調整オフセット（`toolkit_vr::CustomOffset` 対応 DTO）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VrCustomOffset {
    /// パネルローカル X オフセット [m]
    pub x_m: f32,
    /// パネルローカル Y オフセット [m]
    pub y_m: f32,
    /// パネルローカル Z オフセット [m]
    pub z_m: f32,
    /// X 軸回転 [deg]
    pub pitch_deg: f32,
    /// Y 軸回転 [deg]
    pub yaw_deg: f32,
    /// Z 軸回転 [deg]
    pub roll_deg: f32,
}

/// 腕時計チラ見ジェスチャー判定パラメータ
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VrWatchGestureConfig {
    /// ジェスチャー連動表示を有効にするか
    pub enabled: bool,
    /// 表示開始法線角度上限 [deg]
    pub show_normal_angle_deg: f32,
    /// 非表示復帰法線角度閾値 [deg]
    pub hide_normal_angle_deg: f32,
    /// 表示開始視線角度上限 [deg]
    pub show_gaze_angle_deg: f32,
    /// 非表示復帰視線角度閾値 [deg]
    pub hide_gaze_angle_deg: f32,
    /// 有効最小距離 [m]
    pub min_distance_m: f32,
    /// 有効最大距離 [m]
    pub max_distance_m: f32,
}

/// 反対側コントローラで指してトリガーで押す操作の判定パラメータ
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VrTouchConfig {
    /// 光線がパネルに届く最大距離 [m]
    pub ray_max_distance_m: f32,
    /// 連続押下デバウンス時間 [ms]
    pub debounce_ms: u64,
    /// 押下時の振動パルス時間 [us]
    pub haptic_pulse_us: u16,
    /// 先端起点オフセット [m]
    pub pointer_offset_m: [f32; 3],
}

impl Default for VrTouchConfig {
    fn default() -> Self {
        let src = toolkit_vr::TouchConfig::default();
        Self {
            ray_max_distance_m: src.ray_max_distance_m,
            debounce_ms: src.debounce_ms,
            haptic_pulse_us: src.haptic_pulse_us,
            pointer_offset_m: src.pointer_offset_m,
        }
    }
}

fn default_auto_evade_external() -> bool {
    true
}

fn default_evade_sort_order_boost() -> u32 {
    200
}

/// VR オーバーレイ動作設定（`toolkit_vr::OverlayConfig` 相互変換 DTO）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VrOverlayConfig {
    /// パネル横幅 [m]
    pub width_m: f32,
    /// パネル不透明度 (0.2〜1.0)
    pub alpha: f32,
    /// OpenVR 描画優先度
    pub sort_order: u32,
    /// 装着プリセット
    pub mount_preset: toolkit_vr::MountPreset,
    /// 複数対応アプリ共存モード
    pub coexistence_mode: toolkit_vr::CoexistenceMode,
    /// 装着位置・角度の微調整
    pub custom_offset: VrCustomOffset,
    /// 腕時計チラ見ジェスチャー設定
    pub watch_gesture: VrWatchGestureConfig,
    /// タッチ操作判定設定
    pub touch: VrTouchConfig,
    /// 任意フォントパス
    #[serde(default)]
    pub font_path: Option<String>,
    /// 任意 OpenVR ライブラリパス
    pub openvr_dll_path: Option<String>,
    /// ピア調停ディレクトリ上書き
    pub peer_dir: Option<String>,
    /// 追加外部オーバーレイキー
    pub extra_external_keys: Vec<String>,
    /// 外部競合時の自動退避フラグ
    #[serde(default = "default_auto_evade_external")]
    pub auto_evade_external: bool,
    /// 退避時描画優先度ブースト値
    #[serde(default = "default_evade_sort_order_boost")]
    pub evade_sort_order_boost: u32,
    /// 診断モードフラグ
    #[serde(default)]
    pub diagnostics_enabled: bool,
    /// 診断ログ出力先パス
    #[serde(default)]
    pub diagnostics_log_path: Option<String>,
    /// パネルの置き場所（手首 / 視界に固定）
    #[serde(default)]
    pub placement: toolkit_vr::PanelPlacement,
    /// 視界固定時の配置設定
    #[serde(default)]
    pub head_locked: toolkit_vr::HeadLockedConfig,
}

impl Default for VrOverlayConfig {
    fn default() -> Self {
        Self::from_toolkit(&toolkit_vr::OverlayConfig::default())
    }
}

impl VrOverlayConfig {
    /// `toolkit_vr::OverlayConfig` から DTO を構築する
    pub fn from_toolkit(src: &toolkit_vr::OverlayConfig) -> Self {
        Self {
            width_m: src.width_m,
            alpha: src.alpha,
            sort_order: src.sort_order,
            mount_preset: src.mount_preset,
            coexistence_mode: src.coexistence_mode,
            custom_offset: VrCustomOffset {
                x_m: src.custom_offset.x_m,
                y_m: src.custom_offset.y_m,
                z_m: src.custom_offset.z_m,
                pitch_deg: src.custom_offset.pitch_deg,
                yaw_deg: src.custom_offset.yaw_deg,
                roll_deg: src.custom_offset.roll_deg,
            },
            watch_gesture: VrWatchGestureConfig {
                enabled: src.watch_gesture.enabled,
                show_normal_angle_deg: src.watch_gesture.show_normal_angle_deg,
                hide_normal_angle_deg: src.watch_gesture.hide_normal_angle_deg,
                show_gaze_angle_deg: src.watch_gesture.show_gaze_angle_deg,
                hide_gaze_angle_deg: src.watch_gesture.hide_gaze_angle_deg,
                min_distance_m: src.watch_gesture.min_distance_m,
                max_distance_m: src.watch_gesture.max_distance_m,
            },
            touch: VrTouchConfig {
                ray_max_distance_m: src.touch.ray_max_distance_m,
                debounce_ms: src.touch.debounce_ms,
                haptic_pulse_us: src.touch.haptic_pulse_us,
                pointer_offset_m: src.touch.pointer_offset_m,
            },
            font_path: src.font_path.clone(),
            openvr_dll_path: src.openvr_dll_path.clone(),
            peer_dir: src.peer_dir.clone(),
            extra_external_keys: src.extra_external_keys.clone(),
            auto_evade_external: src.auto_evade_external,
            evade_sort_order_boost: src.evade_sort_order_boost,
            diagnostics_enabled: src.diagnostics_enabled,
            diagnostics_log_path: src.diagnostics_log_path.clone(),
            placement: src.placement,
            head_locked: src.head_locked,
        }
    }

    /// `toolkit_vr::OverlayConfig` へ変換する
    pub fn to_toolkit(&self) -> toolkit_vr::OverlayConfig {
        toolkit_vr::OverlayConfig {
            width_m: self.width_m,
            alpha: self.alpha,
            sort_order: self.sort_order,
            mount_preset: self.mount_preset,
            coexistence_mode: self.coexistence_mode,
            custom_offset: toolkit_vr::CustomOffset {
                x_m: self.custom_offset.x_m,
                y_m: self.custom_offset.y_m,
                z_m: self.custom_offset.z_m,
                pitch_deg: self.custom_offset.pitch_deg,
                yaw_deg: self.custom_offset.yaw_deg,
                roll_deg: self.custom_offset.roll_deg,
            },
            watch_gesture: toolkit_vr::WatchGestureConfig {
                enabled: self.watch_gesture.enabled,
                show_normal_angle_deg: self.watch_gesture.show_normal_angle_deg,
                hide_normal_angle_deg: self.watch_gesture.hide_normal_angle_deg,
                show_gaze_angle_deg: self.watch_gesture.show_gaze_angle_deg,
                hide_gaze_angle_deg: self.watch_gesture.hide_gaze_angle_deg,
                min_distance_m: self.watch_gesture.min_distance_m,
                max_distance_m: self.watch_gesture.max_distance_m,
            },
            touch: toolkit_vr::TouchConfig {
                ray_max_distance_m: self.touch.ray_max_distance_m,
                debounce_ms: self.touch.debounce_ms,
                haptic_pulse_us: self.touch.haptic_pulse_us,
                pointer_offset_m: self.touch.pointer_offset_m,
            },
            font_path: self.font_path.clone(),
            openvr_dll_path: self.openvr_dll_path.clone(),
            peer_dir: self.peer_dir.clone(),
            extra_external_keys: self.extra_external_keys.clone(),
            auto_evade_external: self.auto_evade_external,
            evade_sort_order_boost: self.evade_sort_order_boost,
            diagnostics_enabled: self.diagnostics_enabled,
            diagnostics_log_path: self.diagnostics_log_path.clone(),
            placement: self.placement,
            head_locked: self.head_locked,
            max_upload_hz: None,
            passive_connect: false,
        }
    }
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
            stamp_bottom: "".to_string(),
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

    #[test]
    fn vr_overlay_config_roundtrips_with_toolkit_vr() {
        let mut cfg = VrOverlayConfig {
            placement: toolkit_vr::PanelPlacement::HeadLocked,
            ..Default::default()
        };
        cfg.head_locked.side = toolkit_vr::ScreenSide::Left;
        cfg.touch.ray_max_distance_m = 0.9;
        let roundtrip = VrOverlayConfig::from_toolkit(&cfg.to_toolkit());
        assert_eq!(roundtrip, cfg);
    }
}
