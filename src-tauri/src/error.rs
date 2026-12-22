//! アプリケーション共通エラー型 `ExplorerError` 定義。

use serde::Serialize;
use std::path::PathBuf;
use thiserror::Error;

/// Machirun Explorer 共通エラー型
#[derive(Debug, Error)]
pub enum ExplorerError {
    /// ファイル・ディレクトリ入出力エラー
    #[error("I/Oエラーが発生しました: {0}")]
    Io(#[from] std::io::Error),

    /// JSON シリアライズ／デシリアライズエラー
    #[error("JSONのシリアライズ/デシリアライズに失敗しました: {0}")]
    Json(#[from] serde_json::Error),

    /// ファイルシステム監視エラー
    #[error("ファイル監視エラー: {0}")]
    Notify(#[from] notify::Error),

    /// ループバック OSC 受信エラー
    #[error("OSC通信エラー: {0}")]
    Osc(String),

    /// 外部アプリ占有による OSC UDP ポート競合エラー
    #[error("{0}")]
    OscConflict(String),

    /// 報告書・PDF 生成または保存エラー
    #[error("報告書処理エラー: {0}")]
    Report(String),

    /// 外部プロセスまたは OS 既定アプリ起動エラー
    #[error("外部プロセス実行エラー: {0}")]
    Process(String),

    /// VR オーバーレイ操作エラー
    #[error("VRオーバーレイエラー: {0}")]
    Overlay(String),

    /// 自動アップデートエラー
    #[error("自動アップデートエラー: {0}")]
    Updater(String),

    /// 入力設定・パス検証エラー
    #[error("設定値が不正です: {0}")]
    InvalidConfig(String),

    /// 監視対象フォルダが存在しない場合のエラー
    #[error("監視対象フォルダが見つかりません: {0}")]
    InvalidWatchDir(PathBuf),

    /// 写真書き込み完了待機タイムアウト
    #[error("ファイルの書き込みロック解除がタイムアウトしました: {0}")]
    FileLockTimeout(PathBuf),

    /// 内部 Mutex ポイズニングエラー
    #[error("内部状態のロック取得に失敗しました")]
    StatePoisoned,
}

impl From<toolkit_vr::OverlayError> for ExplorerError {
    fn from(err: toolkit_vr::OverlayError) -> Self {
        Self::Overlay(err.to_string())
    }
}

impl Serialize for ExplorerError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
