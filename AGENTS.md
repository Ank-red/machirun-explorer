# AGENTS.md — Machirun Explorer

## 1. 共通規約の参照（作業開始前に必読）

本リポジトリでは、ワークスペース先頭の共通フォルダ `ankred-handler-one`（ローカル並列配置時のみ参照）の以下ルールを適用する。
※個別ルールと競合する場合は、本ファイルおよび本リポジトリ内の仕様書を優先する。

- 行動・運用ルール: `../ankred-handler-one/COMMON_AGENTS.md`（ローカル並列配置時のみ参照）
- 共通コーディング規約: `../ankred-handler-one/standards/common.md`（ローカル並列配置時のみ参照）
- 適用スタック規約:
  - `../ankred-handler-one/standards/stack-svelte-ts.md`（ローカル並列配置時のみ参照）
  - `../ankred-handler-one/standards/stack-rust-tauri.md`（ローカル並列配置時のみ参照）

※単体リポジトリのみを開いており `../ankred-handler-one/` が存在しない場合は、本ファイル・[`README/DEVELOPMENT.md`](./README/DEVELOPMENT.md)・[`README/CODING_STANDARDS.md`](./README/CODING_STANDARDS.md) に従って作業すること。

## 2. プロジェクト概要・開発運用

**Machirun Explorer** は、VRChat 向け汎用現地調査報告書 PDF 作成・Discord テキスト出力・地図閲覧（`@ankred/toolkit-machirun` 統合）・簡略 VR オーバーレイ（`toolkit-vr`）を提供するオープンソース（`GPL-3.0-only`）デスクトップアプリである。

主要ドキュメント：

- エンドユーザー向け概要・使い方（アプリ内蔵ガイド兼用）: [`README.md`](./README.md)
- 開発手順・ビルド・検証・リリース運用: [`README/DEVELOPMENT.md`](./README/DEVELOPMENT.md)
- 固有コーディング規約: [`README/CODING_STANDARDS.md`](./README/CODING_STANDARDS.md)
- 構成仕様書: [`README/ARCHITECTURE.md`](./README/ARCHITECTURE.md)
- 更新履歴: [`README/CHANGELOG.md`](./README/CHANGELOG.md)
- ライセンス: [GNU General Public License v3.0 (`GPL-3.0-only`)](./LICENSE)

### ブランチ・PR・コミット運用

- **`develop` 統合 → `prime` PR 原則**: `prime` への直接コミット・直接 push を禁止し、開発・修正は `develop` へ集約して全検証ゲート通過後に `develop` → `prime` の Pull Request を発行する。
- **LTS ブランチ**: 旧メジャーの LTS 保守を行う場合は保護ブランチ `lts/v<MAJOR>`（サポート終了時に削除）を用いる。
- **コミット・リリース**: 接頭辞は `Add:` / `Change:` / `Fix:` / `Remove:` / `Dev:` の 5 種のみとし、前 4 種の 1 行目には関数名・ファイル名・技術専門用語を書かない。バージョン更新（`bun run release`）は開発者の承認に基づいて実施する。
- **ランタイム・ツール**: フロントエンドスクリプトは `bun --bun` 経由で実行し、外部 Linter / Formatter は導入しない。

## 3. リポジトリ固有の境界制約・不変条件

- **座標非記載原則（ローカル出力・Discord テキスト）**: 生成するオフライン PDF・`report_record.json`・メタデータ除去済み控え写真・Discord 貼り付け用 Markdown テキストには、ワールド内部座標（`x, y, z, rx, ry, rz`）および `world_id` を一切含めない。
- **写真フォルダ完全 Read-Only**: VRChat スクリーンショットフォルダ内の元ファイルは移動・削除・リネーム・書き込みオープンせず、控え保存時のみピクセル再エンコードでメタデータを除去したコピーを別フォルダへ保存する。
- **Public (`GPL-3.0-only`) 境界厳守**: Private リポジトリへ依存してはならない。公開 Markdown 内に `../ankred-handler-one/` への Markdown リンク記法を書かず、非リンクのインラインコード表記とする。暗号化アーカイブ（`age` 等）や非公開サーバー連携機能を持ち込まない。
- **公式配布サイトの統合方針**: 公式ダウンロード案内は統合ポータル（`https://machirun.ank.red/download/explorer/`）へ集約し、旧単独配布サイト（`site/`・`dist-site/`）は撤去済みである。

## 4. 検証ゲート

変更時は完了前に以下がエラー・警告ゼロで通過することを確認する：

- `bun run check`
- `bun test`
- `bun run build`
- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml --lib`
- 構成仕様書（`README/ARCHITECTURE.md`）更新時: `bunx ank-dev architecture`
- UI 変更時: `bun run dev` または `bun run preview` を起動し、`chrome-devtools` MCP で PC 幅（`1280×800`）・モバイル幅（`390×844`）・ライト／ダークテーマ・コンソールエラー 0 件を実測確認する（検証後はサーバープロセスを停止する）。
