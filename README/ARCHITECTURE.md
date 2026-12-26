# ARCHITECTURE — machirun-explorer

> 本ドキュメントは `ank-architecture` により自動生成されます。手動追記は `<!-- manual:start -->` 〜 `<!-- manual:end -->` 内に記載してください。

## 1. 戦区サマリー & レイヤー別モジュール一覧

- 解析対象モジュール数: **44**
- 総行数: **10,047** 行
- 800 行超ファイル数: **0**
- doc 未記載の公開要素数: **0**

| レイヤー        | ファイル                                       | 行数 | 要約                                                                                                    |
| :-------------- | :--------------------------------------------- | ---: | :------------------------------------------------------------------------------------------------------ |
| `src`           | `src/app.d.ts`                                 |    7 | アプリ全体のグローバル型宣言（@ankred/toolkit-dev/env および BeerCSS）                                  |
| `src/core`      | `src/core/changelog.ts`                        |   30 | ビルド時注入コミット履歴（`releases` 形式）の整形ヘルパー                                               |
| `src/core`      | `src/core/discordReport.ts`                    |  122 | Discord 貼り付け用 Markdown テキスト整形・コピーモジュール。                                            |
| `src/core`      | `src/core/keyboard.ts`                         |  176 | アプリ全体のキーボードショートカット判定および Escape 閉じる対象解決ヘルパー。                          |
| `src/core`      | `src/core/mapData.ts`                          |  514 | `@ankred/toolkit-machirun` を利用したローカル地図データ検証・座標変換・検索補助ヘルパー。               |
| `src/core`      | `src/core/osc.ts`                              |  215 | ローカルループバック OSC Read-Only 受信・座標フォーマットの Tauri IPC ラッパー。                        |
| `src/core`      | `src/core/platform.ts`                         |   74 | 実行環境判定および安全な localStorage 永続化ヘルパー                                                    |
| `src/core`      | `src/core/report.ts`                           |  311 | 現地調査報告書 PDF 作成・履歴一覧・テンプレート設定・調査中モード制御の Tauri IPC ラッパー。            |
| `src/core`      | `src/core/types.ts`                            |  479 | Machirun Explorer 共通ドメイン型定義（Rust `models/mod.rs` と 1:1 対応）。                              |
| `src/core`      | `src/core/updater.ts`                          |  139 | アプリケーション自動アップデートの確認・ダウンロード・適用アダプタ（`@ankred/toolkit-ui/updater` 利用） |
| `src/core`      | `src/core/vrOverlay.ts`                        |  445 | 簡略 VR オーバーレイ設定・起動制御・プレビュー描画の Tauri IPC ラッパー。                               |
| `src`           | `src/main.ts`                                  |   20 | Machirun Explorer フロントエンド起動エントリポイント（`document.body` 直下へマウント）。                |
| `src/states`    | `src/states/historyState.svelte.ts`            |   93 | ローカル報告書履歴一覧・PDF 閲覧・Discord テキストコピー状態管理クラス。                                |
| `src/states`    | `src/states/infoState.svelte.ts`               |  227 | ソフトウェア情報画面の状態管理・アップデート確認・変更履歴整形                                          |
| `src/states`    | `src/states/mapState.svelte.ts`                |  600 | `@ankred/toolkit-machirun` 統合地図タブの状態管理クラス。                                               |
| `src/states`    | `src/states/reportState.svelte.ts`             |  621 | セッション非依存の報告書作成・テンプレート設定・調査中モード・OSC 状態管理クラス。                      |
| `src/states`    | `src/states/updateState.svelte.ts`             |   90 | 自動アップデート確認・ダウンロード進捗・適用状態スライス                                                |
| `src/states`    | `src/states/vrOverlayState.svelte.ts`          |  307 | 簡略 VR オーバーレイ状態・設定同期・ライブプレビュー管理クラス。                                        |
| `src/states`    | `src/states/windowState.svelte.ts`             |  107 | ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス。                                    |
| `src-tauri`     | `src-tauri/build.rs`                           |    4 | —                                                                                                       |
| `src-tauri/src` | `src-tauri/src/commands/mod.rs`                |    7 | Tauri コマンド窓口モジュール一覧。                                                                      |
| `src-tauri/src` | `src-tauri/src/commands/osc.rs`                |  107 | ローカルループバック OSC Read-Only 受信制御の Tauri コマンド窓口。                                      |
| `src-tauri/src` | `src-tauri/src/commands/survey.rs`             |  538 | 報告書作成・一覧取得・調査中モード切替・写真参照の Tauri コマンド窓口。                                 |
| `src-tauri/src` | `src-tauri/src/commands/updater.rs`            |   25 | 自動アップデート確認・適用の Tauri コマンド窓口。                                                       |
| `src-tauri/src` | `src-tauri/src/commands/vr_overlay.rs`         |  115 | VR オーバーレイ操作用の薄い Tauri コマンド窓口（全コマンド非同期＋ブロッキング隔離）。                  |
| `src-tauri/src` | `src-tauri/src/error.rs`                       |   77 | アプリケーション共通エラー型 `ExplorerError` 定義。                                                     |
| `src-tauri/src` | `src-tauri/src/lib.rs`                         |  125 | Machirun Explorer Tauri v2 バックエンドライブラリエントリ。                                             |
| `src-tauri/src` | `src-tauri/src/main.rs`                        |    9 | Machirun Explorer デスクトップ実行バイナリエントリ。                                                    |
| `src-tauri/src` | `src-tauri/src/models/mod.rs`                  |  314 | フロントエンド連携用 DTO およびドメインデータモデル定義（`camelCase` JSON 契約）。                      |
| `src-tauri/src` | `src-tauri/src/services/mod.rs`                |    9 | バックエンド実処理サービスモジュール一覧。                                                              |
| `src-tauri/src` | `src-tauri/src/services/osc/mod.rs`            |  151 | ローカルループバック限定の `VRChat` OSC Read-Only 受信アダプタ（`toolkit-vr::osc_relay` 接続層）。      |
| `src-tauri/src` | `src-tauri/src/services/osc/tests.rs`          |  118 | Explorer OSC 接続アダプタ（`toolkit-vr::osc_relay` 委譲・Leader/Follower 昇格・競合分類）の単体テスト。 |
| `src-tauri/src` | `src-tauri/src/services/pdf_report_canvas.rs`  |  241 | 汎用公文書 PDF 生成用の RGB キャンバスおよびフォントラスタライズ・折り返し描画キャッシュ。              |
| `src-tauri/src` | `src-tauri/src/services/pdf_report_tests.rs`   |  234 | 汎用公文書 PDF 生成サービスの単体テスト。                                                               |
| `src-tauri/src` | `src-tauri/src/services/pdf_report.rs`         |  753 | 汎用公文書 PDF レンダリングサービス（純 Rust オフライン生成）。                                         |
| `src-tauri/src` | `src-tauri/src/services/report_store_tests.rs` |  412 | ローカル報告書控え保存・パス安全検証サービスの単体テスト。                                              |
| `src-tauri/src` | `src-tauri/src/services/report_store.rs`       |  519 | ローカル報告書控え保存・一覧取得・パス安全検証サービス。                                                |
| `src-tauri/src` | `src-tauri/src/services/updater.rs`            |  167 | ソフトウェア自動更新（`tauri-plugin-updater`）サービス。                                                |
| `src-tauri/src` | `src-tauri/src/services/vr_overlay.rs`         |  589 | Machirun Explorer 向け簡略 `SteamVR` / `OpenVR` オーバーレイ統合サービス。                              |
| `src-tauri/src` | `src-tauri/src/services/watcher_tests.rs`      |  102 | `VRChat` 写真フォルダ監視・メタデータ除去再エンコードサービスの単体テスト。                             |
| `src-tauri/src` | `src-tauri/src/services/watcher.rs`            |  550 | `VRChat` 写真フォルダの Read-Only 監視・一覧走査・メタデータ除去再エンコードサービス。                  |
| `src-tauri/src` | `src-tauri/src/state.rs`                       |  198 | Tauri アプリケーション共有状態 `AppState` および写真座標インメモリキャッシュ定義。                      |
| `root`          | `svelte.config.js`                             |    6 | —                                                                                                       |
| `root`          | `vite.config.ts`                               |  100 | デスクトップアプリ本体向け Vite ビルド設定                                                              |

## 2. モジュール依存関係図

モジュール数が 30 件を超えているため、レイヤー単位に集約して表示しています。

```mermaid
flowchart LR
  n_root["root (2)"]
  n_src["src (2)"]
  n_src_tauri["src-tauri (1)"]
  n_src_tauri_src["src-tauri/src (22)"]
  n_src_core["src/core (10)"]
  n_src_states["src/states (7)"]
  n_src_states --> n_src_core
```

## 3. 公開型・Discriminated Union・Rust 型カタログ

| 種別                  | 型名                          | ファイル                                 | 説明                                                                                 |
| :-------------------- | :---------------------------- | :--------------------------------------- | :----------------------------------------------------------------------------------- |
| `interface`           | `ShortcutTargetLike`          | `src/core/keyboard.ts`                   | 判定対象イベント要素の最小インターフェース                                           |
| `interface`           | `KeyboardShortcutEventLike`   | `src/core/keyboard.ts`                   | `KeyboardEvent` 互換の最小入力型                                                     |
| `discriminated-union` | `KeyboardShortcutAction`      | `src/core/keyboard.ts`                   | グローバルショートカットの判定結果（Discriminated Union）                            |
| `interface`           | `EscapeDismissState`          | `src/core/keyboard.ts`                   | `Escape` キー押下時に閉じる優先対象の解決に用いる画面状態                            |
| `type`                | `EscapeDismissTarget`         | `src/core/keyboard.ts`                   | `Escape` キー押下時に閉じる対象識別子（該当なし時は `null`）                         |
| `interface`           | `ParsedLocalGeoJsonResult`    | `src/core/mapData.ts`                    | 道路グラフ構築時の結果型                                                             |
| `interface`           | `ResolvedHitRouteEndpoint`    | `src/core/mapData.ts`                    | 地物ヒットから経路探索の端点候補を解決した結果型                                     |
| `interface`           | `LocalRouteOptions`           | `src/core/mapData.ts`                    | 経路探索実行オプション                                                               |
| `interface`           | `MapCategorySummary`          | `src/core/mapData.ts`                    | カテゴリチップ表示用の集計情報                                                       |
| `interface`           | `RouteEndpointResolveContext` | `src/core/mapData.ts`                    | 選択地物から経路端点を解決する際の探索コンテキスト                                   |
| `type`                | `AppMode`                     | `src/core/types.ts`                      | アプリケーションの表示タブ（report: 報告書 / map: 地図 / history: 履歴）             |
| `type`                | `SettingsCategoryId`          | `src/core/types.ts`                      | 設定ダイアログのカテゴリ識別子                                                       |
| `type`                | `UpdateChannel`               | `src/core/types.ts`                      | アップデートチャンネル識別子                                                         |
| `type`                | `UpdateScope`                 | `src/core/types.ts`                      | アップデート適用対象スコープ（同一メジャー更新 / 大型メジャー引き上げ）              |
| `interface`           | `ReportTemplateSettings`      | `src/core/types.ts`                      | 汎用公文書 PDF テンプレート設定                                                      |
| `interface`           | `ReportCoreFields`            | `src/core/types.ts`                      | 報告書メタデータの共通コア項目（座標は一切含めない）                                 |
| `interface`           | `DiscordReportInput`          | `src/core/types.ts`                      | Discord 貼り付け用 Markdown 整形入力（座標非含有）                                   |
| `interface`           | `CreateReportInput`           | `src/core/types.ts`                      | 「報告書作成」コマンド入力                                                           |
| `interface`           | `ReportRecordSummary`         | `src/core/types.ts`                      | ローカル報告書一覧で扱う 1 件のサマリー（座標なし）                                  |
| `interface`           | `CreateReportResult`          | `src/core/types.ts`                      | 「報告書作成」コマンド実行結果                                                       |
| `interface`           | `DefaultPaths`                | `src/core/types.ts`                      | OS 標準ディレクトリから解決された既定パス情報                                        |
| `interface`           | `SurveySettings`              | `src/core/types.ts`                      | ローカルに永続化するフォルダパス設定                                                 |
| `interface`           | `VrchatPhotoItem`             | `src/core/types.ts`                      | VRChat 写真フォルダから検出・一覧取得した画像メタ情報（Read-Only・座標なし）         |
| `interface`           | `PhotoDetectedEvent`          | `src/core/types.ts`                      | シャッター検知時のフロントエンド通知ペイロード（生座標は含めない）                   |
| `interface`           | `Pose`                        | `src/core/types.ts`                      | カメラの空間座標・姿勢（VRChat OSC Read-Only 生値・インメモリ専用）                  |
| `interface`           | `OscConfig`                   | `src/core/types.ts`                      | OSC 受信の接続設定（ループバック限定・Read-Only）                                    |
| `type`                | `OscRelayRole`                | `src/core/types.ts`                      | ローカルループバック OSC 共有リレー上の稼働役割                                      |
| `interface`           | `OscStatus`                   | `src/core/types.ts`                      | バックエンドから取得する OSC 受信サービスの稼働ステータス                            |
| `interface`           | `OscPoseEvent`                | `src/core/types.ts`                      | OSC 座標受信イベントのペイロード                                                     |
| `interface`           | `SurveyStatus`                | `src/core/types.ts`                      | 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式                     |
| `interface`           | `SurveyModeResult`            | `src/core/types.ts`                      | 調査中モード切替コマンドの実行結果                                                   |
| `type`                | `HandSide`                    | `src/core/types.ts`                      | オーバーレイ装着対象の手                                                             |
| `type`                | `MountPreset`                 | `src/core/types.ts`                      | 外部オーバーレイとの干渉回避用マウントプリセット                                     |
| `type`                | `CoexistenceMode`             | `src/core/types.ts`                      | 同一手に複数対応アプリが起動した際の競合調停モード                                   |
| `type`                | `PanelPlacement`              | `src/core/types.ts`                      | パネルを置く場所（手首 / 視界に固定）                                                |
| `type`                | `ScreenSide`                  | `src/core/types.ts`                      | 視界固定時にボタン群を置く側                                                         |
| `type`                | `HudInfoPosition`             | `src/core/types.ts`                      | 視界固定時に情報欄を置く位置                                                         |
| `type`                | `PointerHand`                 | `src/core/types.ts`                      | 視界固定時にボタンを指して押す手                                                     |
| `interface`           | `VrHeadLockedConfig`          | `src/core/types.ts`                      | 視界固定時の置き方と見た目の設定                                                     |
| `interface`           | `VrCustomOffset`              | `src/core/types.ts`                      | マウント位置・角度の微調整オフセット                                                 |
| `interface`           | `VrWatchGestureConfig`        | `src/core/types.ts`                      | 腕時計チラ見ジェスチャー判定パラメータ                                               |
| `interface`           | `VrTouchConfig`               | `src/core/types.ts`                      | タッチ・光線操作の判定パラメータ                                                     |
| `interface`           | `VrOverlayConfig`             | `src/core/types.ts`                      | VR オーバーレイ動作設定（パス非含有の `toolkit_vr::OverlayUiConfig` 準拠）           |
| `interface`           | `VrCalibratedHeadingPayload`  | `src/core/types.ts`                      | フロントエンドから Rust 側 VR パネルへ同期する較正済み方位・速度情報                 |
| `interface`           | `VrOverlayPeerInfo`           | `src/core/types.ts`                      | 同一手上の対応ピア情報                                                               |
| `interface`           | `VrOverlayStatus`             | `src/core/types.ts`                      | VR オーバーレイの現在ランタイム状態                                                  |
| `interface`           | `AvailableUpdateInfo`         | `src/core/types.ts`                      | 利用可能なアップデート情報                                                           |
| `interface`           | `UpdateCheckSummary`          | `src/core/types.ts`                      | 同一メジャー更新・大型アップデートの分離確認結果                                     |
| `interface`           | `UpdateProgressEvent`         | `src/core/types.ts`                      | アップデートダウンロード進捗イベント                                                 |
| `interface`           | `LicenseAttribution`          | `src/core/types.ts`                      | ライセンス帰属表示エントリ                                                           |
| `interface`           | `HistoryStateDeps`            | `src/states/historyState.svelte.ts`      | HistoryState が親状態と連携するためのコールバック群                                  |
| `class`               | `HistoryState`                | `src/states/historyState.svelte.ts`      | 作成済み報告書履歴一覧と Discord コピー処理を担う状態管理クラス                      |
| `class`               | `InfoState`                   | `src/states/infoState.svelte.ts`         | ソフトウェア情報画面の状態管理・アップデート確認・外部リンク処理を担うクラス         |
| `class`               | `MapState`                    | `src/states/mapState.svelte.ts`          | クラウド地図の自動読込・検索・カテゴリフィルタ・Heading-Up・マルチモーダル経路探索・ |
| `class`               | `ReportState`                 | `src/states/reportState.svelte.ts`       | 報告書作成画面および調査中モード・OSC 受信の状態管理クラス                           |
| `interface`           | `UpdateStateDeps`             | `src/states/updateState.svelte.ts`       | UpdateState が親状態と連携するためのコールバック群                                   |
| `class`               | `UpdateState`                 | `src/states/updateState.svelte.ts`       | 同一メジャー優先更新・大型アップデートの状態と適用処理を一元管理するクラス           |
| `interface`           | `VrOverlayStateDeps`          | `src/states/vrOverlayState.svelte.ts`    | VrOverlayState が外部状態と連携するためのコールバック群                              |
| `class`               | `VrOverlayState`              | `src/states/vrOverlayState.svelte.ts`    | SteamVR / OpenVR 簡略オーバーレイの状態管理・イベント購読・プレビューを担うクラス    |
| `class`               | `WindowState`                 | `src/states/windowState.svelte.ts`       | ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス                   |
| `pub enum`            | `ExplorerError`               | `src-tauri/src/error.rs`                 | Machirun Explorer 共通エラー型                                                       |
| `pub struct`          | `CachedPhotoPose`             | `src-tauri/src/models/mod.rs`            | シャッター検知時点でバックエンドのメモリ内にキャッシュする写真座標エントリ           |
| `pub struct`          | `VrchatPhotoItem`             | `src-tauri/src/models/mod.rs`            | `VRChat` 写真フォルダから検出・一覧取得した画像メタ情報（座標なし・Read-Only）       |
| `pub struct`          | `PhotoDetectedEvent`          | `src-tauri/src/models/mod.rs`            | シャッター検知時にフロントエンドへ通知するイベント（生座標は含めない）               |
| `pub struct`          | `ReportTemplateSettings`      | `src-tauri/src/models/mod.rs`            | 汎用公文書 PDF テンプレート設定（組織名・宛先・文書表題・受付印ラベル・フッター名）  |
| `pub struct`          | `ReportCoreFields`            | `src-tauri/src/models/mod.rs`            | 報告書メタデータの共通コア項目（座標は一切含めない）                                 |
| `pub struct`          | `CreateReportInput`           | `src-tauri/src/models/mod.rs`            | 報告書作成コマンドの入力ペイロード（座標非含有）                                     |
| `pub struct`          | `ReportRecord`                | `src-tauri/src/models/mod.rs`            | ローカル控え JSON（`report_record.json`）へ保存する座標非含有レコード                |
| `pub struct`          | `ReportRecordSummary`         | `src-tauri/src/models/mod.rs`            | ローカル報告書一覧で返すサマリー情報（座標情報なし）                                 |
| `pub struct`          | `CreateReportResult`          | `src-tauri/src/models/mod.rs`            | 「報告書作成」コマンド実行結果                                                       |
| `pub struct`          | `DefaultPaths`                | `src-tauri/src/models/mod.rs`            | OS 標準の既定フォルダパス情報                                                        |
| `pub struct`          | `OscStatus`                   | `src-tauri/src/models/mod.rs`            | フロントエンドへ返す OSC 受信サービスの稼働ステータス                                |
| `pub struct`          | `OscPoseEvent`                | `src-tauri/src/models/mod.rs`            | OSC 座標受信時にフロントエンドへ通知するイベントペイロード                           |
| `pub struct`          | `SurveyStatus`                | `src-tauri/src/models/mod.rs`            | 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式                     |
| `pub struct`          | `SurveyModeResult`            | `src-tauri/src/models/mod.rs`            | 調査中モード切替コマンドの実行結果                                                   |
| `pub struct`          | `OscService`                  | `src-tauri/src/services/osc/mod.rs`      | `VRChat` からの OSC Read-Only 座標受信および設定・リレー状態を管理するサービス       |
| `pub struct`          | `PdfReportInput`              | `src-tauri/src/services/pdf_report.rs`   | オフライン PDF 生成用の公開入力（内部座標フィールドを持たない）                      |
| `pub struct`          | `GeneratedPdf`                | `src-tauri/src/services/pdf_report.rs`   | 生成済み PDF のメタ情報付きバイト列                                                  |
| `pub struct`          | `LocalReportArchiveParams`    | `src-tauri/src/services/report_store.rs` | ローカル控え保存パラメータ（座標情報を含めない）                                     |
| `pub enum`            | `OpenTargetKind`              | `src-tauri/src/services/report_store.rs` | OS 既定アプリで開く対象パスの許可種別                                                |
| `pub struct`          | `VrOverlayService`            | `src-tauri/src/services/vr_overlay.rs`   | `AppState` 内に保持する VR オーバーレイ管理サービス                                  |
| `pub struct`          | `WatcherService`              | `src-tauri/src/services/watcher.rs`      | `VRChat` スクリーンショットフォルダの監視を担うサービス（完全に Read-Only）          |
| `pub struct`          | `CalibratedHeading`           | `src-tauri/src/state.rs`                 | フロントエンドから同期される較正済み方位・速度スナップショット（インメモリ保持のみ） |
| `pub struct`          | `PhotoPoseCache`              | `src-tauri/src/state.rs`                 | シャッター検知写真ごとの OSC 座標インメモリキャッシュ（ディスク保存禁止）            |
| `pub struct`          | `AppState`                    | `src-tauri/src/state.rs`                 | アプリケーション全体で共有する状態コンテナ                                           |

## 4. 公開関数・Tauri コマンド仕様一覧

| 種別            | シグネチャ                                                                                                                                                                         | ファイル                                 | 説明                                                                                                    |
| :-------------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------- | :------------------------------------------------------------------------------------------------------ |
| `function`      | `export function buildAboutReleases( rawReleases: readonly RawChangelogRelease[], ): SettingsChangelogRelease[]`                                                                   | `src/core/changelog.ts`                  | ビルド時注入の変更履歴（`releases` 形式）から内部開発コミット（`Dev:` 等）および                        |
| `function`      | `export function formatDiscordReport(input: DiscordReportInput): string`                                                                                                           | `src/core/discordReport.ts`              | 報告書の各項目から Discord 貼り付け用の整形済み Markdown テキストを生成する。                           |
| `function`      | `export async function copyDiscordReport(text: string): Promise<boolean>`                                                                                                          | `src/core/discordReport.ts`              | 整形済み Markdown テキストをクリップボードへコピーする                                                  |
| `function`      | `export function countDiscordChars(text: string): number`                                                                                                                          | `src/core/discordReport.ts`              | Discord テキストの文字数をコードポイント基準で数える                                                    |
| `function`      | `export function isEditableTarget( target: ShortcutTargetLike \| null \| undefined, ): boolean`                                                                                    | `src/core/keyboard.ts`                   | フォーカス対象がテキスト入力欄などの編集可能要素かどうかを判定する                                      |
| `function`      | `export function resolveGlobalShortcut( event: KeyboardShortcutEventLike, ): KeyboardShortcutAction \| null`                                                                       | `src/core/keyboard.ts`                   | キーボードイベントからアプリ共通のショートカット操作を解決する                                          |
| `function`      | `export function resolveEscapeTarget( state: EscapeDismissState, ): EscapeDismissTarget`                                                                                           | `src/core/keyboard.ts`                   | `Escape` キー押下時に閉じるべき最前面要素を優先順位付きで解決する                                       |
| `function`      | `export function parseLocalGeoJsonLayer( fileName: string, rawText: string, category: MapLayerCategory = "custom", ): ParsedLocalGeoJsonResult`                                    | `src/core/mapData.ts`                    | ローカル選択された GeoJSON ファイル文字列を安全に検証し、表示用レイヤーへ変換する                       |
| `function`      | `export function buildLocalRoadNetwork( layers: readonly MapLayerSource[], coordinateTransform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM, ):`                            | `src/core/mapData.ts`                    | 読み込み済みレイヤー群から道路グラフを構築し、経路探索用の候補一覧を返す                                |
| `function`      | `export function extractTransitLayers( layers: readonly MapLayerSource[], ): MapLayerSource[]`                                                                                     | `src/core/mapData.ts`                    | 読み込み済みレイヤーから公共交通探索用の路線・停留所レイヤーを抽出する（非表示含む）                    |
| `function`      | `export function collectCategorySummaries( layers: readonly MapLayerSource[], ): MapCategorySummary[]`                                                                             | `src/core/mapData.ts`                    | 読み込み済みレイヤー群からカテゴリ別の地物数を集計し、チップ表示順で返す                                |
| `function`      | `export function resolveRouteEndpointFromHit( hit: MapFeatureHit, context: RouteEndpointResolveContext, ): ResolvedHitRouteEndpoint \| null`                                       | `src/core/mapData.ts`                    | 選択した地物の最寄り道路ノード ID を解決し、候補一覧に未登録であれば追加した一覧を返す                  |
| `function`      | `export function solveLocalRoute( graph: RoadGraph, start: string \| WorldPoint, goal: string \| WorldPoint, options: LocalRouteOptions =`                                         | `src/core/mapData.ts`                    | 道路・公共交通ネットワーク上で 2 点間の経路を探索する                                                   |
| `function`      | `export function poseToPositionSample( pose: Pose \| null, timestampMs: number = Date.now(), ): PositionSample \| null`                                                            | `src/core/mapData.ts`                    | OSC `/usercamera/Pose` 生値を `@ankred/toolkit-machirun` の `PositionSample` へ変換する                 |
| `function`      | `export function poseToGeoCenter( pose: Pose, transform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM, ): GeoPoint`                                                          | `src/core/mapData.ts`                    | OSC 座標を現在変換パラメータで地理座標へ投影する                                                        |
| `function`      | `export function buildTransformKey(transform: WorldCoordinateTransform): string`                                                                                                   | `src/core/mapData.ts`                    | 座標変換パラメータの同一性判定用キーを生成する                                                          |
| `function`      | `export function updateSearchReferenceWorld( current: WorldPoint \| null, next: WorldPoint \| null, thresholdM: number = SEARCH_REFERENCE_MOVE_THRESHOLD_M, ): WorldPoint \| null` | `src/core/mapData.ts`                    | 検索距離ソート用の現在地参照座標を、水平移動距離が閾値以上のときだけ更新する                            |
| `function`      | `export function compassLabelFromYaw(yawDeg: number \| undefined): string`                                                                                                         | `src/core/mapData.ts`                    | 角度（度）を 8 方位ラベル（`N`〜`NW`）へ変換する                                                        |
| `function`      | `export function getSearchResultName(result: MapSearchResult): string`                                                                                                             | `src/core/mapData.ts`                    | 検索結果オブジェクトから利用者向け表示名を抽出する                                                      |
| `function`      | `export function formatSpeedLabel(speedMps: number \| undefined): string`                                                                                                          | `src/core/mapData.ts`                    | 移動速度（m/s）を表示用文字列へ整形する                                                                 |
| `function`      | `export function formatDistanceLabel(distanceM: number \| undefined): string`                                                                                                      | `src/core/mapData.ts`                    | 水平距離（m）を表示用文字列へ整形する                                                                   |
| `function`      | `export function resolveSurveyStatusOscConfig( current: OscConfig, osc: Pick<OscStatus, "isListening" \| "host" \| "recvPort">, ): OscConfig`                                      | `src/core/osc.ts`                        | 調査ステータス反映後の OSC 接続設定を解決する（停止時は既存設定を上書きしない）                         |
| `function`      | `export function readStorageString(key: string, fallback: string): string;`                                                                                                        | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む（既定値あり）                                                 |
| `function`      | `export function readStorageString(key: string): string \| null;`                                                                                                                  | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む（既定値なし）                                                 |
| `function`      | `export function readStorageString( key: string, fallback: string \| null = null, ): string \| null`                                                                               | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む                                                               |
| `function`      | `export function writeStorageString(key: string, value: string): void`                                                                                                             | `src/core/platform.ts`                   | localStorage へ文字列値を安全に書き込む                                                                 |
| `function`      | `export function readStorageJson(key: string): unknown`                                                                                                                            | `src/core/platform.ts`                   | localStorage から JSON 値を安全に読み込む                                                               |
| `function`      | `export function writeStorageJson(key: string, value: unknown): void`                                                                                                              | `src/core/platform.ts`                   | localStorage へ JSON 値を安全に書き込む                                                                 |
| `function`      | `export function normalizeTemplateSettings( raw: Partial<ReportTemplateSettings> \| null \| undefined, ): ReportTemplateSettings`                                                  | `src/core/report.ts`                     | テンプレート設定項目から制御文字を取り除き最大長へ丸める                                                |
| `function`      | `export function getUpdateChannel(): UpdateChannel`                                                                                                                                | `src/core/updater.ts`                    | 現在のアップデートチャンネルを取得する                                                                  |
| `function`      | `export function setUpdateChannel(channel: UpdateChannel): void`                                                                                                                   | `src/core/updater.ts`                    | アップデートチャンネルを保存し確認状態をリセットする                                                    |
| `function`      | `export function getLastUpdateCheckNotice(): string`                                                                                                                               | `src/core/updater.ts`                    | 直近の更新確認で設定された案内メッセージを取得する                                                      |
| `function`      | `export async function checkAllUpdates( channel?: UpdateChannel, throwOnError: boolean = false, ): Promise<`                                                                       | `src/core/updater.ts`                    | 同一メジャー内の更新とメジャー引き上げ更新を分離確認する（古い世代応答時は `stale: true`）              |
| `function`      | `export async function downloadAndInstallUpdate( onProgress?: (progress: UpdateProgressEvent) => void, scope: UpdateScope = "same-major", ): Promise<void>`                        | `src/core/updater.ts`                    | 承認済みのアップデートをダウンロード・インストールする                                                  |
| `tauri-command` | `pub async fn start_osc( app: AppHandle, state: State<'_, AppState>, config: OscConfig, ) -> Result<OscStatus, ExplorerError>`                                                     | `src-tauri/src/commands/osc.rs`          | 指定設定で `VRChat` OSC の UDP 受信を開始（または再起動）する                                           |
| `tauri-command` | `pub async fn stop_osc(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError>`                                                                                            | `src-tauri/src/commands/osc.rs`          | `VRChat` OSC の UDP 受信を停止し、受信ポートを解放する                                                  |
| `tauri-command` | `pub fn get_osc_status(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError>`                                                                                            | `src-tauri/src/commands/osc.rs`          | 現在の OSC 受信ステータスと最新座標を取得する                                                           |
| `tauri-command` | `pub fn get_default_paths(app: AppHandle) -> DefaultPaths`                                                                                                                         | `src-tauri/src/commands/survey.rs`       | OS 標準の既定フォルダパス（報告書保存先・`VRChat` スクリーンショット監視先）を返す                      |
| `tauri-command` | `pub fn open_directory( app: AppHandle, state: State<'_, AppState>, path: String, ) -> Result<(), ExplorerError>`                                                                  | `src-tauri/src/commands/survey.rs`       | 許可されたベースディレクトリ配下にある非シンボリックリンク実ディレクトリを OS の既定アプリで開く        |
| `tauri-command` | `pub fn open_report_pdf( app: AppHandle, state: State<'_, AppState>, path: String, ) -> Result<(), ExplorerError>`                                                                 | `src-tauri/src/commands/survey.rs`       | 許可された報告書保存先ディレクトリ配下にある非シンボリックリンク実 PDF ファイルを OS の既定アプリで開く |
| `tauri-command` | `pub fn get_survey_status(state: State<'_, AppState>) -> Result<SurveyStatus, ExplorerError>`                                                                                      | `src-tauri/src/commands/survey.rs`       | 現在の調査中モード・写真監視・キャッシュ件数・OSC 状態を一括取得する                                    |
| `tauri-command` | `pub async fn set_survey_mode( app: AppHandle, state: State<'_, AppState>, enabled: bool, watch_dir: Option<String>,`                                                              | `src-tauri/src/commands/survey.rs`       | 調査中モード ON/OFF（`VRChat` 写真監視と OSC 受信の有効／無効スイッチ）を切り替える                     |
| `tauri-command` | `pub async fn list_vrchat_photos( app: AppHandle, state: State<'_, AppState>, watch_dir: Option<String>, limit: Option<usize>,`                                                    | `src-tauri/src/commands/survey.rs`       | `VRChat` 写真フォルダを Read-Only 走査して一覧を返す                                                    |
| `tauri-command` | `pub async fn get_photo_preview( app: AppHandle, state: State<'_, AppState>, photo_path: String, watch_dir: Option<String>,`                                                       | `src-tauri/src/commands/survey.rs`       | 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す                          |
| `tauri-command` | `pub async fn create_report( app: AppHandle, state: State<'_, AppState>, input: CreateReportInput, ) -> Result<CreateReportResult, ExplorerError>`                                 | `src-tauri/src/commands/survey.rs`       | セッション非依存で「報告書作成」（汎用公文書 PDF ＋ 座標非含有控え記録）を実行する                      |
| `tauri-command` | `pub async fn list_local_reports( app: AppHandle, reports_base_dir: Option<String>, ) -> Result<Vec<ReportRecordSummary>, ExplorerError>`                                          | `src-tauri/src/commands/survey.rs`       | 指定ディレクトリ配下のローカル報告書控え一覧を新しい順で返す                                            |
| `tauri-command` | `pub async fn check_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateCheckInfo, ExplorerError>`                                                           | `src-tauri/src/commands/updater.rs`      | 指定エンドポイントで更新を確認する                                                                      |
| `tauri-command` | `pub async fn install_update_with_endpoint( app: AppHandle, endpoint: String, expected_version: String, ) -> Result<UpdateInstallResult, ExplorerError>`                           | `src-tauri/src/commands/updater.rs`      | 指定エンドポイントの更新を承認済みバージョン照合のうえダウンロード・適用する                            |
| `tauri-command` | `pub async fn start_vr_overlay( app: AppHandle, config: OverlayUiConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                         | `src-tauri/src/commands/vr_overlay.rs`   | `SteamVR` / `OpenVR` オーバーレイを受動接続モードで開始する                                             |
| `tauri-command` | `pub async fn stop_vr_overlay(app: AppHandle) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                                                      | `src-tauri/src/commands/vr_overlay.rs`   | 稼働中の VR オーバーレイを停止する                                                                      |
| `tauri-command` | `pub async fn get_vr_overlay_status(app: AppHandle) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                                                | `src-tauri/src/commands/vr_overlay.rs`   | 現在の VR オーバーレイ稼働状態を取得する                                                                |
| `tauri-command` | `pub async fn update_vr_overlay_config( app: AppHandle, config: OverlayUiConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                 | `src-tauri/src/commands/vr_overlay.rs`   | VR オーバーレイの動作設定を更新する（ローカルパス項目は型レベルで非受入・稼働中は即時反映）             |
| `tauri-command` | `pub async fn render_vr_overlay_preview( app: AppHandle, config: Option<OverlayUiConfig>, ) -> Result<String, ExplorerError>`                                                      | `src-tauri/src/commands/vr_overlay.rs`   | VR パネルの現在表示を PNG Data URL としてレンダリングして返す                                           |
| `tauri-command` | `pub async fn switch_vr_overlay_peer( app: AppHandle, target_app_id: String, ) -> Result<(), ExplorerError>`                                                                       | `src-tauri/src/commands/vr_overlay.rs`   | 同一手に競合する他アプリとのアクティブタブを切り替える                                                  |
| `tauri-command` | `pub fn sync_vr_overlay_heading( state: State<'_, AppState>, heading: Option<CalibratedHeading>, ) -> Result<(), ExplorerError>`                                                   | `src-tauri/src/commands/vr_overlay.rs`   | フロントエンドの自動方位補正済み方位・速度スナップショットを VR パネルへ同期する                        |
| `pub fn`        | `pub fn run()`                                                                                                                                                                     | `src-tauri/src/lib.rs`                   | Tauri アプリケーションを初期化して起動する                                                              |
| `pub fn`        | `pub fn sanitized(&self) -> Self`                                                                                                                                                  | `src-tauri/src/models/mod.rs`            | 各テンプレート項目から制御文字を除去し、表示上限文字数へ安全に丸める                                    |
| `pub fn`        | `pub fn validate_osc_config(config: OscConfig) -> Result<OscConfig, ExplorerError>`                                                                                                | `src-tauri/src/services/osc/mod.rs`      | 受信設定を検証する（`toolkit-vr::osc_relay` へ委譲）                                                    |
| `pub fn`        | `pub fn to_pose_event(packet: OscPosePacket) -> OscPoseEvent`                                                                                                                      | `src-tauri/src/services/osc/mod.rs`      | `OscPosePacket` をフロントエンド通知用 `OscPoseEvent` へ変換する                                        |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                             | `src-tauri/src/services/osc/mod.rs`      | 停止状態の OSC サービスを生成する                                                                       |
| `pub fn`        | `pub fn is_listening(&self) -> bool`                                                                                                                                               | `src-tauri/src/services/osc/mod.rs`      | 受信タスクが現在稼働中かどうかを返す                                                                    |
| `pub fn`        | `pub fn config(&self) -> OscConfig`                                                                                                                                                | `src-tauri/src/services/osc/mod.rs`      | 現在保持している OSC 接続設定を返す                                                                     |
| `pub fn`        | `pub fn take_running(&mut self) -> Option<OscRelayHandle>`                                                                                                                         | `src-tauri/src/services/osc/mod.rs`      | 稼働中の受信ハンドルを取り出して停止状態へ遷移させる                                                    |
| `pub fn`        | `pub fn set_running(&mut self, config: OscConfig, handle: OscRelayHandle, role: OscRelayRole)`                                                                                     | `src-tauri/src/services/osc/mod.rs`      | 新規に起動した受信ハンドルと初期ロールを登録する                                                        |
| `pub fn`        | `pub fn set_relay_role(&mut self, role: OscRelayRole)`                                                                                                                             | `src-tauri/src/services/osc/mod.rs`      | リレー動作ロールを更新する（Follower から Leader への自動昇格時など）                                   |
| `pub fn`        | `pub fn set_conflict(&mut self, config: OscConfig)`                                                                                                                                | `src-tauri/src/services/osc/mod.rs`      | 外部アプリとのポート競合状態を記録する                                                                  |
| `pub fn`        | `pub fn status( &self, latest_pose: Option<Pose>, last_received_at: Option<DateTime<Utc>>, ) -> OscStatus`                                                                         | `src-tauri/src/services/osc/mod.rs`      | 現在の OSC 受信ステータススナップショットを構築する                                                     |
| `pub fn`        | `pub fn generate_official_report_pdf(input: &PdfReportInput) -> Result<GeneratedPdf, ExplorerError>`                                                                               | `src-tauri/src/services/pdf_report.rs`   | A4 公文書スタイルの汎用オフライン PDF 1.4 バイト列を生成する（座標・`world_id` 非含有）                 |
| `pub fn`        | `pub fn create_local_report_archive( params: &LocalReportArchiveParams<'_>, ) -> Result<ReportRecordSummary, ExplorerError>`                                                       | `src-tauri/src/services/report_store.rs` | 生成済み PDF と座標非含有の控え JSON（任意でメタ除去済み写真）を新規フォルダへ保存する                  |
| `pub fn`        | `pub fn read_report_record(report_dir: &Path) -> Result<ReportRecord, ExplorerError>`                                                                                              | `src-tauri/src/services/report_store.rs` | 報告控えフォルダから `report_record.json` を読み込む                                                    |
| `pub fn`        | `pub fn list_report_records(base_dir: &Path) -> Result<Vec<ReportRecordSummary>, ExplorerError>`                                                                                   | `src-tauri/src/services/report_store.rs` | 指定ベースディレクトリ配下の全ローカル報告書控えを新しい順で一覧取得する                                |
| `pub fn`        | `pub fn validate_open_directory_in_roots( raw_path: &str, allowed_roots: &[PathBuf], ) -> Result<PathBuf, ExplorerError>`                                                          | `src-tauri/src/services/report_store.rs` | 指定した許可ベースディレクトリ配下にある非シンボリックリンク実ディレクトリかを厳格検証する              |
| `pub fn`        | `pub fn validate_open_pdf_in_roots( raw_path: &str, allowed_roots: &[PathBuf], ) -> Result<PathBuf, ExplorerError>`                                                                | `src-tauri/src/services/report_store.rs` | 指定した許可ベースディレクトリ配下にある非シンボリックリンク実 PDF ファイルかを厳格検証する             |
| `pub fn`        | `pub fn to_opener_path(canonical_path: &Path) -> PathBuf`                                                                                                                          | `src-tauri/src/services/report_store.rs` | OS 既定アプリ (`opener`) へ渡すためのパス形式へ変換する                                                 |
| `pub fn`        | `pub fn sanitize_name(raw: &str) -> String`                                                                                                                                        | `src-tauri/src/services/report_store.rs` | フォルダ名・ファイル名に使用できない文字とパストラバーサル要素を除去する                                |
| `pub fn`        | `pub fn parse_allowed_update_url(endpoint: &str) -> Result<Url, ExplorerError>`                                                                                                    | `src-tauri/src/services/updater.rs`      | 指定エンドポイント URL を検証し、公式リポジトリの `latest.json` のみ許可する                            |
| `pub fn`        | `pub async fn check_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateCheckInfo, ExplorerError>`                                                           | `src-tauri/src/services/updater.rs`      | 指定エンドポイントで最新アップデートの有無を確認する                                                    |
| `pub fn`        | `pub async fn install_update_with_endpoint( app: AppHandle, endpoint: String, expected_version: String, ) -> Result<UpdateInstallResult, ExplorerError>`                           | `src-tauri/src/services/updater.rs`      | 指定エンドポイントの更新を照合・ダウンロード完了後にバックグラウンド停止し適用する                      |
| `pub fn`        | `pub fn explorer_identity() -> AppIdentity`                                                                                                                                        | `src-tauri/src/services/vr_overlay.rs`   | Explorer 固有のアプリ識別情報を返す                                                                     |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                             | `src-tauri/src/services/vr_overlay.rs`   | 停止状態のオーバーレイサービスを生成する                                                                |
| `pub fn`        | `pub fn status(&self) -> OverlayRuntimeStatus`                                                                                                                                     | `src-tauri/src/services/vr_overlay.rs`   | 現在のランタイム状態スナップショットを返す（ロック外呼び出し用のクローンまたは待機状態を返す）          |
| `pub fn`        | `pub fn take_handle_for_stop(&mut self) -> Option<Arc<VrOverlayHandle>>`                                                                                                           | `src-tauri/src/services/vr_overlay.rs`   | 稼働セッションを停止状態へ遷移させてハンドルを取り出す（解放はロック外で行うこと）                      |
| `pub fn`        | `pub fn build_explorer_panel(state: &AppState) -> PanelSpec`                                                                                                                       | `src-tauri/src/services/vr_overlay.rs`   | 現在の `AppState` から簡略化された VR パネル定義を構築する                                              |
| `pub fn`        | `pub fn sync_overlay_panel(state: &AppState)`                                                                                                                                      | `src-tauri/src/services/vr_overlay.rs`   | オーバーレイが稼働中の場合、最新の `AppState` 内容をロック外でパネルへ即時反映する                      |
| `pub fn`        | `pub fn start_overlay( app: &AppHandle, state: &AppState, ui_config: OverlayUiConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                            | `src-tauri/src/services/vr_overlay.rs`   | VR オーバーレイを受動接続モードで開始する（`SteamVR` 未起動時は `toolkit-vr` 単一ワーカーで自動待機）   |
| `pub fn`        | `pub fn stop_overlay( app: &AppHandle, state: &AppState, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                                         | `src-tauri/src/services/vr_overlay.rs`   | 稼働中または待機中の VR オーバーレイをロック外で停止する                                                |
| `pub fn`        | `pub fn get_overlay_status(state: &AppState) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                                                       | `src-tauri/src/services/vr_overlay.rs`   | 現在の VR オーバーレイ稼働状態をロック外で取得する                                                      |
| `pub fn`        | `pub fn update_overlay_config( state: &AppState, ui_config: OverlayUiConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                     | `src-tauri/src/services/vr_overlay.rs`   | VR オーバーレイ設定を更新する（ホスト専用パス項目は保持し、稼働中はロック外で即時反映）                 |
| `pub fn`        | `pub fn render_overlay_preview( state: &AppState, ui_config: Option<OverlayUiConfig>, ) -> Result<String, ExplorerError>`                                                          | `src-tauri/src/services/vr_overlay.rs`   | VR パネルの現在表示をロック外で PNG Data URL としてレンダリングする                                     |
| `pub fn`        | `pub fn switch_overlay_peer(state: &AppState, target_app_id: String) -> Result<(), ExplorerError>`                                                                                 | `src-tauri/src/services/vr_overlay.rs`   | 同一手に競合する他アプリとのアクティブタブをロック外で切り替える                                        |
| `pub fn`        | `pub fn encode_png_data_url(png_bytes: &[u8]) -> String`                                                                                                                           | `src-tauri/src/services/vr_overlay.rs`   | PNG バイト列をフロントエンド `<img>` 用 Data URL へ変換する                                             |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                             | `src-tauri/src/services/watcher.rs`      | 停止状態の監視サービスを生成する                                                                        |
| `pub fn`        | `pub fn set_monitoring(&self, enabled: bool)`                                                                                                                                      | `src-tauri/src/services/watcher.rs`      | 監視 ON/OFF を切り替える（OFF 時はイベントをすべて無視）                                                |
| `pub fn`        | `pub fn is_monitoring(&self) -> bool`                                                                                                                                              | `src-tauri/src/services/watcher.rs`      | 現在監視が有効かどうかを返す                                                                            |
| `pub fn`        | `pub fn stop_watching(&mut self)`                                                                                                                                                  | `src-tauri/src/services/watcher.rs`      | フォルダ監視自体を停止する                                                                              |
| `pub fn`        | `pub fn list_vrchat_photos( watch_dir: &Path, limit: usize, ) -> Result<Vec<VrchatPhotoItem>, ExplorerError>`                                                                      | `src-tauri/src/services/watcher.rs`      | フラット保存と月別サブディレクトリ保存の双方を Read-Only 走査し、更新日時降順で一覧を返す               |
| `pub fn`        | `pub fn ensure_allowed_photo_path( photo_path: &Path, allowed_roots: &[PathBuf], ) -> Result<PathBuf, ExplorerError>`                                                              | `src-tauri/src/services/watcher.rs`      | 許可されたルートディレクトリ配下の画像ファイルであることを正規化パスで検証する                          |
| `pub fn`        | `pub fn read_photo_bytes_readonly(path: &Path) -> Result<Vec<u8>, ExplorerError>`                                                                                                  | `src-tauri/src/services/watcher.rs`      | Read-Only で画像ファイルバイト列を読み込む（サイズ上限・通常ファイル検証付き）                          |
| `pub fn`        | `pub fn read_photo_preview_data_url( photo_path: &Path, allowed_roots: &[PathBuf], max_edge: u32, ) -> Result<String, ExplorerError>`                                              | `src-tauri/src/services/watcher.rs`      | 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す                          |
| `pub fn`        | `pub fn reencode_clean_photo_bytes( raw: &[u8], ext_hint: &str, ) -> Result<(String, Vec<u8>), ExplorerError>`                                                                     | `src-tauri/src/services/watcher.rs`      | 画像バイト列をピクセルへデコードした上で、EXIF / XMP / PNG `tEXt`・`iTXt` 等のメタデータを              |
| `pub fn`        | `pub fn insert(&mut self, path: &Path, entry: CachedPhotoPose)`                                                                                                                    | `src-tauri/src/state.rs`                 | 写真パスに対する座標スナップショットをインメモリへ登録する                                              |
| `pub fn`        | `pub fn get(&self, path: &Path) -> Option<CachedPhotoPose>`                                                                                                                        | `src-tauri/src/state.rs`                 | 写真パスに対応するキャッシュエントリを取得する                                                          |
| `pub fn`        | `pub fn contains_pose(&self, path: &Path) -> bool`                                                                                                                                 | `src-tauri/src/state.rs`                 | 指定写真に有効な OSC 座標がキャッシュされているか判定する                                               |
| `pub fn`        | `pub fn cached_pose_count(&self) -> usize`                                                                                                                                         | `src-tauri/src/state.rs`                 | 実際に有効な座標（`pose.is_some()`）を保持している写真件数のみを返す                                    |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                             | `src-tauri/src/state.rs`                 | 初期状態のアプリケーション状態コンテナを生成する                                                        |

## 5. 品質メトリクス

### 800 行超ファイル警告

- なし（全モジュールが 800 行以下です）

### doc 未記載の公開要素

- なし（全公開要素に doc コメントが記載されています）

<!-- manual:start -->
<!-- ここにリポジトリ固有の設計メモや運用図を追記できます（再生成時に保持されます） -->
<!-- manual:end -->
