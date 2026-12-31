/** 変更履歴整形ヘルパー（`AboutPanel` 連携形式含む）の単体テスト。 */
import { describe, expect, test } from "bun:test";
import {
  buildAboutReleases,
  buildAquarimReleaseNotes,
} from "../src/core/changelog.ts";

describe("buildAboutReleases & buildAquarimReleaseNotes", () => {
  test("releases 形式の履歴から内部コミットを除外し AboutPanel 互換形式へ変換する", () => {
    const raw = [
      {
        version: "v1.0.2",
        date: "2026-12-23",
        commits: [
          { message: "Dev: バージョンを v1.0.2 へ更新" },
          { message: "Add: 複数背景切替に対応" },
          { message: "v1.0.2" },
        ],
      },
      {
        version: "v1.0.1",
        date: "2026-12-22",
        commits: [{ message: "Fix: 表示崩れを修正" }],
      },
      {
        version: "v1.0.0",
        date: "2026-12-21",
        commits: [{ message: "Dev: 内部整理のみ" }],
      },
    ];

    const releases = buildAboutReleases(raw);
    expect(releases.length).toBe(2);
    expect(releases[0]?.version).toBe("v1.0.2");
    expect(releases[0]?.date).toBe("2026-12-23");
    expect(releases[0]?.commits).toEqual([
      { message: "Add: 複数背景切替に対応" },
    ]);
    expect(releases[1]?.version).toBe("v1.0.1");
    expect(releases[1]?.commits).toEqual([{ message: "Fix: 表示崩れを修正" }]);

    const notes = buildAquarimReleaseNotes(raw);
    expect(notes.length).toBe(2);
    expect(notes[0]?.groups?.[0]?.id).toBe("add");
    expect(notes[0]?.groups?.[0]?.items).toEqual(["複数背景切替に対応"]);
  });
});
