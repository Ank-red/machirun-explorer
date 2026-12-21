# 開発ガイド — Machirun Explorer

## 前提ツール

- Bun（ランタイム・パッケージ管理・テスト・フォーマット）
- Rust 1.92 以上（`edition = "2024"`、`rustfmt` / `clippy`）
- Tauri v2 の OS 別ビルド依存関係（Linux では WebKit2GTK 4.1 等）

## セットアップ

```bash
bun install
```

## よく使うコマンド

```bash
# 開発サーバー起動（フロントエンド単体）
bun run dev

# デスクトップアプリ開発起動
bun tauri dev

# 型チェック・Svelte 検査・フォーマット
bun run check

# フロントエンド単体テスト
bun test

# 本番ビルド（デスクトップ UI / 公式サイト）
bun run build
bun run build:site

# Rust 側検証
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --lib

# ローカル向けインストーラ生成（署名なし）
bun run tauri:build:local
```

## 自動アップデート署名鍵について

ANKRED の公開 Tauri アプリでは共通の minisign 署名鍵を使用します。
公開リリースで `tauri-plugin-updater` による自動更新を有効にする際は、共通鍵ペア（`~/.tauri/ankred-tauri-updater.key` / `~/.tauri/ankred-tauri-updater.key.pub`）を以下の手順で設定してください。

1. 共通公開鍵（`~/.tauri/ankred-tauri-updater.key.pub`）の内容を `src-tauri/tauri.conf.json` の `plugins.updater.pubkey` に設定する。
2. 共通秘密鍵（`~/.tauri/ankred-tauri-updater.key`）およびパスワードを GitHub Actions Secrets（`TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`）に登録する。
3. リポジトリ個別の新規鍵は生成せず、共通鍵をローカル（Git 管理外）で一元管理する。秘密鍵やパスワードは絶対にコミット・公開しないこと。

## リリース運用

- `prime` ブランチへのマージを契機に `.github/workflows/ci.yml` が検証・Draft 作成・Windows/Linux ビルド・`--fix-updater-json` 付き公開を実行します。
- 安定版リリース公開時または手動 `deploy_site` 指定時に `dist-site/` が GitHub Pages へ配備されます。
