/** BeerCSS 同梱フォント CSS から CDN フォールバックと未使用フォント定義を除去する Vite プラグイン */

// ─── ② 型インポート ─────────────────────────────────────────

import type { Plugin } from "vite";

// ─── ③ 定数 ─────────────────────────────────────────────────

/** 除外する未使用 Material Symbols フォントファミリー名 */
const UNUSED_FONT_FAMILIES = new Set([
  "material symbols rounded",
  "material symbols sharp",
  "material symbols subset",
]);

/** 対象とする BeerCSS CSS パス末尾パターン（POSIX 正規化後） */
const BEERCSS_CSS_SUFFIX_RE =
  /\/node_modules\/beercss\/dist\/cdn\/beer(?:\.min)?\.css$/i;

/** `@font-face` ブロック抽出パターン */
const FONT_FACE_BLOCK_RE = /@font-face\s*\{[^}]*\}/gi;

/** `font-family` プロパティ値抽出パターン */
const FONT_FAMILY_RE = /font-family\s*:\s*([^;]+?)(?:\s*;|\s*$)/i;

/** `cdn.jsdelivr.net` を含む `url(...) format(...)` フォールバック除去パターン */
const CDN_URL_SOURCE_RE =
  /,\s*url\(\s*["']?https?:\/\/cdn\.jsdelivr\.net\/[^)"']+["']?\s*\)(?:\s*format\(\s*["'][^"']+["']\s*\))?/gi;

// ─── ⑤ 公開関数 ─────────────────────────────────────────────

/**
 * BeerCSS CSS 文字列から未使用フォントファミリー定義および CDN フォールバック URL を除去する
 * @param css BeerCSS の元 CSS テキスト
 * @returns サニタイズ後の CSS テキスト
 */
export function sanitizeBeercssFontCss(css: string): string {
  return css.replace(FONT_FACE_BLOCK_RE, (block) => {
    const familyMatch = FONT_FAMILY_RE.exec(block);
    const familyName = familyMatch?.[1]
      ?.trim()
      .replace(/^["']|["']$/g, "")
      .toLowerCase();
    if (familyName && UNUSED_FONT_FAMILIES.has(familyName)) {
      return "";
    }
    return block.replace(CDN_URL_SOURCE_RE, "");
  });
}

/**
 * `node_modules/beercss/dist/cdn/beer(.min).css` 読み込み時にフォント定義をサニタイズする Vite プラグイン
 */
export function beercssFontSanitizerPlugin(): Plugin {
  return {
    name: "machirun-explorer-beercss-font-sanitizer",
    enforce: "pre",
    transform(code, id) {
      const cleanId = id.split("?")[0].replaceAll("\\", "/");
      if (!BEERCSS_CSS_SUFFIX_RE.test(cleanId)) return null;
      return {
        code: sanitizeBeercssFontCss(code),
        map: null,
      };
    },
  };
}
