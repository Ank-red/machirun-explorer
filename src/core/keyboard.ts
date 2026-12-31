/** アプリ全体のキーボードショートカット判定および Escape 閉じる対象解決ヘルパー。 */

import { isEditableTarget as isEditableTargetBase } from "aquarim";

// ─── ③ 定数 ─────────────────────────────────────────────────

/** 設定ダイアログ開閉ショートカットの WAI-ARIA 表記（Windows/Linux および macOS 対応） */
export const KEYSHORTCUT_SETTINGS = "Control+, Meta+,";

/** 検索欄フォーカスの WAI-ARIA 表記 */
export const KEYSHORTCUT_SEARCH = "/";

/** テキスト入力相当の WAI-ARIA ロール */
const EDITABLE_ROLES = new Set(["searchbox", "combobox", "textbox"]);

/** 文字入力を伴わない `<input>` の `type` 値 */
const NON_TEXT_INPUT_TYPES = new Set([
  "button",
  "checkbox",
  "color",
  "file",
  "hidden",
  "image",
  "radio",
  "range",
  "reset",
  "submit",
]);

/** 閉じる操作キー名 */
export const KEYSHORTCUT_ESCAPE = "Escape";

// ─── ④ 型定義 ───────────────────────────────────────────────

/** 判定対象イベント要素の最小インターフェース */
export interface ShortcutTargetLike {
  /** HTML 要素名（大文字・小文字不問） */
  readonly tagName?: string;
  /** `contenteditable` 有効フラグ */
  readonly isContentEditable?: boolean;
  /** 属性取得関数（`type` / `role` / `contenteditable` 参照用） */
  readonly getAttribute?: (name: string) => string | null;
}

/** `KeyboardEvent` 互換の最小入力型 */
export interface KeyboardShortcutEventLike {
  /** 論理キー名（`KeyboardEvent.key`） */
  readonly key: string;
  /** Ctrl キー押下フラグ */
  readonly ctrlKey: boolean;
  /** Meta（Cmd）キー押下フラグ */
  readonly metaKey: boolean;
  /** Alt（Option）キー押下フラグ */
  readonly altKey: boolean;
  /** Shift キー押下フラグ */
  readonly shiftKey: boolean;
  /** IME 変換中フラグ（省略時は `false`） */
  readonly isComposing?: boolean;
  /** レガシー IME 変換中キーコード（`229` 検出用、省略可） */
  readonly keyCode?: number;
  /** 既に下位要素で処理済みかどうか（省略時は `false`） */
  readonly defaultPrevented?: boolean;
  /** イベント発生元要素 */
  readonly target?: ShortcutTargetLike | null;
}

/** グローバルショートカットの判定結果（Discriminated Union） */
export type KeyboardShortcutAction =
  | {
      /** 設定ダイアログの開閉を切り替える（`Ctrl+,` / `Meta+,`） */
      readonly kind: "toggle-settings";
    }
  | {
      /** 現在の画面の検索入力欄へフォーカスを移す（`/`） */
      readonly kind: "focus-search";
    }
  | {
      /** 開いているダイアログまたは詳細パネルを優先順位に従って閉じる（`Escape`） */
      readonly kind: "escape";
    };

/** `Escape` キー押下時に閉じる優先対象の解決に用いる画面状態 */
export interface EscapeDismissState {
  /** 設定ダイアログが開いているかどうか */
  readonly settingsOpen: boolean;
  /** 設定ダイアログを閉鎖可能かどうか（アップデート適用中など閉鎖禁止時は `false`、省略時は `true`） */
  readonly settingsDismissible?: boolean;
  /** 地図タブで地物詳細シートが表示されているかどうか */
  readonly hasSelectedMapFeature: boolean;
}

/** `Escape` キー押下時に閉じる対象識別子（該当なし時は `null`） */
export type EscapeDismissTarget = "settings" | "map-feature" | null;

// ─── ⑤ 公開関数 ─────────────────────────────────────────────

/**
 * フォーカス対象がテキスト入力欄などの編集可能要素かどうかを判定する
 *
 * @param target キーイベントの発生元要素
 * @returns 文字入力中の誤爆を避けるべき要素であれば `true`
 */
export function isEditableTarget(
  target: ShortcutTargetLike | null | undefined,
): boolean {
  if (!target) {
    return false;
  }
  if (target.isContentEditable) {
    return true;
  }
  const tagName = target.tagName?.toUpperCase();
  if (tagName === "TEXTAREA" || tagName === "SELECT") {
    return true;
  }
  if (tagName === "INPUT") {
    const inputType = (target.getAttribute?.("type") ?? "").toLowerCase();
    return !NON_TEXT_INPUT_TYPES.has(inputType);
  }
  const contentEditable = target.getAttribute?.("contenteditable");
  if (
    contentEditable !== null &&
    contentEditable !== undefined &&
    contentEditable.toLowerCase() !== "false"
  ) {
    return true;
  }
  const role = (target.getAttribute?.("role") ?? "").toLowerCase();
  if (EDITABLE_ROLES.has(role)) {
    return true;
  }
  return isEditableTargetBase(target as EventTarget);
}

/**
 * キーボードイベントからアプリ共通のショートカット操作を解決する
 *
 * @param event `KeyboardEvent` 互換オブジェクト
 * @returns 実行すべき操作（対象外・IME 変換中・処理済み時は `null`）
 */
export function resolveGlobalShortcut(
  event: KeyboardShortcutEventLike,
): KeyboardShortcutAction | null {
  if (event.defaultPrevented || event.isComposing || event.keyCode === 229) {
    return null;
  }

  if (
    (event.ctrlKey || event.metaKey) &&
    !event.altKey &&
    !event.shiftKey &&
    event.key === ","
  ) {
    return { kind: "toggle-settings" };
  }

  if (
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    event.key === KEYSHORTCUT_SEARCH &&
    !isEditableTarget(event.target)
  ) {
    return { kind: "focus-search" };
  }

  if (
    !event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    !event.shiftKey &&
    event.key === KEYSHORTCUT_ESCAPE
  ) {
    return { kind: "escape" };
  }

  return null;
}

/**
 * `Escape` キー押下時に閉じるべき最前面要素を優先順位付きで解決する
 *
 * @param state 現在のダイアログ・詳細パネル開閉状態
 * @returns 閉じる対象（`"settings"` → `"map-feature"` の順、対象なし時は `null`）
 */
export function resolveEscapeTarget(
  state: EscapeDismissState,
): EscapeDismissTarget {
  if (state.settingsOpen) {
    return state.settingsDismissible === false ? null : "settings";
  }
  if (state.hasSelectedMapFeature) return "map-feature";
  return null;
}
