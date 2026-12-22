/**
 * リリースダウンロード URL 検証および SemVer 2.0 比較ユーティリティの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  compareReleaseSemver,
  parseSemverTag,
  validateReleaseDownloadUrl,
} from "../src/core/releaseSemver.ts";

describe("releaseSemver", () => {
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

  test("SemVer 2.0 タグの解析と優先順位比較が正しく機能する", () => {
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
  });
});
