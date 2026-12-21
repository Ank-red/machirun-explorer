# ARCHITECTURE — machirun-explorer

> 本ドキュメントは `ank-architecture` により自動生成されます。手動追記は `<!-- manual:start -->` 〜 `<!-- manual:end -->` 内に記載してください。

## 1. 戦区サマリー & レイヤー別モジュール一覧

- 解析対象モジュール数: **48**
- 総行数: **9,828** 行
- 800 行超ファイル数: **0**
- doc 未記載の公開要素数: **0**

| レイヤー        | ファイル                                       | 行数 | 要約                                                                                         |
| :-------------- | :--------------------------------------------- | ---: | :------------------------------------------------------------------------------------------- |
| `dist-site`     | `dist-site/assets/index.B0p7qVPo.js`           |   60 | —                                                                                            |
| `scripts`       | `scripts/viteReadmeAssets.ts`                  |  180 | Vite ビルド時に README 内ローカル画像パスおよび相対リンクを解決する補助                      |
| `site`          | `site/site.ts`                                 |   14 | 公式ダウンロード＆使い方ガイドページのマウントエントリ                                       |
| `src`           | `src/app.d.ts`                                 |   13 | アプリ全体のグローバル型宣言（@ankred/toolkit-dev/env および BeerCSS）                       |
| `src/core`      | `src/core/changelog.ts`                        |  174 | コミット履歴のバージョン・カテゴリ別整形ヘルパー                                             |
| `src/core`      | `src/core/discordReport.ts`                    |  115 | Discord 貼り付け用 Markdown テキスト整形・コピーモジュール。                                 |
| `src/core`      | `src/core/mapData.ts`                          |  292 | —                                                                                            |
| `src/core`      | `src/core/osc.ts`                              |  182 | ローカルループバック OSC Read-Only 受信・座標フォーマットの Tauri IPC ラッパー。             |
| `src/core`      | `src/core/platform.ts`                         |   79 | 実行環境判定および安全な localStorage 永続化ヘルパー                                         |
| `src/core`      | `src/core/report.ts`                           |  306 | 現地調査報告書 PDF 作成・履歴一覧・テンプレート設定・調査中モード制御の Tauri IPC ラッパー。 |
| `src/core`      | `src/core/siteReleases.ts`                     |  409 | GitHub Releases 一覧 API エンドポイント                                                      |
| `src/core`      | `src/core/types.ts`                            |  479 | Machirun Explorer 共通ドメイン型定義（Rust models/mod.rs と 1:1 対応）。                     |
| `src/core`      | `src/core/updater.ts`                          |  410 | アプリケーション自動アップデートの確認・ダウンロード・適用サービス                           |
| `src/core`      | `src/core/vrOverlay.ts`                        |  446 | 簡略 VR オーバーレイ設定・起動制御・プレビュー描画の Tauri IPC ラッパー。                    |
| `src`           | `src/main.ts`                                  |   15 | Machirun Explorer フロントエンド起動エントリポイント（document.body 直下へマウント）。       |
| `src/states`    | `src/states/historyState.svelte.ts`            |   93 | ローカル報告書履歴一覧・PDF 閲覧・Discord テキストコピー状態管理クラス。                     |
| `src/states`    | `src/states/infoState.svelte.ts`               |  183 | ソフトウェア情報画面の状態管理・アップデート確認・変更履歴整形                               |
| `src/states`    | `src/states/mapState.svelte.ts`                |  250 | —                                                                                            |
| `src/states`    | `src/states/reportState.svelte.ts`             |  571 | セッション非依存の報告書作成・テンプレート設定・調査中モード・OSC 状態管理クラス。           |
| `src/states`    | `src/states/siteReleaseState.svelte.ts`        |  135 | 独立公式ダウンロード＆使い方ガイドページの状態管理                                           |
| `src/states`    | `src/states/updateState.svelte.ts`             |   89 | 自動アップデート確認・ダウンロード進捗・適用状態スライス                                     |
| `src/states`    | `src/states/vrOverlayState.svelte.ts`          |  266 | 簡略 VR オーバーレイ状態・設定同期・ライブプレビュー管理クラス。                             |
| `src/states`    | `src/states/windowState.svelte.ts`             |  106 | ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス。                         |
| `src-tauri`     | `src-tauri/build.rs`                           |    4 | —                                                                                            |
| `src-tauri/src` | `src-tauri/src/commands/mod.rs`                |    7 | Tauri コマンド窓口モジュール一覧。                                                           |
| `src-tauri/src` | `src-tauri/src/commands/osc.rs`                |   85 | ローカルループバック OSC Read-Only 受信制御の Tauri コマンド窓口。                           |
| `src-tauri/src` | `src-tauri/src/commands/survey.rs`             |  466 | 報告書作成・一覧取得・調査中モード切替・写真参照の Tauri コマンド窓口。                      |
| `src-tauri/src` | `src-tauri/src/commands/updater.rs`            |   24 | 自動アップデート確認・適用の Tauri コマンド窓口。                                            |
| `src-tauri/src` | `src-tauri/src/commands/vr_overlay.rs`         |   68 | VR オーバーレイ操作用の薄い Tauri コマンド窓口。                                             |
| `src-tauri/src` | `src-tauri/src/error.rs`                       |   73 | アプリケーション共通エラー型 ExplorerError 定義。                                            |
| `src-tauri/src` | `src-tauri/src/lib.rs`                         |   80 | Machirun Explorer Tauri v2 バックエンドライブラリエントリ。                                  |
| `src-tauri/src` | `src-tauri/src/main.rs`                        |    9 | Machirun Explorer デスクトップ実行バイナリエントリ。                                         |
| `src-tauri/src` | `src-tauri/src/models/mod.rs`                  |  577 | フロントエンド連携用 DTO およびドメインデータモデル定義（camelCase JSON 契約）。             |
| `src-tauri/src` | `src-tauri/src/services/mod.rs`                |    9 | バックエンド実処理サービスモジュール一覧。                                                   |
| `src-tauri/src` | `src-tauri/src/services/osc.rs`                |  298 | ローカルループバック限定の VRChat OSC Read-Only 受信サービス。                               |
| `src-tauri/src` | `src-tauri/src/services/pdf_report_canvas.rs`  |  241 | 汎用公文書 PDF 生成用の RGB キャンバスおよびフォントラスタライズ・折り返し描画キャッシュ。   |
| `src-tauri/src` | `src-tauri/src/services/pdf_report_tests.rs`   |  147 | 汎用公文書 PDF 生成サービスの単体テスト。                                                    |
| `src-tauri/src` | `src-tauri/src/services/pdf_report.rs`         |  683 | 汎用公文書 PDF レンダリングサービス（純 Rust オフライン生成）。                              |
| `src-tauri/src` | `src-tauri/src/services/report_store_tests.rs` |  147 | ローカル報告書控え保存・パス安全検証サービスの単体テスト。                                   |
| `src-tauri/src` | `src-tauri/src/services/report_store.rs`       |  313 | ローカル報告書控え保存・一覧取得・パス安全検証サービス。                                     |
| `src-tauri/src` | `src-tauri/src/services/updater.rs`            |  298 | ソフトウェア自動更新（tauri-plugin-updater）サービス。                                       |
| `src-tauri/src` | `src-tauri/src/services/vr_overlay.rs`         |  445 | Machirun Explorer 向け簡略 SteamVR / OpenVR オーバーレイ統合サービス。                       |
| `src-tauri/src` | `src-tauri/src/services/watcher_tests.rs`      |  101 | VRChat 写真フォルダ監視・メタデータ除去再エンコードサービスの単体テスト。                    |
| `src-tauri/src` | `src-tauri/src/services/watcher.rs`            |  552 | VRChat 写真フォルダの Read-Only 監視・一覧走査・メタデータ除去再エンコードサービス。         |
| `src-tauri/src` | `src-tauri/src/state.rs`                       |  164 | Tauri アプリケーション共有状態 AppState および写真座標インメモリキャッシュ定義。             |
| `root`          | `svelte.config.js`                             |    6 | —                                                                                            |
| `root`          | `vite.config.ts`                               |   83 | デスクトップアプリ本体向け Vite ビルド設定                                                   |
| `root`          | `vite.site.config.ts`                          |   81 | 公式ダウンロード＆使い方ページ向け Vite ビルド設定                                           |

## 2. モジュール依存関係図

モジュール数が 30 件を超えているため、レイヤー単位に集約して表示しています。

```mermaid
flowchart LR
  n_dist_site["dist-site (1)"]
  n_root["root (3)"]
  n_scripts["scripts (1)"]
  n_site["site (1)"]
  n_src["src (2)"]
  n_src_tauri["src-tauri (1)"]
  n_src_tauri_src["src-tauri/src (21)"]
  n_src_core["src/core (10)"]
  n_src_states["src/states (8)"]
  n_root --> n_scripts
  n_src_states --> n_src_core
```

## 3. 公開型・Discriminated Union・Rust 型カタログ

| 種別         | 型名                       | ファイル                                 | 説明                                                                                                   |
| :----------- | :------------------------- | :--------------------------------------- | :----------------------------------------------------------------------------------------------------- |
| `interface`  | `CommitItem`               | `src/core/changelog.ts`                  | 整形後のコミット表示アイテム                                                                           |
| `interface`  | `CategoryGroup`            | `src/core/changelog.ts`                  | カテゴリごとに分類されたコミットグループ                                                               |
| `interface`  | `ReleaseSection`           | `src/core/changelog.ts`                  | リリースバージョン単位のセクション                                                                     |
| `interface`  | `CategoryRule`             | `src/core/changelog.ts`                  | コミットプレフィックスと表示カテゴリの定義                                                             |
| `interface`  | `ParsedLocalGeoJsonResult` | `src/core/mapData.ts`                    | 道路グラフ構築時の結果型                                                                               |
| `interface`  | `ResolvedHitRouteEndpoint` | `src/core/mapData.ts`                    | 地物ヒットから経路探索の端点候補を解決した結果型                                                       |
| `type`       | `InstallerPlatform`        | `src/core/siteReleases.ts`               | 配布インストーラのプラットフォーム種別                                                                 |
| `interface`  | `SiteReleaseAsset`         | `src/core/siteReleases.ts`               | 検証済みの配布インストーラアセット情報                                                                 |
| `interface`  | `SiteReleaseEntry`         | `src/core/siteReleases.ts`               | 検証・整形済みのリリース情報                                                                           |
| `interface`  | `ParsedSiteReleases`       | `src/core/siteReleases.ts`               | GitHub Releases API 解析結果                                                                           |
| `interface`  | `SiteReleaseFetchResult`   | `src/core/siteReleases.ts`               | リリース取得結果                                                                                       |
| `interface`  | `ParsedSemver`             | `src/core/siteReleases.ts`               | SemVer 2.0 解析結果                                                                                    |
| `type`       | `AppMode`                  | `src/core/types.ts`                      | アプリケーションの表示タブ（report: 報告書 / map: 地図 / history: 履歴 / settings: 設定 / info: 情報） |
| `type`       | `UpdateChannel`            | `src/core/types.ts`                      | アップデートチャンネル識別子                                                                           |
| `type`       | `UpdateScope`              | `src/core/types.ts`                      | アップデート適用対象スコープ（同一メジャー更新 / 大型メジャー引き上げ）                                |
| `interface`  | `ReportTemplateSettings`   | `src/core/types.ts`                      | 汎用公文書 PDF テンプレート設定                                                                        |
| `interface`  | `ReportCoreFields`         | `src/core/types.ts`                      | 報告書メタデータの共通コア項目（座標は一切含めない）                                                   |
| `interface`  | `DiscordReportInput`       | `src/core/types.ts`                      | Discord 貼り付け用 Markdown 整形入力（座標非含有）                                                     |
| `interface`  | `CreateReportInput`        | `src/core/types.ts`                      | 「報告書作成」コマンド入力                                                                             |
| `interface`  | `ReportRecordSummary`      | `src/core/types.ts`                      | ローカル報告書一覧で扱う 1 件のサマリー（座標なし）                                                    |
| `interface`  | `CreateReportResult`       | `src/core/types.ts`                      | 「報告書作成」コマンド実行結果                                                                         |
| `interface`  | `DefaultPaths`             | `src/core/types.ts`                      | OS 標準ディレクトリから解決された既定パス情報                                                          |
| `interface`  | `SurveySettings`           | `src/core/types.ts`                      | ローカルに永続化するフォルダパス設定                                                                   |
| `interface`  | `VrchatPhotoItem`          | `src/core/types.ts`                      | VRChat 写真フォルダから検出・一覧取得した画像メタ情報（Read-Only・座標なし）                           |
| `interface`  | `PhotoDetectedEvent`       | `src/core/types.ts`                      | シャッター検知時のフロントエンド通知ペイロード（生座標は含めない）                                     |
| `interface`  | `Pose`                     | `src/core/types.ts`                      | カメラの空間座標・姿勢（VRChat OSC Read-Only 生値・インメモリ専用）                                    |
| `interface`  | `OscConfig`                | `src/core/types.ts`                      | OSC 受信の接続設定（ループバック限定・Read-Only）                                                      |
| `interface`  | `OscStatus`                | `src/core/types.ts`                      | バックエンドから取得する OSC 受信サービスの稼働ステータス                                              |
| `interface`  | `OscPoseEvent`             | `src/core/types.ts`                      | OSC 座標受信イベントのペイロード                                                                       |
| `interface`  | `SurveyStatus`             | `src/core/types.ts`                      | 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式                                       |
| `interface`  | `SurveyModeResult`         | `src/core/types.ts`                      | 調査中モード切替コマンドの実行結果                                                                     |
| `type`       | `HandSide`                 | `src/core/types.ts`                      | オーバーレイ装着対象の手                                                                               |
| `type`       | `MountPreset`              | `src/core/types.ts`                      | 外部オーバーレイとの干渉回避用マウントプリセット                                                       |
| `type`       | `CoexistenceMode`          | `src/core/types.ts`                      | 同一手に複数対応アプリが起動した際の競合調停モード                                                     |
| `type`       | `PanelPlacement`           | `src/core/types.ts`                      | パネルを置く場所（手首 / 視界に固定）                                                                  |
| `type`       | `ScreenSide`               | `src/core/types.ts`                      | 視界固定時にボタン群を置く側                                                                           |
| `type`       | `HudInfoPosition`          | `src/core/types.ts`                      | 視界固定時に情報欄を置く位置                                                                           |
| `type`       | `PointerHand`              | `src/core/types.ts`                      | 視界固定時にボタンを指して押す手                                                                       |
| `interface`  | `VrHeadLockedConfig`       | `src/core/types.ts`                      | 視界固定時の置き方と見た目の設定                                                                       |
| `interface`  | `VrCustomOffset`           | `src/core/types.ts`                      | マウント位置・角度の微調整オフセット                                                                   |
| `interface`  | `VrWatchGestureConfig`     | `src/core/types.ts`                      | 腕時計チラ見ジェスチャー判定パラメータ                                                                 |
| `interface`  | `VrTouchConfig`            | `src/core/types.ts`                      | タッチ・光線操作の判定パラメータ                                                                       |
| `interface`  | `VrOverlayConfig`          | `src/core/types.ts`                      | VR オーバーレイ動作設定                                                                                |
| `interface`  | `VrOverlayPeerInfo`        | `src/core/types.ts`                      | 同一手上の対応ピア情報                                                                                 |
| `interface`  | `VrOverlayStatus`          | `src/core/types.ts`                      | VR オーバーレイの現在ランタイム状態                                                                    |
| `interface`  | `AvailableUpdateInfo`      | `src/core/types.ts`                      | 利用可能なアップデート情報                                                                             |
| `interface`  | `UpdateCheckSummary`       | `src/core/types.ts`                      | 同一メジャー更新・大型アップデートの分離確認結果                                                       |
| `interface`  | `UpdateProgressEvent`      | `src/core/types.ts`                      | アップデートダウンロード進捗イベント                                                                   |
| `interface`  | `CommitEntry`              | `src/core/types.ts`                      | ビルド時に注入されるフラットコミット履歴の 1 件                                                        |
| `interface`  | `LicenseAttribution`       | `src/core/types.ts`                      | ライセンス帰属表示エントリ                                                                             |
| `interface`  | `SelectedUpdateEndpoints`  | `src/core/updater.ts`                    | GitHub Releases 一覧から抽出した同一メジャー／メジャー引き上げ別エンドポイント                         |
| `interface`  | `HistoryStateDeps`         | `src/states/historyState.svelte.ts`      | HistoryState が親状態と連携するためのコールバック群                                                    |
| `type`       | `SiteSection`              | `src/states/siteReleaseState.svelte.ts`  | 公式サイトのセクションタブ種別                                                                         |
| `interface`  | `UpdateStateDeps`          | `src/states/updateState.svelte.ts`       | UpdateState が親状態と連携するためのコールバック群                                                     |
| `interface`  | `VrOverlayStateDeps`       | `src/states/vrOverlayState.svelte.ts`    | VrOverlayState が外部状態と連携するためのコールバック群                                                |
| `pub enum`   | `ExplorerError`            | `src-tauri/src/error.rs`                 | Machirun Explorer 共通エラー型                                                                         |
| `pub struct` | `Pose`                     | `src-tauri/src/models/mod.rs`            | カメラの空間座標・姿勢（VRChat OSC Read-Only 生値・インメモリ保持のみ）                                |
| `pub struct` | `CachedPhotoPose`          | `src-tauri/src/models/mod.rs`            | シャッター検知時点でバックエンドのメモリ内にキャッシュする写真座標エントリ                             |
| `pub struct` | `VrchatPhotoItem`          | `src-tauri/src/models/mod.rs`            | VRChat 写真フォルダから検出・一覧取得した画像メタ情報（座標なし・Read-Only）                           |
| `pub struct` | `PhotoDetectedEvent`       | `src-tauri/src/models/mod.rs`            | シャッター検知時にフロントエンドへ通知するイベント（生座標は含めない）                                 |
| `pub struct` | `ReportTemplateSettings`   | `src-tauri/src/models/mod.rs`            | 汎用公文書 PDF テンプレート設定（組織名・宛先・文書表題・受付印ラベル・フッター名）                    |
| `pub struct` | `ReportCoreFields`         | `src-tauri/src/models/mod.rs`            | 報告書メタデータの共通コア項目（座標は一切含めない）                                                   |
| `pub struct` | `CreateReportInput`        | `src-tauri/src/models/mod.rs`            | 報告書作成コマンドの入力ペイロード（座標非含有）                                                       |
| `pub struct` | `ReportRecord`             | `src-tauri/src/models/mod.rs`            | ローカル控え JSON（report_record.json）へ保存する座標非含有レコード                                    |
| `pub struct` | `ReportRecordSummary`      | `src-tauri/src/models/mod.rs`            | ローカル報告書一覧で返すサマリー情報（座標情報なし）                                                   |
| `pub struct` | `CreateReportResult`       | `src-tauri/src/models/mod.rs`            | 「報告書作成」コマンド実行結果                                                                         |
| `pub struct` | `DefaultPaths`             | `src-tauri/src/models/mod.rs`            | OS 標準の既定フォルダパス情報                                                                          |
| `pub struct` | `OscConfig`                | `src-tauri/src/models/mod.rs`            | OSC 受信の接続設定（ループバック限定・Read-Only）                                                      |
| `pub struct` | `OscStatus`                | `src-tauri/src/models/mod.rs`            | フロントエンドへ返す OSC 受信サービスの稼働ステータス                                                  |
| `pub struct` | `OscPoseEvent`             | `src-tauri/src/models/mod.rs`            | OSC 座標受信時にフロントエンドへ通知するイベントペイロード                                             |
| `pub struct` | `SurveyStatus`             | `src-tauri/src/models/mod.rs`            | 現在の調査中モード・写真監視・キャッシュ件数・OSC ステータス一式                                       |
| `pub struct` | `SurveyModeResult`         | `src-tauri/src/models/mod.rs`            | 調査中モード切替コマンドの実行結果                                                                     |
| `pub struct` | `VrCustomOffset`           | `src-tauri/src/models/mod.rs`            | マウント位置・角度の微調整オフセット（toolkit_vr::CustomOffset 対応 DTO）                              |
| `pub struct` | `VrWatchGestureConfig`     | `src-tauri/src/models/mod.rs`            | 腕時計チラ見ジェスチャー判定パラメータ                                                                 |
| `pub struct` | `VrTouchConfig`            | `src-tauri/src/models/mod.rs`            | 反対側コントローラで指してトリガーで押す操作の判定パラメータ                                           |
| `pub struct` | `VrOverlayConfig`          | `src-tauri/src/models/mod.rs`            | VR オーバーレイ動作設定（toolkit_vr::OverlayConfig 相互変換 DTO）                                      |
| `pub struct` | `OscRunning`               | `src-tauri/src/services/osc.rs`          | 稼働中の OSC 受信タスクハンドル（停止時に UDP ソケットを確実に解放する）                               |
| `pub struct` | `OscService`               | `src-tauri/src/services/osc.rs`          | VRChat からの OSC 座標 Read-Only 受信および設定状態を管理するサービス                                  |
| `pub struct` | `PdfReportInput`           | `src-tauri/src/services/pdf_report.rs`   | オフライン PDF 生成用の公開入力（内部座標フィールドを持たない）                                        |
| `pub struct` | `GeneratedPdf`             | `src-tauri/src/services/pdf_report.rs`   | 生成済み PDF のメタ情報付きバイト列                                                                    |
| `pub struct` | `LocalReportArchiveParams` | `src-tauri/src/services/report_store.rs` | ローカル控え保存パラメータ（座標情報を含めない）                                                       |
| `pub struct` | `UpdateCheckInfo`          | `src-tauri/src/services/updater.rs`      | 自動更新チェックの結果情報                                                                             |
| `pub struct` | `UpdateProgressEvent`      | `src-tauri/src/services/updater.rs`      | 自動更新ダウンロード進捗イベントのペイロード                                                           |
| `pub struct` | `UpdateInstallResult`      | `src-tauri/src/services/updater.rs`      | 自動更新インストール実行後のクライアント側制御情報                                                     |
| `pub struct` | `VrOverlayService`         | `src-tauri/src/services/vr_overlay.rs`   | AppState 内に保持する VR オーバーレイ管理サービス                                                      |
| `pub struct` | `WatcherService`           | `src-tauri/src/services/watcher.rs`      | VRChat スクリーンショットフォルダの監視を担うサービス（完全に Read-Only）                              |
| `pub struct` | `PhotoPoseCache`           | `src-tauri/src/state.rs`                 | シャッター検知写真ごとの OSC 座標インメモリキャッシュ（ディスク保存禁止）                              |
| `pub struct` | `AppState`                 | `src-tauri/src/state.rs`                 | アプリケーション全体で共有する状態コンテナ                                                             |

## 4. 公開関数・Tauri コマンド仕様一覧

| 種別            | シグネチャ                                                                                                                                                                 | ファイル                                 | 説明                                                                                        |
| :-------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | :--------------------------------------- | :------------------------------------------------------------------------------------------ |
| `function`      | `export function rewriteReadmeHtmlLinks( html: string, repositoryUrl: string, branch: string = "prime", ): string`                                                         | `scripts/viteReadmeAssets.ts`            | README 変換済み HTML 内の相対ドキュメントリンク (./README/*.md, ./LICENSE 等) を            |
| `function`      | `export function readmeAssetsPlugin(projectRoot: string): Plugin`                                                                                                          | `scripts/viteReadmeAssets.ts`            | README/img/ 配下の画像ファイルを開発サーバー・プレビューサーバーで配信し、                  |
| `function`      | `export function parseCommitSubject(subject: string):`                                                                                                                     | `src/core/changelog.ts`                  | コミット 1 行メッセージからカテゴリキーと本文を抽出する                                     |
| `function`      | `export function groupCommitsByCategory( commits: CommitEntry[], ): CategoryGroup[]`                                                                                       | `src/core/changelog.ts`                  | コミット配列をカテゴリルール順にグルーピングする                                            |
| `function`      | `export function buildReleaseSections( rawCommits: CommitEntry[], ): ReleaseSection[]`                                                                                     | `src/core/changelog.ts`                  | ビルド時注入のフラット変更履歴をバージョン・カテゴリ単位のセクション配列へ整形する          |
| `function`      | `export function formatDiscordReport(input: DiscordReportInput): string`                                                                                                   | `src/core/discordReport.ts`              | 報告書の各項目から Discord 貼り付け用の整形済み Markdown テキストを生成する。               |
| `function`      | `export async function copyDiscordReport(text: string): Promise<boolean>`                                                                                                  | `src/core/discordReport.ts`              | 整形済み Markdown テキストをクリップボードへコピーする                                      |
| `function`      | `export function countDiscordChars(text: string): number`                                                                                                                  | `src/core/discordReport.ts`              | Discord テキストの文字数をコードポイント基準で数える                                        |
| `function`      | `export function parseLocalGeoJsonLayer( fileName: string, rawText: string, category: MapLayerCategory = "custom", ): ParsedLocalGeoJsonResult`                            | `src/core/mapData.ts`                    | ローカル選択された GeoJSON ファイル文字列を安全に検証し、表示用レイヤーへ変換する           |
| `function`      | `export function buildLocalRoadNetwork( layers: readonly MapLayerSource[], coordinateTransform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM, ):`                    | `src/core/mapData.ts`                    | 読み込み済みレイヤー群から道路グラフを構築し、経路探索用の候補一覧を返す                    |
| `function`      | `export function resolveRouteEndpointFromHit( hit: MapFeatureHit, layers: readonly MapLayerSource[], roadGraph: RoadGraph, coordinateTransform: WorldCoordinateTransform,` | `src/core/mapData.ts`                    | 選択した地物の最寄り道路ノード ID を解決し、候補一覧に未登録であれば追加した一覧を返す      |
| `function`      | `export function solveLocalRoute( graph: RoadGraph, startId: string, goalId: string, ): RoutePlan \| null`                                                                 | `src/core/mapData.ts`                    | 道路グラフ上で 2 点間の経路を探索する                                                       |
| `function`      | `export function poseToPositionSample( pose: Pose \| null, timestampMs: number = Date.now(), ): PositionSample \| null`                                                    | `src/core/mapData.ts`                    | OSC /usercamera/Pose 生値を @ankred/toolkit-machirun の PositionSample へ変換する           |
| `function`      | `export function poseToGeoCenter( pose: Pose, transform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM, ): GeoPoint`                                                  | `src/core/mapData.ts`                    | OSC 座標を現在変換パラメータで地理座標へ投影する                                            |
| `function`      | `export function boundsCenter(bounds: GeoBounds): GeoPoint`                                                                                                                | `src/core/mapData.ts`                    | 境界矩形の中心座標を算出する                                                                |
| `function`      | `export function extractFeatureRepresentativePoint( feature: MapFeature, ): GeoPoint \| null`                                                                              | `src/core/mapData.ts`                    | 道路ノード ID ではなく地物中心座標から最寄りノードを探すための座標抽出                      |
| `function`      | `export function compassLabelFromYaw(yawDeg: number \| undefined): string`                                                                                                 | `src/core/mapData.ts`                    | 角度（度）を 8 方位ラベル（N〜NW）へ変換する                                                |
| `function`      | `export function readStorageString(key: string, fallback: string): string;`                                                                                                | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む（既定値あり）                                     |
| `function`      | `export function readStorageString(key: string): string \| null;`                                                                                                          | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む（既定値なし）                                     |
| `function`      | `export function readStorageString( key: string, fallback: string \| null = null, ): string \| null`                                                                       | `src/core/platform.ts`                   | localStorage から文字列値を安全に読み込む                                                   |
| `function`      | `export function writeStorageString(key: string, value: string): void`                                                                                                     | `src/core/platform.ts`                   | localStorage へ文字列値を安全に書き込む                                                     |
| `function`      | `export function readStorageJson(key: string): unknown`                                                                                                                    | `src/core/platform.ts`                   | localStorage から JSON 値を安全に読み込む                                                   |
| `function`      | `export function writeStorageJson(key: string, value: unknown): void`                                                                                                      | `src/core/platform.ts`                   | localStorage へ JSON 値を安全に書き込む                                                     |
| `function`      | `export function normalizeTemplateSettings( raw: Partial<ReportTemplateSettings> \| null \| undefined, ): ReportTemplateSettings`                                          | `src/core/report.ts`                     | テンプレート設定項目から制御文字を取り除き最大長へ丸める                                    |
| `function`      | `export function validateReleaseDownloadUrl(rawUrl: string): string \| null`                                                                                               | `src/core/siteReleases.ts`               | ダウンロード URL が HTTPS かつ許可ホストであることを厳格検証する                            |
| `function`      | `export function classifyInstallerAsset( fileName: string, ): InstallerPlatform \| null`                                                                                   | `src/core/siteReleases.ts`               | アセットファイル名から配布インストーラ種別を判定する                                        |
| `function`      | `export function parseSemverTag(tag: string): ParsedSemver \| null`                                                                                                        | `src/core/siteReleases.ts`               | SemVer 2.0 形式のタグ文字列を構造化パースする                                               |
| `function`      | `export function compareReleaseSemver( tagA: string, tagB: string, publishedAtA?: string, publishedAtB?: string,`                                                          | `src/core/siteReleases.ts`               | 2 つのリリースタグを SemVer 2.0 優先・公開日時フォールバックで比較する                      |
| `function`      | `export function parseGitHubReleases(raw: unknown): ParsedSiteReleases`                                                                                                    | `src/core/siteReleases.ts`               | GitHub Releases API JSON から最新の安定版・プレリリース情報を抽出する                       |
| `function`      | `export function formatAssetSize(bytes: number): string`                                                                                                                   | `src/core/siteReleases.ts`               | バイトサイズを KB / MB 表記へ整形する                                                       |
| `function`      | `export function formatReleaseDate(iso: string): string`                                                                                                                   | `src/core/siteReleases.ts`               | ISO 8601 日時文字列を YYYY-MM-DD へ整形する                                                 |
| `function`      | `export async function fetchGitHubReleases( fetchImpl: typeof fetch = fetch, ): Promise<SiteReleaseFetchResult>`                                                           | `src/core/siteReleases.ts`               | GitHub Releases API から最新リリース情報を単発リクエストで取得する                          |
| `function`      | `export function classifyVersionUpgrade( currentVersion: string, candidateVersion: string, ): UpdateScope \| null`                                                         | `src/core/updater.ts`                    | 現在バージョンと候補バージョンを比較し更新スコープを分類する                                |
| `function`      | `export function selectUpdateEndpointsFromReleases( rawReleases: unknown, channel: UpdateChannel, currentVersion: string, ): SelectedUpdateEndpoints`                      | `src/core/updater.ts`                    | GitHub Releases 一覧 JSON から同一メジャー優先／大型更新エンドポイントを分離解決する        |
| `tauri-command` | `pub async fn start_osc( app: AppHandle, state: State<'_, AppState>, config: OscConfig, ) -> Result<OscStatus, ExplorerError>`                                             | `src-tauri/src/commands/osc.rs`          | 指定設定で VRChat OSC の UDP 受信を開始（または再起動）する                                 |
| `pub fn`        | `pub async fn start_osc_internal( app: &AppHandle, state: &AppState, config: OscConfig, ) -> Result<OscStatus, ExplorerError>`                                             | `src-tauri/src/commands/osc.rs`          | デスクトップ・VR オーバーレイ共通の OSC 受信開始処理                                        |
| `tauri-command` | `pub async fn stop_osc(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError>`                                                                                    | `src-tauri/src/commands/osc.rs`          | VRChat OSC の UDP 受信を停止し、受信ポートを解放する                                        |
| `pub fn`        | `pub async fn stop_osc_internal(state: &AppState) -> Result<OscStatus, ExplorerError>`                                                                                     | `src-tauri/src/commands/osc.rs`          | デスクトップ・VR オーバーレイ共通の OSC 受信停止処理                                        |
| `tauri-command` | `pub fn get_osc_status(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError>`                                                                                    | `src-tauri/src/commands/osc.rs`          | 現在の OSC 受信ステータスと最新座標を取得する                                               |
| `tauri-command` | `pub fn get_default_paths(app: AppHandle) -> DefaultPaths`                                                                                                                 | `src-tauri/src/commands/survey.rs`       | OS 標準の既定フォルダパス（報告書保存先・VRChat スクリーンショット監視先）を返す            |
| `tauri-command` | `pub fn open_directory(app: AppHandle, path: String) -> Result<(), ExplorerError>`                                                                                         | `src-tauri/src/commands/survey.rs`       | 指定した実在フォルダまたは実在 PDF ファイルを OS の既定アプリで開く                         |
| `pub fn`        | `pub fn resolve_default_vrchat_watch_dir(app: &AppHandle) -> PathBuf`                                                                                                      | `src-tauri/src/commands/survey.rs`       | OS に応じた VRChat スクリーンショット既定フォルダを解決する                                 |
| `pub fn`        | `pub fn resolve_explorer_data_root(app: &AppHandle) -> PathBuf`                                                                                                            | `src-tauri/src/commands/survey.rs`       | OS に応じた Explorer データ保存ルートディレクトリを解決する                                 |
| `tauri-command` | `pub fn get_survey_status(state: State<'_, AppState>) -> Result<SurveyStatus, ExplorerError>`                                                                              | `src-tauri/src/commands/survey.rs`       | 現在の調査中モード・写真監視・キャッシュ件数・OSC 状態を一括取得する                        |
| `tauri-command` | `pub async fn set_survey_mode( app: AppHandle, state: State<'_, AppState>, enabled: bool, watch_dir: Option<String>,`                                                      | `src-tauri/src/commands/survey.rs`       | 調査中モード ON/OFF（VRChat 写真監視と OSC 受信の有効／無効スイッチ）を切り替える           |
| `pub fn`        | `pub async fn apply_survey_mode_internal( app: &AppHandle, state: &AppState, enabled: bool, watch_dir: Option<String>,`                                                    | `src-tauri/src/commands/survey.rs`       | デスクトップ・VR オーバーレイ双方から共有する調査中モード切替の実処理                       |
| `tauri-command` | `pub async fn list_vrchat_photos( app: AppHandle, state: State<'_, AppState>, watch_dir: Option<String>, limit: Option<usize>,`                                            | `src-tauri/src/commands/survey.rs`       | VRChat 写真フォルダを Read-Only 走査して一覧を返す                                          |
| `tauri-command` | `pub async fn get_photo_preview( app: AppHandle, state: State<'_, AppState>, photo_path: String, watch_dir: Option<String>,`                                               | `src-tauri/src/commands/survey.rs`       | 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す              |
| `tauri-command` | `pub async fn create_report( app: AppHandle, state: State<'_, AppState>, input: CreateReportInput, ) -> Result<CreateReportResult, ExplorerError>`                         | `src-tauri/src/commands/survey.rs`       | セッション非依存で「報告書作成」（汎用公文書 PDF ＋ 座標非含有控え記録）を実行する          |
| `tauri-command` | `pub async fn list_local_reports( app: AppHandle, reports_base_dir: Option<String>, ) -> Result<Vec<ReportRecordSummary>, ExplorerError>`                                  | `src-tauri/src/commands/survey.rs`       | 指定ディレクトリ配下のローカル報告書控え一覧を新しい順で返す                                |
| `tauri-command` | `pub async fn check_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateCheckInfo, ExplorerError>`                                                   | `src-tauri/src/commands/updater.rs`      | 指定エンドポイントで更新を確認する                                                          |
| `tauri-command` | `pub async fn install_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateInstallResult, ExplorerError>`                                             | `src-tauri/src/commands/updater.rs`      | 指定エンドポイントの更新をダウンロードして適用する                                          |
| `tauri-command` | `pub fn start_vr_overlay( app: AppHandle, state: State<'_, AppState>, config: VrOverlayConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                           | `src-tauri/src/commands/vr_overlay.rs`   | SteamVR / OpenVR オーバーレイを開始する                                                     |
| `tauri-command` | `pub fn stop_vr_overlay( app: AppHandle, state: State<'_, AppState>, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                     | `src-tauri/src/commands/vr_overlay.rs`   | 稼働中の VR オーバーレイを停止する                                                          |
| `tauri-command` | `pub fn get_vr_overlay_status( state: State<'_, AppState>, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                               | `src-tauri/src/commands/vr_overlay.rs`   | 現在の VR オーバーレイ稼働状態を取得する                                                    |
| `tauri-command` | `pub fn update_vr_overlay_config( state: State<'_, AppState>, config: VrOverlayConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                   | `src-tauri/src/commands/vr_overlay.rs`   | VR オーバーレイの動作設定を更新する（稼働中は即時反映）                                     |
| `tauri-command` | `pub fn render_vr_overlay_preview( state: State<'_, AppState>, config: Option<VrOverlayConfig>, ) -> Result<String, ExplorerError>`                                        | `src-tauri/src/commands/vr_overlay.rs`   | VR パネルの現在表示を PNG Data URL としてレンダリングして返す                               |
| `tauri-command` | `pub fn switch_vr_overlay_peer( state: State<'_, AppState>, target_app_id: String, ) -> Result<(), ExplorerError>`                                                         | `src-tauri/src/commands/vr_overlay.rs`   | 同一手に競合する他アプリとのアクティブタブを切り替える                                      |
| `pub fn`        | `pub fn run()`                                                                                                                                                             | `src-tauri/src/lib.rs`                   | Tauri アプリケーションを初期化して起動する                                                  |
| `pub fn`        | `pub fn sanitized(&self) -> Self`                                                                                                                                          | `src-tauri/src/models/mod.rs`            | 各テンプレート項目から制御文字を除去し、表示上限文字数へ安全に丸める                        |
| `pub fn`        | `pub fn from_toolkit(src: &toolkit_vr::OverlayConfig) -> Self`                                                                                                             | `src-tauri/src/models/mod.rs`            | toolkit_vr::OverlayConfig から DTO を構築する                                               |
| `pub fn`        | `pub fn to_toolkit(&self) -> toolkit_vr::OverlayConfig`                                                                                                                    | `src-tauri/src/models/mod.rs`            | toolkit_vr::OverlayConfig へ変換する                                                        |
| `pub fn`        | `pub fn is_finished(&self) -> bool`                                                                                                                                        | `src-tauri/src/services/osc.rs`          | 受信タスクが終了済みかどうかを返す                                                          |
| `pub fn`        | `pub async fn stop(self)`                                                                                                                                                  | `src-tauri/src/services/osc.rs`          | 受信ループへ停止を通知し、UDP ソケットが解放されるまで待機する                              |
| `pub fn`        | `pub fn signal_stop(self)`                                                                                                                                                 | `src-tauri/src/services/osc.rs`          | 非同期待機なしで即座に停止シグナルを送信しタスクを中断する（アプリ終了時用）                |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                     | `src-tauri/src/services/osc.rs`          | 既定設定（127.0.0.1 / 受信 9001）でサービスを生成する                                       |
| `pub fn`        | `pub fn config(&self) -> OscConfig`                                                                                                                                        | `src-tauri/src/services/osc.rs`          | 現在の OSC 設定を返す                                                                       |
| `pub fn`        | `pub fn is_listening(&self) -> bool`                                                                                                                                       | `src-tauri/src/services/osc.rs`          | OSC 受信ループが稼働中かどうかを返す                                                        |
| `pub fn`        | `pub fn take_running(&mut self) -> Option<OscRunning>`                                                                                                                     | `src-tauri/src/services/osc.rs`          | 稼働中ハンドルを取り出す（ロック外で非同期停止させるため）                                  |
| `pub fn`        | `pub fn set_running(&mut self, config: OscConfig, running: OscRunning)`                                                                                                    | `src-tauri/src/services/osc.rs`          | 稼働中ハンドルと適用済み設定を登録する                                                      |
| `pub fn`        | `pub fn status( &self, latest_pose: Option<Pose>, last_received_at: Option<DateTime<Utc>>, ) -> OscStatus`                                                                 | `src-tauri/src/services/osc.rs`          | 現在の稼働ステータススナップショットを構築する                                              |
| `pub fn`        | `pub fn validate_osc_config(config: OscConfig) -> Result<OscConfig, ExplorerError>`                                                                                        | `src-tauri/src/services/osc.rs`          | OSC 接続設定を検証・正規化する（ループバックアドレスのみ許可）                              |
| `pub fn`        | `pub fn generate_official_report_pdf(input: &PdfReportInput) -> Result<GeneratedPdf, ExplorerError>`                                                                       | `src-tauri/src/services/pdf_report.rs`   | A4 公文書スタイルの汎用オフライン PDF 1.4 バイト列を生成する（座標・world_id 非含有）       |
| `pub fn`        | `pub fn create_local_report_archive( params: &LocalReportArchiveParams<'_>, ) -> Result<ReportRecordSummary, ExplorerError>`                                               | `src-tauri/src/services/report_store.rs` | 生成済み PDF と座標非含有の控え JSON（任意でメタ除去済み写真）を新規フォルダへ保存する      |
| `pub fn`        | `pub fn read_report_record(report_dir: &Path) -> Result<ReportRecord, ExplorerError>`                                                                                      | `src-tauri/src/services/report_store.rs` | 報告控えフォルダから report_record.json を読み込む                                          |
| `pub fn`        | `pub fn list_report_records(base_dir: &Path) -> Result<Vec<ReportRecordSummary>, ExplorerError>`                                                                           | `src-tauri/src/services/report_store.rs` | 指定ベースディレクトリ配下の全ローカル報告書控えを新しい順で一覧取得する                    |
| `pub fn`        | `pub fn validate_open_target(raw_path: &str) -> Result<PathBuf, ExplorerError>`                                                                                            | `src-tauri/src/services/report_store.rs` | OS 既定アプリで開く対象パスを検証する（シンボリックリンク・..・任意実行ファイル起動を拒否） |
| `pub fn`        | `pub fn sanitize_name(raw: &str) -> String`                                                                                                                                | `src-tauri/src/services/report_store.rs` | フォルダ名・ファイル名に使用できない文字とパストラバーサル要素を除去する                    |
| `pub fn`        | `pub fn parse_allowed_update_url(endpoint: &str) -> Result<Url, ExplorerError>`                                                                                            | `src-tauri/src/services/updater.rs`      | 指定エンドポイント URL をパースし、公式リポジトリの latest.json であることを厳格検証する    |
| `pub fn`        | `pub async fn check_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateCheckInfo, ExplorerError>`                                                   | `src-tauri/src/services/updater.rs`      | 指定エンドポイントで最新アップデートの有無を確認する                                        |
| `pub fn`        | `pub async fn install_update_with_endpoint( app: AppHandle, endpoint: String, ) -> Result<UpdateInstallResult, ExplorerError>`                                             | `src-tauri/src/services/updater.rs`      | 指定エンドポイントのアップデートをダウンロード・インストールし進捗イベントを送出する        |
| `pub fn`        | `pub fn explorer_identity() -> AppIdentity`                                                                                                                                | `src-tauri/src/services/vr_overlay.rs`   | Explorer 固有のアプリ識別情報                                                               |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                     | `src-tauri/src/services/vr_overlay.rs`   | 停止状態のオーバーレイサービスを生成する                                                    |
| `pub fn`        | `pub fn config(&self) -> VrOverlayConfig`                                                                                                                                  | `src-tauri/src/services/vr_overlay.rs`   | 現在保持しているオーバーレイ設定を返す                                                      |
| `pub fn`        | `pub fn set_config(&mut self, config: VrOverlayConfig)`                                                                                                                    | `src-tauri/src/services/vr_overlay.rs`   | 設定のみを更新する                                                                          |
| `pub fn`        | `pub fn status(&self) -> OverlayRuntimeStatus`                                                                                                                             | `src-tauri/src/services/vr_overlay.rs`   | 現在のランタイム状態スナップショットを返す                                                  |
| `pub fn`        | `pub fn is_running(&self) -> bool`                                                                                                                                         | `src-tauri/src/services/vr_overlay.rs`   | オーバーレイが現在稼働中かどうかを返す                                                      |
| `pub fn`        | `pub fn take_handle(&mut self) -> Option<VrOverlayHandle>`                                                                                                                 | `src-tauri/src/services/vr_overlay.rs`   | 稼働中ハンドルを取り出す                                                                    |
| `pub fn`        | `pub fn set_running(&mut self, config: VrOverlayConfig, handle: VrOverlayHandle)`                                                                                          | `src-tauri/src/services/vr_overlay.rs`   | 稼働中ハンドルと適用設定を登録する                                                          |
| `pub fn`        | `pub fn update_panel_if_running(&self, spec: PanelSpec)`                                                                                                                   | `src-tauri/src/services/vr_overlay.rs`   | 稼働中であればパネル描画内容を差し替える                                                    |
| `pub fn`        | `pub fn update_config( &mut self, config: VrOverlayConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                               | `src-tauri/src/services/vr_overlay.rs`   | 設定を保存し、稼働中であれば即時反映する                                                    |
| `pub fn`        | `pub fn switch_active_peer(&self, target_app_id: String) -> Result<(), ExplorerError>`                                                                                     | `src-tauri/src/services/vr_overlay.rs`   | 同一手上のアクティブピアを切り替える                                                        |
| `pub fn`        | `pub fn render_preview_png( &self, fallback_spec: &PanelSpec, config_override: Option<VrOverlayConfig>, ) -> Result<Vec<u8>, ExplorerError>`                               | `src-tauri/src/services/vr_overlay.rs`   | デスクトップ UI プレビュー用の PNG バイト列を生成する                                       |
| `pub fn`        | `pub fn build_explorer_panel(state: &AppState) -> PanelSpec`                                                                                                               | `src-tauri/src/services/vr_overlay.rs`   | 現在の AppState から簡略化された VR パネル定義を構築する                                    |
| `pub fn`        | `pub fn sync_overlay_panel(state: &AppState)`                                                                                                                              | `src-tauri/src/services/vr_overlay.rs`   | オーバーレイが稼働中の場合、最新の AppState 内容をパネルへ即時反映する                      |
| `pub fn`        | `pub fn start_overlay( app: &AppHandle, state: &AppState, config: VrOverlayConfig, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                       | `src-tauri/src/services/vr_overlay.rs`   | VR オーバーレイワーカースレッドを起動する                                                   |
| `pub fn`        | `pub fn stop_overlay( app: &AppHandle, state: &AppState, ) -> Result<OverlayRuntimeStatus, ExplorerError>`                                                                 | `src-tauri/src/services/vr_overlay.rs`   | VR オーバーレイを停止する                                                                   |
| `pub fn`        | `pub fn encode_png_data_url(png_bytes: &[u8]) -> String`                                                                                                                   | `src-tauri/src/services/vr_overlay.rs`   | PNG バイト列をフロントエンド <img> 用 Data URL へ変換する                                   |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                     | `src-tauri/src/services/watcher.rs`      | 停止状態の監視サービスを生成する                                                            |
| `pub fn`        | `pub fn set_monitoring(&self, enabled: bool)`                                                                                                                              | `src-tauri/src/services/watcher.rs`      | 監視 ON/OFF を切り替える（OFF 時はイベントをすべて無視）                                    |
| `pub fn`        | `pub fn is_monitoring(&self) -> bool`                                                                                                                                      | `src-tauri/src/services/watcher.rs`      | 現在監視が有効かどうかを返す                                                                |
| `pub fn`        | `pub fn stop_watching(&mut self)`                                                                                                                                          | `src-tauri/src/services/watcher.rs`      | フォルダ監視自体を停止する                                                                  |
| `pub fn`        | `pub fn list_vrchat_photos( watch_dir: &Path, limit: usize, ) -> Result<Vec<VrchatPhotoItem>, ExplorerError>`                                                              | `src-tauri/src/services/watcher.rs`      | フラット保存と月別サブディレクトリ保存の双方を Read-Only 走査し、更新日時降順で一覧を返す   |
| `pub fn`        | `pub fn ensure_allowed_photo_path( photo_path: &Path, allowed_roots: &[PathBuf], ) -> Result<PathBuf, ExplorerError>`                                                      | `src-tauri/src/services/watcher.rs`      | 許可されたルートディレクトリ配下の画像ファイルであることを正規化パスで検証する              |
| `pub fn`        | `pub fn read_photo_bytes_readonly(path: &Path) -> Result<Vec<u8>, ExplorerError>`                                                                                          | `src-tauri/src/services/watcher.rs`      | Read-Only で画像ファイルバイト列を読み込む（サイズ上限・通常ファイル検証付き）              |
| `pub fn`        | `pub fn read_photo_preview_data_url( photo_path: &Path, allowed_roots: &[PathBuf], max_edge: u32, ) -> Result<String, ExplorerError>`                                      | `src-tauri/src/services/watcher.rs`      | 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す              |
| `pub fn`        | `pub fn reencode_clean_photo_bytes( raw: &[u8], ext_hint: &str, ) -> Result<(String, Vec<u8>), ExplorerError>`                                                             | `src-tauri/src/services/watcher.rs`      | 画像バイト列をピクセルへデコードした上で、EXIF / XMP / PNG tEXt・iTXt 等のメタデータを      |
| `pub fn`        | `pub fn insert(&mut self, path: &Path, entry: CachedPhotoPose)`                                                                                                            | `src-tauri/src/state.rs`                 | 写真パスに対する座標スナップショットをインメモリへ登録する                                  |
| `pub fn`        | `pub fn get(&self, path: &Path) -> Option<CachedPhotoPose>`                                                                                                                | `src-tauri/src/state.rs`                 | 写真パスに対応するキャッシュエントリを取得する                                              |
| `pub fn`        | `pub fn contains_pose(&self, path: &Path) -> bool`                                                                                                                         | `src-tauri/src/state.rs`                 | 指定写真に有効な OSC 座標がキャッシュされているか判定する                                   |
| `pub fn`        | `pub fn cached_pose_count(&self) -> usize`                                                                                                                                 | `src-tauri/src/state.rs`                 | 実際に有効な座標（pose.is_some()）を保持している写真件数のみを返す                          |
| `pub fn`        | `pub fn new() -> Self`                                                                                                                                                     | `src-tauri/src/state.rs`                 | 初期状態のアプリケーション状態コンテナを生成する                                            |

## 5. 品質メトリクス

### 800 行超ファイル警告

- なし（全モジュールが 800 行以下です）

### doc 未記載の公開要素

- なし（全公開要素に doc コメントが記載されています）

<!-- manual:start -->
<!-- ここにリポジトリ固有の設計メモや運用図を追記できます（再生成時に保持されます） -->
<!-- manual:end -->
