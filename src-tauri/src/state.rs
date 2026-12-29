//! Tauri アプリケーション共有状態 `AppState` および写真座標インメモリキャッシュ定義。

use crate::error::ExplorerError;
use crate::models::{CachedPhotoPose, Pose};
use crate::services::osc::OscService;
use crate::services::vr_overlay::VrOverlayService;
use crate::services::watcher::WatcherService;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, MutexGuard};

const MAX_PHOTO_POSE_CACHE: usize = 512;

/// フロントエンドから同期される較正済み方位・速度スナップショット（インメモリ保持のみ）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibratedHeading {
    /// 自動方位補正を適用した進行方位角（度、0〜360 未満へ正規化して保持）
    pub yaw_deg: f32,
    /// 自動方位補正が確立済みかどうか（`true`: 自動補正済 / `false`: 未補正）
    pub heading_calibrated: bool,
    /// 平滑化済みの移動速度（メートル/秒、0 以上）
    pub speed_mps: f32,
}

/// シャッター検知写真ごとの OSC 座標インメモリキャッシュ（ディスク保存禁止）
#[derive(Default)]
pub struct PhotoPoseCache {
    entries: HashMap<PathBuf, CachedPhotoPose>,
    order: VecDeque<PathBuf>,
}

impl PhotoPoseCache {
    /// パス表記ゆれ・相対参照を吸収した単一の正規化キャッシュキーを生成する
    fn normalize_key(path: &Path) -> PathBuf {
        let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        #[cfg(windows)]
        {
            PathBuf::from(resolved.to_string_lossy().to_ascii_lowercase())
        }
        #[cfg(not(windows))]
        {
            resolved
        }
    }

    /// 写真パスに対する座標スナップショットをインメモリへ登録する
    pub fn insert(&mut self, path: &Path, entry: CachedPhotoPose) {
        let key = Self::normalize_key(path);
        if !self.entries.contains_key(&key) {
            while self.order.len() >= MAX_PHOTO_POSE_CACHE {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                }
            }
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, entry);
    }

    /// 写真パスに対応するキャッシュエントリを取得する
    pub fn get(&self, path: &Path) -> Option<CachedPhotoPose> {
        let key = Self::normalize_key(path);
        self.entries.get(&key).cloned()
    }

    /// 指定写真に有効な OSC 座標がキャッシュされているか判定する
    pub fn contains_pose(&self, path: &Path) -> bool {
        let key = Self::normalize_key(path);
        self.entries
            .get(&key)
            .is_some_and(|cached| cached.pose.is_some())
    }

    /// 実際に有効な座標（`pose.is_some()`）を保持している写真件数のみを返す
    pub fn cached_pose_count(&self) -> usize {
        self.entries
            .values()
            .filter(|cached| cached.pose.is_some())
            .count()
    }
}

/// アプリケーション全体で共有する状態コンテナ
pub struct AppState {
    /// 調査中モード（`VRChat` 写真フォルダ監視と OSC 受信の有効／無効スイッチ）
    pub survey_mode: Arc<AtomicBool>,
    /// `VRChat` スクリーンショットフォルダ監視サービス（完全 Read-Only）
    pub watcher: Mutex<WatcherService>,
    /// 現在監視対象に設定されているディレクトリパス
    pub watch_dir: Mutex<Option<PathBuf>>,
    /// セッション中に報告書作成先として確定したベースディレクトリパス
    pub reports_base_dir: Mutex<Option<PathBuf>>,
    /// 直近で受信した OSC 座標・姿勢（インメモリのみ）
    pub latest_pose: Arc<Mutex<Option<Pose>>>,
    /// 直近で OSC 座標を受信した単調非減少 Unix 時刻 [ms]（インメモリのみ）
    pub last_pose_received_at_ms: Arc<Mutex<Option<i64>>>,
    /// フロントエンドの `PositionTracker` から同期された較正済み方位スナップショット
    pub calibrated_heading: Mutex<Option<CalibratedHeading>>,
    /// 写真パスごとの OSC 座標インメモリキャッシュ（シャッター検知時のみ記録）
    pub photo_pose_cache: Arc<Mutex<PhotoPoseCache>>,
    /// `VRChat` OSC Read-Only 受信サービス
    pub osc: Arc<Mutex<OscService>>,
    /// OSC 起動・再起動・停止の世代番号（非同期競合防止用）
    pub osc_session_id: Arc<AtomicU64>,
    /// `SteamVR` / `OpenVR` 簡略オーバーレイ管理サービス
    pub vr_overlay: Mutex<VrOverlayService>,
}

impl AppState {
    /// 初期状態のアプリケーション状態コンテナを生成する
    pub fn new() -> Self {
        Self {
            survey_mode: Arc::new(AtomicBool::new(false)),
            watcher: Mutex::new(WatcherService::new()),
            watch_dir: Mutex::new(None),
            reports_base_dir: Mutex::new(None),
            latest_pose: Arc::new(Mutex::new(None)),
            last_pose_received_at_ms: Arc::new(Mutex::new(None)),
            calibrated_heading: Mutex::new(None),
            photo_pose_cache: Arc::new(Mutex::new(PhotoPoseCache::default())),
            osc: Arc::new(Mutex::new(OscService::new())),
            osc_session_id: Arc::new(AtomicU64::new(0)),
            vr_overlay: Mutex::new(VrOverlayService::new()),
        }
    }

    /// `toolkit_machirun::SharedPoseState` を構築して返す
    pub(crate) fn shared_pose_state(&self) -> toolkit_machirun::SharedPoseState {
        toolkit_machirun::SharedPoseState {
            latest_pose: Arc::clone(&self.latest_pose),
            last_received_at_ms: Arc::clone(&self.last_pose_received_at_ms),
        }
    }

    /// 直近の OSC 座標受信日時（UTC）を返す
    pub(crate) fn last_pose_received_at(&self) -> Result<Option<DateTime<Utc>>, ExplorerError> {
        let ms = *lock_or_err(&self.last_pose_received_at_ms)?;
        Ok(ms.map(crate::services::osc::ms_to_utc))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Mutex のロックを安全に取得し、ポイズニング時は `ExplorerError::StatePoisoned` を返す
pub fn lock_or_err<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ExplorerError> {
    mutex.lock().map_err(|_| ExplorerError::StatePoisoned)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn photo_pose_cache_deduplicates_normalized_paths_and_counts_only_valid_poses() {
        let dir =
            std::env::temp_dir().join(format!("explorer_state_cache_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("一時テストディレクトリ作成失敗");

        let photo_with_pose = dir.join("shot_pose.png");
        let photo_without_pose = dir.join("shot_nopose.png");
        fs::write(&photo_with_pose, b"png1").expect("テストファイル作成失敗");
        fs::write(&photo_without_pose, b"png2").expect("テストファイル作成失敗");

        let mut cache = PhotoPoseCache::default();
        let pose = Pose {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            rx: 0.0,
            ry: 0.0,
            rz: 0.0,
        };

        cache.insert(&photo_without_pose, CachedPhotoPose { pose: None });
        assert_eq!(cache.cached_pose_count(), 0);
        assert!(!cache.contains_pose(&photo_without_pose));

        let alt_path = dir.join(".").join("shot_pose.png");
        cache.insert(&photo_with_pose, CachedPhotoPose { pose: Some(pose) });
        cache.insert(&alt_path, CachedPhotoPose { pose: Some(pose) });

        assert_eq!(cache.cached_pose_count(), 1);
        assert!(cache.contains_pose(&photo_with_pose));
        assert!(cache.contains_pose(&alt_path));
        assert!(cache.get(&alt_path).and_then(|c| c.pose).is_some());

        let _ = fs::remove_dir_all(&dir);
    }
}
