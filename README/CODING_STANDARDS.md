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

## バックエンド（Rust / Tauri v2）

- `commands/` は薄い窓口に徹し、実処理を `services/`、DTO を `models/`、共通エラーを `error.rs`（`ExplorerError`）に分離する。
- 座標・`world_id` はメモリ上のみに保持し、`report.pdf`・`report_record.json`・控え写真・Discord テキストへ絶対に出力しない。
- VRChat 写真フォルダへの書き込み・移動・削除を行わない（完全 Read-Only）。
- OSC はループバック限定（`127.0.0.1` / `::1`）の Read-Only 受信のみとする。

## Public (`GPL-3.0-only`) 境界

- Private リポジトリへの依存・リンク・秘密情報の混入を禁止する。
- ワークスペース並列配置前提の文書言及（`../ankred-handler-one/...`）はインラインコード表記とする。
