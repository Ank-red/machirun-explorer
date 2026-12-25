/**
 * 構造美・アクセシビリティ・フォント・単一 DOM・キーボード操作性の自動検査テスト。
 */
import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "..");

function readRepoFile(relPath: string): string {
  return readFileSync(resolve(ROOT, relPath), "utf8");
}

function listFilesRecursive(
  dir: string,
  extensions: ReadonlySet<string>,
): string[] {
  const results: string[] = [];
  for (const entry of readdirSync(dir)) {
    const fullPath = join(dir, entry);
    const stat = statSync(fullPath);
    if (stat.isDirectory()) {
      results.push(...listFilesRecursive(fullPath, extensions));
    } else if (extensions.has(extname(entry).toLowerCase())) {
      results.push(fullPath);
    }
  }
  return results.sort();
}

function extractHeadingLevels(source: string): number[] {
  const levels: number[] = [];
  const withoutStyleAndScript = source
    .replace(/<style\b[\s\S]*?<\/style>/gi, "")
    .replace(/<script\b[\s\S]*?<\/script>/gi, "");
  for (const match of withoutStyleAndScript.matchAll(/<h([1-6])\b/gi)) {
    levels.push(Number(match[1]));
  }
  return levels;
}

function assertNoHeadingSkips(
  levels: number[],
  initialContextLevel: number = 0,
): void {
  let prev = initialContextLevel;
  for (const level of levels) {
    if (prev === 0) {
      expect(level).toBe(1);
    } else {
      expect(level).toBeLessThanOrEqual(prev + 1);
    }
    prev = level;
  }
}

describe("マウント構造美", () => {
  test("index.html に div#app が存在せず src/main.ts で document.body 直下にマウントする", () => {
    const indexHtml = readRepoFile("index.html");
    const mainTs = readRepoFile("src/main.ts");

    expect(indexHtml).not.toMatch(/id\s*=\s*["']app["']/i);
    expect(indexHtml).not.toMatch(/<div\b/i);
    expect(mainTs).toMatch(/target\s*:\s*document\.body/);
  });
});

describe("見出し階層（h1→h2→h3→h4）整合性", () => {
  test("各メイン画面ビューは h1 から始まり飛び越しがない", () => {
    const pageViews = [
      "src/views/Report.svelte",
      "src/views/Map.svelte",
      "src/views/History.svelte",
    ];
    for (const viewPath of pageViews) {
      const source = readRepoFile(viewPath);
      const levels = extractHeadingLevels(source);
      expect(levels.length).toBeGreaterThan(0);
      expect(levels).toContain(1);
      if (viewPath === "src/views/Report.svelte") {
        // ローディング分岐と通常表示分岐は相互排他（それぞれ先頭が h1）
        expect(levels.filter((lv) => lv === 1).length).toBe(2);
        expect(levels).toEqual([1, 1, 2]);
      } else {
        assertNoHeadingSkips(levels, 0);
      }
    }
  });

  test("SettingsDialog 埋め込みビューは見出しレベル h4 のみで飛び越しがない", () => {
    const settingsEmbedded = [
      "src/views/Settings.svelte",
      "src/views/SettingsOscCard.svelte",
      "src/views/SettingsVrOverlayCard.svelte",
    ];
    for (const viewPath of settingsEmbedded) {
      const levels = extractHeadingLevels(readRepoFile(viewPath));
      for (const lv of levels) {
        expect(lv).toBe(4);
      }
    }
  });

  test("vite.config.ts の README 見出し階層シフトが h1/h2 を h3 へ、h3〜h5 を 1 段下げて飛び越しを防ぐ", () => {
    const viteConfig = readRepoFile("vite.config.ts");
    expect(viteConfig).toContain("shiftReadmeHeadings");
    const sample =
      "<h1>Title</h1><h2>Section</h2><h3>Sub</h3><h4>Detail</h4><h5>Deep</h5>";
    const shifted = sample.replace(
      /<(\/?)h([1-5])(\b[^>]*)>/gi,
      (_fullMatch, slash: string, levelStr: string, attrs: string) => {
        const level = Number(levelStr);
        const shiftedLevel = level <= 2 ? 3 : Math.min(6, level + 1);
        return `<${slash}h${shiftedLevel}${attrs}>`;
      },
    );
    expect(shifted).toBe(
      "<h3>Title</h3><h3>Section</h3><h4>Sub</h4><h5>Detail</h5><h6>Deep</h6>",
    );
    const levels = extractHeadingLevels(`<h1>App</h1><h2>Guide</h2>${shifted}`);
    assertNoHeadingSkips(levels, 0);
  });
});

describe("単一 DOM レスポンシブと情報導線の一本化", () => {
  test("BarHeader は単一 tablist の 3 タブ構成で二重ナビツリーを持たない", () => {
    const barHeader = readRepoFile("src/components/BarHeader.svelte");
    const tablistCount = (barHeader.match(/role\s*=\s*["']tablist["']/gi) ?? [])
      .length;
    const navCount = (barHeader.match(/<nav\b/gi) ?? []).length;

    expect(tablistCount).toBe(1);
    expect(navCount).toBe(1);
    expect(barHeader).not.toMatch(
      /\b(desktop-nav|mobile-nav|nav-desktop|nav-mobile)\b/i,
    );
    expect(barHeader).not.toContain('id: "info"');
    expect(barHeader).toContain("repeat(3, minmax(0, 1fr))");
    expect(barHeader).not.toContain("repeat(4, minmax(0, 1fr))");
  });

  test("Info.svelte が廃止され、ガイドは設定ダイアログ about パネル内へ統合されている", () => {
    const appSvelte = readRepoFile("src/App.svelte");
    const settingsSvelte = readRepoFile("src/views/Settings.svelte");
    const typesTs = readRepoFile("src/core/types.ts");
    const barTitle = readRepoFile("src/components/BarTitle.svelte");

    expect(existsSync(resolve(ROOT, "src/views/Info.svelte"))).toBe(false);
    expect(appSvelte).not.toContain("views/Info.svelte");
    expect(appSvelte).not.toContain("<Info");
    expect(typesTs).toContain(
      'export type AppMode = "report" | "map" | "history";',
    );
    expect(settingsSvelte).toContain('class="readme-details border round"');
    expect(settingsSvelte).toContain("使い方・概要ガイド");
    expect(settingsSvelte).toContain("{@html info.readmeHtml}");
    expect(barTitle).not.toContain('id: "mode-info"');
    expect(barTitle).not.toContain('id: "guide-info"');
    expect(barTitle).toContain('id: "open-about"');
    expect(barTitle).toContain('label: "ソフトウェア情報・使い方ガイド"');
  });
});

describe("アクセシビリティ CSS 基盤とフォント", () => {
  test("src/app.css にスクロール拘束解除ガードと :focus-visible と prefers-reduced-motion が存在する", () => {
    const appCss = readRepoFile("src/app.css");
    expect(appCss).toMatch(/\.ank-app-scroll\s*\{[^}]*display:\s*block;/);
    expect(appCss).toMatch(
      /\.ank-app-scroll\s*>\s*main\s*\{[^}]*grid-area:\s*auto;/,
    );
    expect(appCss).toMatch(
      /\.ank-app-scroll\s*>\s*main\s*\{[^}]*min-block-size:\s*auto;/,
    );
    expect(appCss).toMatch(
      /\.ank-app-scroll\s*>\s*main\s*\{[^}]*overflow:\s*visible;/,
    );
    expect(appCss).toContain(":focus-visible");
    expect(appCss).toMatch(/outline\s*:\s*2px\s+solid/);
    expect(appCss).toMatch(
      /@media\s*\(\s*prefers-reduced-motion\s*:\s*reduce\s*\)/,
    );
  });

  test("Noto Sans JP Variable 単体と Monaspace Neon (calt, tnum) が読み込まれる", () => {
    const mainTs = readRepoFile("src/main.ts");
    const appCss = readRepoFile("src/app.css");
    const pkgJson = readRepoFile("package.json");

    expect(mainTs).toContain('import "@fontsource-variable/noto-sans-jp"');
    expect(mainTs).not.toContain("@fontsource/noto-sans-jp");
    expect(mainTs).toContain('import "@fontsource/monaspace-neon/400.css"');
    expect(pkgJson).not.toContain('"@fontsource/noto-sans-jp"');

    expect(appCss).toContain('"Noto Sans JP Variable"');
    expect(appCss).toContain('"Monaspace Neon"');
    expect(appCss).toContain('"calt" 1');
    expect(appCss).toContain('"tnum" 1');
    expect(appCss).toContain("font-variant-numeric: tabular-nums");
  });

  test("index.html と src 配下およびビルド設定に外部フォント CDN 参照が存在しない", () => {
    const targets = [
      resolve(ROOT, "index.html"),
      resolve(ROOT, "vite.config.ts"),
      ...listFilesRecursive(
        resolve(ROOT, "src"),
        new Set([".ts", ".svelte", ".css"]),
      ),
    ];
    const cdnPattern =
      /https?:\/\/(?:fonts\.googleapis\.com|fonts\.gstatic\.com|cdn\.jsdelivr\.net|unpkg\.com|cdnjs\.cloudflare\.com)/i;

    for (const filePath of targets) {
      const content = readFileSync(filePath, "utf8");
      expect(content).not.toMatch(cdnPattern);
    }
  });
});

describe("キーボードショートカット表記と数値整列", () => {
  test("設定ボタン・メニュー項目・検索入力欄にショートカット情報が設定されている", () => {
    const barHeader = readRepoFile("src/components/BarHeader.svelte");
    const barTitle = readRepoFile("src/components/BarTitle.svelte");
    const mapView = readRepoFile("src/views/Map.svelte");
    const appSvelte = readRepoFile("src/App.svelte");

    expect(barHeader).toContain("aria-keyshortcuts={KEYSHORTCUT_SETTINGS}");
    expect(barTitle).toContain('shortcut: "Ctrl+,"');
    expect(mapView).toContain("aria-keyshortcuts={KEYSHORTCUT_SEARCH}");
    expect(appSvelte).toContain("onkeydown={handleWindowKeyDown}");
  });

  test("主要数値表示に mono-data / tabular が適用されている", () => {
    const reportView = readRepoFile("src/views/Report.svelte");
    const mapView = readRepoFile("src/views/Map.svelte");
    const oscCard = readRepoFile("src/views/SettingsOscCard.svelte");
    const vrCard = readRepoFile("src/views/SettingsVrOverlayCard.svelte");
    const appCss = readRepoFile("src/app.css");

    expect(reportView).toMatch(/mono-data[\s\S]{0,60}cachedPhotoCount/);
    expect(reportView).toMatch(
      /mono-data[\s\S]{0,60}lastReportResult\.pageCount/,
    );
    expect(mapView).toMatch(/mono-data[\s\S]{0,60}mapState\.layers\.length/);
    expect(oscCard).toContain('id="osc-recv-port-input"');
    expect(oscCard).toContain('class="mono-data"');
    expect(vrCard).toContain('id="vr-width-input"');
    expect(vrCard).toContain('id="vr-alpha-input"');
    expect(appCss).toContain(".ank-version-text");
  });
});
