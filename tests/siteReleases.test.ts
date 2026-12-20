/**
 * 公式配布サイト用リリース解析・URL 検証・SemVer 比較の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  classifyInstallerAsset,
  compareReleaseSemver,
  parseGitHubReleases,
  validateReleaseDownloadUrl,
} from "../src/core/siteReleases.ts";

describe("siteReleases", () => {
  test("許可ホストかつ HTTPS のみ受け入れ、不正スキームや別ホストを拒否する", () => {
    expect(
      validateReleaseDownloadUrl(
        "https://github.com/Ank-red/machirun-explorer/releases/download/v1.0.0/app_x64-setup.exe",
      ),
    ).not.toBeNull();
    expect(
      validateReleaseDownloadUrl(
        "http://github.com/Ank-red/machirun-explorer/releases/download/v1.0.0/app_x64-setup.exe",
      ),
    ).toBeNull();
    expect(
      validateReleaseDownloadUrl("https://evil.example/app_x64-setup.exe"),
    ).toBeNull();
  });

  test("インストーラ種別と SemVer 比較が正しく機能する", () => {
    expect(classifyInstallerAsset("MachirunExplorer_1.0.0_x64-setup.exe")).toBe(
      "windows-nsis",
    );
    expect(classifyInstallerAsset("latest.json")).toBeNull();
    expect(compareReleaseSemver("v1.0.0", "v1.0.0-pre.2")).toBeGreaterThan(0);
    expect(
      compareReleaseSemver("v1.0.0-pre.10", "v1.0.0-pre.2"),
    ).toBeGreaterThan(0);
  });

  test("GitHub Releases JSON から安定版とプレリリースを分離抽出する", () => {
    const parsed = parseGitHubReleases([
      {
        tag_name: "v1.0.0-pre.2",
        prerelease: true,
        draft: false,
        published_at: "2026-12-20T00:00:00Z",
        html_url:
          "https://github.com/Ank-red/machirun-explorer/releases/tag/v1.0.0-pre.2",
        assets: [
          {
            name: "machirun-explorer_1.0.0-pre.2_x64-setup.exe",
            browser_download_url:
              "https://github.com/Ank-red/machirun-explorer/releases/download/v1.0.0-pre.2/machirun-explorer_1.0.0-pre.2_x64-setup.exe",
            size: 123456,
          },
        ],
      },
      {
        tag_name: "v1.0.0",
        prerelease: false,
        draft: true,
        assets: [],
      },
    ]);

    expect(parsed.stable).toBeNull();
    expect(parsed.prerelease?.tagName).toBe("v1.0.0-pre.2");
    expect(parsed.prerelease?.installers.length).toBe(1);
  });
});
