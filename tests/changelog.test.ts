/**
 * 変更履歴整形ヘルパー（`SettingsAboutPanel` 連携形式含む）の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import { groupChangelogCommits } from "@ankred/toolkit-ui/changelog";
import { buildAboutReleases } from "../src/core/changelog.ts";

describe("buildAboutReleases", () => {
  test("バージョン単位で分割し内部コミットを除外した SettingsAboutPanel 互換形式へ変換する", () => {
    const releases = buildAboutReleases([
      {
        hash: "aaa1111",
        date: "2026-12-23",
        subject: "Dev: バージョンを v1.0.2 へ更新",
        versionTag: "1.0.2",
      },
      {
        hash: "bbb2222",
        date: "2026-12-23",
        subject: "Add: 複数背景切替に対応",
      },
      {
        hash: "bbb2222",
        date: "2026-12-23",
        subject: "Add: 複数背景切替に対応",
      },
      {
        hash: "ccc3333",
        date: "2026-12-22",
        subject: "Fix: 表示崩れを修正",
        versionTag: "1.0.1",
      },
    ]);

    expect(releases.length).toBe(2);
    expect(releases[0]?.version).toBe("v1.0.2");
    expect(releases[0]?.date).toBe("2026-12-23");
    expect(releases[0]?.commits).toEqual([
      { message: "Add: 複数背景切替に対応" },
    ]);

    const grouped = groupChangelogCommits(releases[0]!.commits);
    expect(grouped.length).toBe(1);
    expect(grouped[0]?.category).toBe("add");
    expect(grouped[0]?.entries[0]?.summary).toBe("複数背景切替に対応");
    expect(releases[1]?.version).toBe("v1.0.1");
    expect(releases[1]?.commits).toEqual([{ message: "Fix: 表示崩れを修正" }]);
  });
});
