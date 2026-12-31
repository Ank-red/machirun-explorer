/** グローバルキーボードショートカット判定および Escape 優先順位解決の単体テスト。 */
import { describe, expect, test } from "bun:test";
import {
  isEditableTarget,
  KEYSHORTCUT_ESCAPE,
  KEYSHORTCUT_SEARCH,
  KEYSHORTCUT_SETTINGS,
  resolveEscapeTarget,
  resolveGlobalShortcut,
} from "../src/core/keyboard.ts";
import type {
  KeyboardShortcutEventLike,
  ShortcutTargetLike,
} from "../src/core/keyboard.ts";

function makeKeyEvent(
  overrides: Partial<KeyboardShortcutEventLike> & { key: string },
): KeyboardShortcutEventLike {
  return {
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    isComposing: false,
    defaultPrevented: false,
    target: null,
    ...overrides,
  };
}

function makeTarget(
  tagName: string,
  attrs: Record<string, string> = {},
  isContentEditable: boolean = false,
): ShortcutTargetLike {
  return {
    tagName,
    isContentEditable,
    getAttribute: (name: string) => attrs[name.toLowerCase()] ?? null,
  };
}

describe("keyboard shortcut constants", () => {
  test("ARIA 用ショートカット表記定数を公開する", () => {
    expect(KEYSHORTCUT_SETTINGS).toContain("Control+,");
    expect(KEYSHORTCUT_SETTINGS).toContain("Meta+,");
    expect(KEYSHORTCUT_SEARCH).toBe("/");
    expect(KEYSHORTCUT_ESCAPE).toBe("Escape");
  });
});

describe("isEditableTarget", () => {
  test("テキスト入力欄・textarea・select・contenteditable を編集可能と判定する", () => {
    expect(isEditableTarget(makeTarget("INPUT", { type: "text" }))).toBe(true);
    expect(isEditableTarget(makeTarget("INPUT", { type: "search" }))).toBe(
      true,
    );
    expect(isEditableTarget(makeTarget("INPUT"))).toBe(true);
    expect(isEditableTarget(makeTarget("TEXTAREA"))).toBe(true);
    expect(isEditableTarget(makeTarget("SELECT"))).toBe(true);
    expect(isEditableTarget(makeTarget("DIV", {}, true))).toBe(true);
    expect(isEditableTarget(makeTarget("DIV", { contenteditable: "" }))).toBe(
      true,
    );
    expect(
      isEditableTarget(makeTarget("DIV", { contenteditable: "true" })),
    ).toBe(true);
    expect(isEditableTarget(makeTarget("DIV", { role: "searchbox" }))).toBe(
      true,
    );
  });

  test("ボタンやチェックボックスなどの非テキスト要素は編集不可と判定する", () => {
    expect(isEditableTarget(null)).toBe(false);
    expect(isEditableTarget(undefined)).toBe(false);
    expect(isEditableTarget(makeTarget("BUTTON"))).toBe(false);
    expect(isEditableTarget(makeTarget("INPUT", { type: "checkbox" }))).toBe(
      false,
    );
    expect(isEditableTarget(makeTarget("INPUT", { type: "radio" }))).toBe(
      false,
    );
    expect(isEditableTarget(makeTarget("INPUT", { type: "button" }))).toBe(
      false,
    );
  });
});

describe("resolveGlobalShortcut", () => {
  test("Ctrl+, および Meta+, で設定ダイアログ開閉を返す（入力欄フォーカス中も有効）", () => {
    const inputTarget = makeTarget("INPUT", { type: "text" });
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: ",", ctrlKey: true, target: inputTarget }),
      ),
    ).toEqual({ kind: "toggle-settings" });
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: ",", metaKey: true, target: inputTarget }),
      ),
    ).toEqual({ kind: "toggle-settings" });
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: ",", ctrlKey: true, altKey: true }),
      ),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: ",", ctrlKey: true, shiftKey: true }),
      ),
    ).toBeNull();
  });

  test("/ キーで検索フォーカスを返し、入力欄フォーカス中と修飾キー付きを除外する", () => {
    expect(resolveGlobalShortcut(makeKeyEvent({ key: "/" }))).toEqual({
      kind: "focus-search",
    });
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: "/", target: makeTarget("BUTTON") }),
      ),
    ).toEqual({ kind: "focus-search" });
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({
          key: "/",
          target: makeTarget("INPUT", { type: "search" }),
        }),
      ),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: "/", target: makeTarget("TEXTAREA") }),
      ),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "/", ctrlKey: true })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "/", metaKey: true })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "/", altKey: true })),
    ).toBeNull();
    expect(resolveGlobalShortcut(makeKeyEvent({ key: "?" }))).toBeNull();
  });

  test("Escape を解決し、IME 変換中・既処理・修飾キー付きを除外する", () => {
    expect(resolveGlobalShortcut(makeKeyEvent({ key: "Escape" }))).toEqual({
      kind: "escape",
    });
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "Escape", isComposing: true })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "Escape", keyCode: 229 })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "/", keyCode: 229 })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: "Escape", defaultPrevented: true }),
      ),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(makeKeyEvent({ key: "Escape", shiftKey: true })),
    ).toBeNull();
    expect(
      resolveGlobalShortcut(
        makeKeyEvent({ key: ",", ctrlKey: true, isComposing: true }),
      ),
    ).toBeNull();
  });
});

describe("resolveEscapeTarget", () => {
  test("設定ダイアログを最優先とし、次に地図地物詳細シートを閉じる", () => {
    expect(
      resolveEscapeTarget({
        settingsOpen: true,
        hasSelectedMapFeature: true,
      }),
    ).toBe("settings");
    expect(
      resolveEscapeTarget({
        settingsOpen: true,
        hasSelectedMapFeature: false,
      }),
    ).toBe("settings");
    expect(
      resolveEscapeTarget({
        settingsOpen: false,
        hasSelectedMapFeature: true,
      }),
    ).toBe("map-feature");
    expect(
      resolveEscapeTarget({
        settingsOpen: false,
        hasSelectedMapFeature: false,
      }),
    ).toBeNull();
  });

  test("設定ダイアログが閉鎖禁止（アップデート適用中など）の場合は閉じず背面要素へも貫通しない", () => {
    expect(
      resolveEscapeTarget({
        settingsOpen: true,
        settingsDismissible: false,
        hasSelectedMapFeature: true,
      }),
    ).toBeNull();
    expect(
      resolveEscapeTarget({
        settingsOpen: true,
        settingsDismissible: true,
        hasSelectedMapFeature: true,
      }),
    ).toBe("settings");
  });
});
