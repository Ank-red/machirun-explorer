/** 実行環境判定および安全な localStorage 永続化ヘルパー */
import { isTauriRuntime } from "@ankred/toolkit-ui";

/** Tauri デスクトップ環境で動作しているかどうかの判定フラグ */
export const IS_TAURI = isTauriRuntime();

/**
 * LocalStorage から文字列値を安全に読み込む（既定値あり）
 *
 * @param key 保存キー
 * @param fallback 未保存・利用不可時の既定値
 */
export function readStorageString(key: string, fallback: string): string;
/**
 * LocalStorage から文字列値を安全に読み込む（既定値なし）
 *
 * @param key 保存キー
 */
export function readStorageString(key: string): string | null;
/**
 * LocalStorage から文字列値を安全に読み込む
 *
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
 * LocalStorage へ文字列値を安全に書き込む
 *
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
 * LocalStorage から JSON 値を安全に読み込む
 *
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
 * LocalStorage へ JSON 値を安全に書き込む
 *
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
