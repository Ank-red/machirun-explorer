//! 自動アップデート確認・適用の Tauri コマンド窓口。

use crate::error::ExplorerError;
use crate::services::updater::{self, UpdateCheckInfo, UpdateInstallResult};
use tauri::AppHandle;

/// 指定エンドポイントで更新を確認する
#[tauri::command]
pub async fn check_update_with_endpoint(
    app: AppHandle,
    endpoint: String,
) -> Result<UpdateCheckInfo, ExplorerError> {
    updater::check_update_with_endpoint(app, endpoint).await
}

/// 指定エンドポイントの更新を承認済みバージョン照合のうえダウンロード・適用する
#[tauri::command]
pub async fn install_update_with_endpoint(
    app: AppHandle,
    endpoint: String,
    expected_version: String,
) -> Result<UpdateInstallResult, ExplorerError> {
    updater::install_update_with_endpoint(app, endpoint, expected_version).await
}
