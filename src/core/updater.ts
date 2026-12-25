/** アプリケーション自動アップデートの確認・ダウンロード・適用アダプタ（`@ankred/toolkit-ui/updater` 利用） */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { relaunch } from "@tauri-apps/plugin-process";
import {
  ALLOWED_RELEASE_DOWNLOAD_HOSTS,
  classifyVersionUpgrade,
  compareReleaseSemver,
  createUpdateController,
  formatByteSize,
  parseSemverTag,
  selectUpdateEndpointsFromReleases,
  validateReleaseDownloadUrl,
} from "@ankred/toolkit-ui/updater";
import type {
  SelectedUpdateEndpoints,
  UpdateBackendCheckResult,
  UpdateCheckOutcome,
  UpdateController,
} from "@ankred/toolkit-ui/updater";
import { IS_TAURI } from "./platform.ts";
import type {
  UpdateChannel,
  UpdateCheckSummary,
  UpdateProgressEvent,
  UpdateScope,
} from "./types.ts";

export {
  ALLOWED_RELEASE_DOWNLOAD_HOSTS,
  classifyVersionUpgrade,
  compareReleaseSemver,
  formatByteSize,
  parseSemverTag,
  selectUpdateEndpointsFromReleases,
  validateReleaseDownloadUrl,
  type SelectedUpdateEndpoints,
};

/** 選択中のアップデートチャンネルを保持する localStorage キー */
const CHANNEL_STORAGE_KEY = "explorer_update_channel";

/** 安定版チャンネル用のフォールバック固定エンドポイント */
const STABLE_ENDPOINT =
  "https://github.com/Ank-red/machirun-explorer/releases/latest/download/latest.json";

/** GitHub Releases 一覧 API */
const GITHUB_RELEASES_API =
  "https://api.github.com/repos/Ank-red/machirun-explorer/releases?per_page=100";

/** Rust 側から構造化進捗イベントを受信するイベント名 */
const EVENT_UPDATE_PROGRESS = "explorer://update-progress";

/** 共通ヘッドレス更新コントローラの Explorer インスタンス */
export const updaterController: UpdateController = createUpdateController({
  appVersion:
    typeof __APP_VERSION__ === "string" ? __APP_VERSION__ : "0.0.0-test",
  channelStorageKey: CHANNEL_STORAGE_KEY,
  releasesApiUrl: GITHUB_RELEASES_API,
  stableFallbackEndpoint: STABLE_ENDPOINT,
  isSupported: () => IS_TAURI,
  checkEndpoint: async (endpoint) =>
    invoke<UpdateBackendCheckResult>("check_update_with_endpoint", {
      endpoint,
    }),
  installEndpoint: async ({ endpoint, expectedVersion, onProgress }) => {
    const unlisten = await listen<UpdateProgressEvent>(
      EVENT_UPDATE_PROGRESS,
      (event) => {
        onProgress?.(event.payload);
      },
    );
    try {
      return await invoke<{ readonly shouldRelaunch: boolean }>(
        "install_update_with_endpoint",
        { endpoint, expectedVersion },
      );
    } finally {
      unlisten();
    }
  },
  relaunchApp: async () => {
    await relaunch();
  },
});

function toSummary(outcome: UpdateCheckOutcome): UpdateCheckSummary {
  return {
    sameMajor: outcome.sameMajor
      ? {
          version: outcome.sameMajor.version,
          body: outcome.sameMajor.body,
          date: outcome.sameMajor.date,
        }
      : null,
    majorUpgrade: outcome.majorUpgrade
      ? {
          version: outcome.majorUpgrade.version,
          body: outcome.majorUpgrade.body,
          date: outcome.majorUpgrade.date,
        }
      : null,
  };
}

/** 現在のアップデートチャンネルを取得する */
export function getUpdateChannel(): UpdateChannel {
  return updaterController.getChannel();
}

/** アップデートチャンネルを保存し確認状態をリセットする */
export function setUpdateChannel(channel: UpdateChannel): void {
  updaterController.setChannel(channel);
}

/** 直近の更新確認で設定された案内メッセージを取得する */
export function getLastUpdateCheckNotice(): string {
  return updaterController.getLastCheckNotice();
}

/** 同一メジャー内の更新とメジャー引き上げ更新を分離確認する（古い世代応答時は `stale: true`） */
export async function checkAllUpdates(
  channel?: UpdateChannel,
  throwOnError: boolean = false,
): Promise<{
  readonly summary: UpdateCheckSummary;
  readonly notice: string;
  readonly stale: boolean;
}> {
  const outcome = await updaterController.check(channel, { throwOnError });
  return {
    summary: toSummary(outcome),
    notice: outcome.notice,
    stale: outcome.stale,
  };
}

/** 承認済みのアップデートをダウンロード・インストールする */
export async function downloadAndInstallUpdate(
  onProgress?: (progress: UpdateProgressEvent) => void,
  scope: UpdateScope = "same-major",
): Promise<void> {
  await updaterController.install(scope, onProgress);
}
