/** ビルド時注入コミット履歴（`releases` 形式）の整形ヘルパー */
import { buildAboutChangelogReleases } from "@ankred/toolkit-ui/changelog";
import type { RawChangelogRelease } from "@ankred/toolkit-ui/changelog";
import type { SettingsChangelogRelease } from "@ankred/toolkit-ui/types";

export type { RawChangelogRelease };

const BARE_SEMVER_PATTERN = /^v?\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/i;

/**
 * ビルド時注入の変更履歴（`releases` 形式）から内部開発コミット（`Dev:` 等）および
 * バージョン表記のみのコミットを除外し、`SettingsAboutPanel` 向けのリリース配列へ変換する
 *
 * @param rawReleases ビルド時注入のリリース別変更履歴
 */
export function buildAboutReleases(
  rawReleases: readonly RawChangelogRelease[],
): SettingsChangelogRelease[] {
  const filtered = rawReleases.map((release) => ({
    ...release,
    commits: (release.commits ?? []).filter((commit) => {
      const text =
        typeof commit === "string"
          ? commit
          : (commit.message ?? commit.subject ?? "");
      return !BARE_SEMVER_PATTERN.test(text.trim());
    }),
  }));
  return buildAboutChangelogReleases(filtered);
}
