/** 実行環境判定および安全な localStorage 永続化ヘルパー */

/** Tauri デスクトップ環境で動作しているかどうかの判定フラグ */
export const IS_TAURI =
  typeof window !== "undefined" &&
  ("__TAURI_INTERNALS__" in window || "__TAURI__" in window);

/** Tauri 環境外でエラーメッセージ付きの結果を返す場合の標準メッセージ */
export const TAURI_ONLY_ERROR_MESSAGE =
  "この機能はデスクトップアプリ版でのみ利用できます";

/**
 * localStorage から文字列値を安全に読み込む（既定値あり）
 * @param key 保存キー
 * @param fallback 未保存・利用不可時の既定値
 */
export function readStorageString(key: string, fallback: string): string;
/**
 * localStorage から文字列値を安全に読み込む（既定値なし）
 * @param key 保存キー
 */
export function readStorageString(key: string): string | null;
/**
 * localStorage から文字列値を安全に読み込む
 * @param key 保存キー
 * @param fallback 未保存・利用不可時の既定値
 */
export function readStorageString(
  key: string,
  fallback: string | null = null,
): string | null {
  try {
    const saved = localStorage.getItem(key);
    return saved === null ? fallback : saved;
  } catch {
    return fallback;
  }
}

/**
 * localStorage へ文字列値を安全に書き込む
 * @param key 保存キー
 * @param value 保存する文字列
 */
export function writeStorageString(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // ストレージ利用不可・容量超過時は無視
  }
}

/**
 * localStorage から JSON 値を安全に読み込む
 * @param key 保存キー
 */
export function readStorageJson(key: string): unknown {
  const raw = readStorageString(key);
  if (!raw) return null;
  try {
    return JSON.parse(raw) as unknown;
  } catch {
    return null;
  }
}

/**
 * localStorage へ JSON 値を安全に書き込む
 * @param key 保存キー
 * @param value シリアライズ対象の値
 */
export function writeStorageJson(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // ストレージ利用不可・容量超過時は無視
  }
}
