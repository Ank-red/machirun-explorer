# AGENTS.md — Machirun Explorer

## 1. 共通規約の参照

- `../ankred-handler-one/README/agents.md`（ローカル並列配置時のみ参照）
- `../ankred-handler-one/README/common.md`（ローカル並列配置時のみ参照）
- `../ankred-handler-one/README/web-svelte.md`（ローカル並列配置時のみ参照）
- `../ankred-handler-one/README/rust-tauri.md`（ローカル並列配置時のみ参照）

---

## 2. プロジェクト概要と構成方針

**Machirun Explorer** は、VRChat 向け汎用現地調査報告書 PDF 作成・Discord テキスト出力・地図閲覧（`@ankred/toolkit-machirun` 統合）・簡略 VR オーバーレイ（`toolkit-vr`）を提供するデスクトップアプリです（Public / `GPL-3.0-only`）。

- `README.md`: 利用者向け概要・使い方（アプリ内蔵ガイド兼用、見出しはビルド時に `shiftReadmeHeadings` で階層調整）
- 単一 DOM マウント・フォント: `index.html` に `div#app` を置かず `document.body` 直下へマウントし、`@fontsource-variable/noto-sans-jp` と `@fontsource/monaspace-neon`（`calt`・`tnum`・`tabular-nums`）を同梱する（外部フォント CDN 参照禁止）。
- 公式配布案内: 統合ポータル（`https://machirun.ank.red/download/explorer/`）へ集約し、旧単独配布サイト（`site/`）は持たない。

---

## 3. リポジトリ固有の境界制約・セキュリティ不変条件

- **座標非記載原則（ローカル出力・Discord テキスト）**: 生成するオフライン PDF・`report_record.json`・メタデータ除去済み控え写真・Discord 貼り付け用 Markdown テキストには、ワールド内部座標（`x, y, z, rx, ry, rz`）および `world_id` を一切含めない。
- **写真フォルダ完全 Read-Only**: VRChat スクリーンショットフォルダ内の元ファイルは移動・削除・リネーム・書き込みオープンせず、控え保存時のみピクセル再エンコードでメタデータを除去したコピーを別フォルダへ保存する。
- **ループバック限定 OSC とパス境界検証**:
  - OSC 受信はループバックアドレス（`127.0.0.1` / `::1`）限定の Read-Only とする。
  - `open_directory` / `open_report_pdf` では制御文字・相対パス・`..`・Windows デバイス／Verbatim プレフィックス・シンボリックリンク／リパースポイントを拒否し、`fs::canonicalize` 後の実パスが許可ベースディレクトリ配下であること（`open_report_pdf` は加えて拡張子 `.pdf` の通常ファイルであること）を検証する。
- **Public (`GPL-3.0-only`) 境界厳守**: Private リポジトリへ依存せず、暗号化アーカイブ（`age` 等）や非公開サーバー連携機能を持ち込まない。

---

## 4. 検証ゲート

- 整形・設定／CSS 自動ソート: `bun run fmt`
- 静的解析・型・Clippy・フォーマット検査: `bun run check`
- 単体テスト（TS / Rust）: `bun test` / `cargo test --manifest-path src-tauri/Cargo.toml --lib`
- 本番ビルド検証: `bun run build`
- UI 変更時は `chrome-devtools` MCP で PC（`1280×800`）・モバイル（`390×844`）・テーマ切替・コンソールエラー 0 件を実測確認すること。
