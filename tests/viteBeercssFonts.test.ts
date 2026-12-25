/**
 * BeerCSS フォントサニタイザプラグイン（`@ankred/toolkit-ui/vite` 統合）の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import { sanitizeBeerCssFonts } from "@ankred/toolkit-ui/vite";

describe("sanitizeBeerCssFonts", () => {
  test("通常版 beer.css から未使用フォントと CDN フォールバックを除去する", () => {
    const input = `
@font-face {
  font-family: "Material Symbols Outlined";
  font-style: normal;
  font-weight: 400;
  font-display: swap;
  src: url(material-symbols-outlined.woff2) format("woff2"), url(https://cdn.jsdelivr.net/npm/beercss@5.0.3/dist/cdn/material-symbols-outlined.woff2) format("woff2");
}
@font-face {
  font-family: "Material Symbols Rounded";
  src: url(material-symbols-rounded.woff2) format("woff2"), url(https://cdn.jsdelivr.net/npm/beercss@5.0.3/dist/cdn/material-symbols-rounded.woff2) format("woff2");
}
@font-face {
  font-family: "Material Symbols Sharp";
  src: url(material-symbols-sharp.woff2) format("woff2");
}
@font-face {
  font-family: "Material Symbols Subset";
  src: url(material-symbols-subset.woff2) format("woff2");
}
:root { --font-icon: "Material Symbols Outlined"; }
`;
    const output = sanitizeBeerCssFonts(input);
    expect(output).toContain("Material Symbols Outlined");
    expect(output).toContain(
      'url(material-symbols-outlined.woff2) format("woff2")',
    );
    expect(output).not.toContain("cdn.jsdelivr.net");
    expect(output).not.toContain("Material Symbols Rounded");
    expect(output).not.toContain("Material Symbols Sharp");
    expect(output).not.toContain("Material Symbols Subset");
  });

  test("圧縮版 beer.min.css 形式でも未使用フォントと CDN フォールバックを除去する", () => {
    const input =
      '@font-face{font-family:Material Symbols Outlined;font-style:normal;font-weight:400;font-display:swap;src:url(material-symbols-outlined.woff2) format("woff2"),url(https://cdn.jsdelivr.net/npm/beercss@5.0.3/dist/cdn/material-symbols-outlined.woff2) format("woff2")}@font-face{font-family:Material Symbols Rounded;src:url(material-symbols-rounded.woff2) format("woff2")}@font-face{font-family:Material Symbols Sharp;src:url(material-symbols-sharp.woff2) format("woff2")}@font-face{font-family:Material Symbols Subset;src:url(material-symbols-subset.woff2) format("woff2")}:root{--font:Inter}';
    const output = sanitizeBeerCssFonts(input);
    expect(output).toContain("Material Symbols Outlined");
    expect(output).toContain("url(material-symbols-outlined.woff2)");
    expect(output).not.toContain("cdn.jsdelivr.net");
    expect(output).not.toContain("Material Symbols Rounded");
    expect(output).not.toContain("Material Symbols Sharp");
    expect(output).not.toContain("Material Symbols Subset");
    expect(output).toContain(":root{--font:Inter}");
  });
});
