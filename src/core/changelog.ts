/** ビルド時注入コミット履歴（`releases` 形式）の整形ヘルパー */
import { classifyChangelogCommit } from "@ankred/toolkit-ui/changelog";
import type { SettingsChangelogRelease } from "@ankred/toolkit-ui/types";

/** `__APP_CHANGELOG__` 生リリース入力の最小互換型 */
export interface RawChangelogRelease {
  /** リリースバージョン名（例: `"v1.0.3"` / `"最新 / 未リリース"`） */
  readonly version?: string;
  /** リリース日付（`YYYY-MM-DD`） */
  readonly date?: string;
  /** コミット一覧 */
  readonly commits?: ReadonlyArray<
    string | { readonly message?: string; readonly subject?: string }
  >;
}

/**
 * ビルド時注入の変更履歴（`releases` 形式）から内部開発コミット（`Dev:` 等）を除外し、
 * `SettingsAboutPanel` 向けのリリース配列へ変換する
 * @param rawReleases ビルド時注入のリリース別変更履歴
 */
export function buildAboutReleases(
  rawReleases: readonly RawChangelogRelease[],
): SettingsChangelogRelease[] {
  const result: SettingsChangelogRelease[] = [];
  for (const rel of rawReleases) {
    const version = (rel.version ?? "").trim();
    if (!version) continue;
    const commits: { message: string }[] = [];
    for (const item of rel.commits ?? []) {
      const message = (
        typeof item === "string" ? item : (item.message ?? item.subject ?? "")
      ).trim();
      if (!message) continue;
      if (classifyChangelogCommit(message) === "dev") continue;
      if (
        /^(?:chore|ci|test|build)(?:\([^)]*\))?!?\s*[:：]/i.test(message) ||
        /^v?[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$/i.test(message)
      ) {
        continue;
      }
      commits.push({ message });
    }
    if (commits.length === 0) continue;
    result.push({
      version,
      ...(rel.date ? { date: rel.date } : {}),
      commits,
    });
  }
  return result;
}
