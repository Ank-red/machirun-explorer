/** デスクトップアプリ本体向け Vite ビルド設定 */
import { resolve } from "node:path";
import {
  createAppDefines,
  extractAppMeta,
  readmeAssetsPlugin,
} from "@ankred/toolkit-dev/vite";
import { beerCssFontSanitizerPlugin } from "@ankred/toolkit-ui/vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import packageJson from "./package.json" with { type: "json" };

/** HTML 属性・テキスト埋め込み用に特殊文字をエスケープする */
function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/**
 * README 変換済み HTML 内の見出しレベルを、設定ダイアログ見出し配下に収まるよう調整する
 * `<h1>` / `<h2>` を `<h3>` へ揃え、`<h3>`〜`<h5>` を 1 段繰り下げて飛び越しを防止する
 */
function shiftReadmeHeadings(html: string): string {
  return html.replace(
    /<(\/?)h([1-5])(\b[^>]*)>/gi,
    (_fullMatch, slash: string, levelStr: string, attrs: string) => {
      const level = Number(levelStr);
      const shifted = level <= 2 ? 3 : Math.min(6, level + 1);
      return `<${slash}h${shifted}${attrs}>`;
    },
  );
}

/** `__APP_README_HTML__` の見出し階層を補正する */
function applyReadmeHeadingShift(
  defines: Record<string, string>,
): Record<string, string> {
  const rawJson = defines.__APP_README_HTML__;
  if (typeof rawJson !== "string") return defines;
  try {
    const parsed: unknown = JSON.parse(rawJson);
    if (typeof parsed === "string") {
      return {
        ...defines,
        __APP_README_HTML__: JSON.stringify(shiftReadmeHeadings(parsed)),
      };
    }
  } catch {
    // パース不可時はそのまま返す
  }
  return defines;
}

export default defineConfig(() => {
  const appMeta = extractAppMeta(packageJson, {
    APP_TITLE: packageJson.appTitle || "Machirun Explorer",
  });

  return {
    root: import.meta.dirname,
    publicDir: resolve(import.meta.dirname, "public"),
    define: applyReadmeHeadingShift(
      createAppDefines({
        packageJson,
        cwd: import.meta.dirname,
        includeChangelog: true,
        changelogFormat: "releases",
        includeReadme: true,
        rewriteReadmeRelativeLinks: true,
        overrides: {
          APP_TITLE: appMeta.APP_TITLE,
        },
      }),
    ),
    plugins: [
      beerCssFontSanitizerPlugin(),
      readmeAssetsPlugin({
        rootDir: import.meta.dirname,
      }),
      {
        name: "html-transform",
        transformIndexHtml: {
          order: "pre",
          handler: (html: string): string =>
            html.replace(/\{(.*?)\}/g, (match: string, key: string) =>
              key in appMeta
                ? escapeHtml(
                    String(appMeta[key as keyof typeof appMeta] ?? match),
                  )
                : match,
            ),
        },
      },
      svelte(),
    ],
    clearScreen: false,
    server: {
      port: 1420,
      strictPort: true,
      watch: {
        ignored: ["**/src-tauri/**"],
      },
    },
    build: {
      outDir: resolve(import.meta.dirname, "dist"),
      emptyOutDir: true,
      rollupOptions: {
        input: resolve(import.meta.dirname, "index.html"),
        output: {
          entryFileNames: "assets/[name].[hash].js",
          chunkFileNames: "assets/[name].[hash].js",
          assetFileNames: "assets/[name].[hash].[ext]",
        },
      },
    },
  };
});
