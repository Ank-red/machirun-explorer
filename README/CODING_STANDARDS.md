# コーディング規約 — Machirun Explorer

## 共通原則

- 応答・コードコメント・JSDoc / Rustdoc・ドキュメントは日本語で記述する。
- 外部 Linter / Formatter（ESLint / Biome / Prettier 等）は導入せず、`bun check` / `bun fmt` / `cargo fmt` / `cargo clippy` を用いる。
- 本体 TS / Svelte は 400〜600 行目安（上限 800 行）、Rust 本体は 600〜800 行目安で責務分割する。

## フロントエンド（Svelte 5 / TypeScript / BeerCSS）

- 単方向依存: `App.svelte` → `src/views/` → `src/components/` → `src/states/` → `src/core/`
- 相対 `.ts` インポートには `.ts` 拡張子を明示し、型インポートは `import type { ... }` を用いる。
- ファイル内宣言順序: ① 外部/標準 import → ② `import type` → ③ 定数 → ④ 型定義 → ⑤ 公開関数/クラス → ⑥ 内部補助関数
- `$state` Proxy を `structuredClone()`・Tauri IPC 等へ渡す際は必ず `$state.snapshot()` を経由する。
- 実行環境判定 `IS_TAURI` は `src/core/platform.ts` へ集約する。
- **単一 DOM・マウント・アクセシビリティ**: `index.html` に `div#app` を置かず `src/main.ts` で `document.body` 直下へマウントする。ヘッダー／ナビゲーションは単一 DOM 構成とし、デスクトップ／モバイル別の二重ツリーを作らない。見出し階層（`h1` → `h2` → `h3` → `h4`）に飛び越しを設けない（`SettingsDialog` 埋め込みカードは見出しを `h4` とし、README HTML はビルド時に `shiftReadmeHeadings` で階層調整する）。`src/app.css` で `:focus-visible` フォーカスリングと `@media (prefers-reduced-motion: reduce)` を常時提供する。
- **フォント・数値整列・外部 CDN 禁止**: UI 本文は `@fontsource-variable/noto-sans-jp`（`Noto Sans JP Variable` 単体、非 Variable 版は同梱しない）とし、バージョン・座標・日時・件数・コード・数値入力欄には `@fontsource/monaspace-neon`（`calt`・`tnum`・`tabular-nums`）を適用する。BeerCSS 同梱 CSS の CDN フォールバックと未使用フォントは `scripts/viteBeercssFonts.ts` で除去し、外部フォント CDN へ依存しない。
- **キーボードショートカット統一**: グローバル判定は `src/core/keyboard.ts` の純粋関数へ集約し、`Ctrl+,` / `Meta+,`（設定開閉）・`/`（検索入力欄フォーカス、入力欄フォーカス中と IME 変換中は除外）・`Escape`（ドロップダウン → 設定ダイアログ → 地図詳細パネルの優先順で閉じる）を提供する。

## 共通 MPL-2.0 基盤

本リポジトリ（`GPL-3.0-only`）が利用する以下の共通基盤は `MPL-2.0` ライセンスで分離管理されている。

- `@ankred/toolkit-ui`: タイトルバー（`BarTitle`）・設定ダイアログ（`SettingsDialog`）・ソフトウェア情報パネル（`SettingsAboutPanel`）・スクロールシェル基盤
- `@ankred/toolkit-machirun`: 地図キャンバス・背景切替・境界制限・レイヤー検証・経路探索・自動方位補正付き位置追跡基盤
- `toolkit-vr`: SteamVR / OpenVR オーバーレイ描画・コントローラ操作・複数アプリ競合調停クレート

## バックエンド（Rust / Tauri v2）

- `commands/` は薄い窓口に徹し、実処理を `services/`、DTO を `models/`、共通エラーを `error.rs`（`ExplorerError`）に分離する。
- 座標・`world_id` はメモリ上のみに保持し、`report.pdf`・`report_record.json`・控え写真・Discord テキストへ絶対に出力しない。
- VRChat 写真フォルダへの書き込み・移動・削除を行わない（完全 Read-Only）。
- OSC はループバック限定（`127.0.0.1` / `::1`）の Read-Only 受信のみとする。
- **`open_directory` / `open_report_pdf` セキュリティ不変条件**:
  - 制御文字・空文字列・相対パス・`..`（親ディレクトリ参照）・Windows デバイス／Verbatim プレフィックスおよびコロンを含むパスを拒否する。
  - `fs::symlink_metadata` により、対象自身・許可ルート自身・許可ルート配下の祖先コンポーネントのいずれかがシンボリックリンクまたは Windows リパースポイント（ジャンクション等）である場合は拒否する。
  - `fs::canonicalize` 後の実パスが許可ベースディレクトリ配下であることを検証し、`open_report_pdf` は加えて拡張子 `.pdf` の通常ファイルのみ許可する。
  - Windows で `opener` へ渡す際は `to_opener_path` で Verbatim プレフィックスを解除して Shell 互換性を確保する。

## Public (`GPL-3.0-only`) 境界

- Private リポジトリへの依存・リンク・秘密情報の混入を禁止する。
- ワークスペース並列配置前提の文書言及（`../ankred-handler-one/...`）はインラインコード表記とする。
