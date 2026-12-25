/**
 * リリースダウンロード URL 検証・SemVer 2.0 比較および `createUpdateController` 連携の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import { createUpdateController } from "@ankred/toolkit-ui/updater";
import {
  classifyVersionUpgrade,
  compareReleaseSemver,
  parseSemverTag,
  selectUpdateEndpointsFromReleases,
  validateReleaseDownloadUrl,
} from "../src/core/updater.ts";

describe("updater & releaseSemver (@ankred/toolkit-ui/updater 統合)", () => {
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
    expect(
      validateReleaseDownloadUrl(
        "https://user:pass@github.com/Ank-red/machirun-explorer/releases/download/v1.0.0/latest.json",
      ),
    ).toBeNull();
  });

  test("SemVer 2.0 タグの解析と優先順位比較・スコープ分類が正しく機能する", () => {
    expect(parseSemverTag("v1.2.3-pre.4+build.1")).toEqual({
      major: 1,
      minor: 2,
      patch: 3,
      prerelease: ["pre", "4"],
    });
    expect(parseSemverTag("invalid")).toBeNull();
    expect(compareReleaseSemver("v1.0.0", "v1.0.0-pre.2")).toBeGreaterThan(0);
    expect(
      compareReleaseSemver("v1.0.0-pre.10", "v1.0.0-pre.2"),
    ).toBeGreaterThan(0);
    expect(compareReleaseSemver("v1.0.1", "v1.0.0")).toBeGreaterThan(0);
    expect(compareReleaseSemver("v1.0.0", "v1.0.0")).toBe(0);
    expect(classifyVersionUpgrade("1.0.0", "1.1.0")).toBe("same-major");
    expect(classifyVersionUpgrade("1.0.0", "2.0.0")).toBe("major");
  });

  test("selectUpdateEndpointsFromReleases と createUpdateController が expectedVersion をインストール層へ渡す", async () => {
    const releases = [
      {
        tag_name: "v1.2.0",
        draft: false,
        prerelease: false,
        published_at: "2026-12-24T00:00:00Z",
        assets: [
          {
            name: "latest.json",
            browser_download_url:
              "https://github.com/Ank-red/machirun-explorer/releases/download/v1.2.0/latest.json",
          },
        ],
      },
    ];
    const selected = selectUpdateEndpointsFromReleases(
      releases,
      "stable",
      "1.0.0",
    );
    expect(selected.sameMajorTag).toBe("v1.2.0");

    let installedParams = null as {
      endpoint: string;
      expectedVersion: string;
    } | null;
    const ctrl = createUpdateController({
      appVersion: "1.0.0",
      channelStorageKey: "test_explorer_channel",
      releasesApiUrl:
        "https://api.github.com/repos/Ank-red/machirun-explorer/releases",
      stableFallbackEndpoint:
        "https://github.com/Ank-red/machirun-explorer/releases/latest/download/latest.json",
      isSupported: () => true,
      fetchFn: (async () =>
        new Response(JSON.stringify(releases), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        })) as unknown as typeof fetch,
      storage: {
        getItem: () => "stable",
        setItem: () => {},
      },
      checkEndpoint: async () => ({
        available: true,
        currentVersion: "1.0.0",
        version: "1.2.0",
        body: "notes",
        date: "2026-12-24",
      }),
      installEndpoint: async ({ endpoint, expectedVersion }) => {
        installedParams = { endpoint, expectedVersion };
        return { shouldRelaunch: false };
      },
    });

    const outcome = await ctrl.check("stable");
    expect(outcome.sameMajor?.version).toBe("1.2.0");
    await ctrl.install("same-major");
    expect(installedParams).toEqual({
      endpoint:
        "https://github.com/Ank-red/machirun-explorer/releases/download/v1.2.0/latest.json",
      expectedVersion: "1.2.0",
    });
  });
});
