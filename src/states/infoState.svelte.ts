/** ソフトウェア情報画面の状態管理・アップデート確認・変更履歴整形 */
import { openUrl } from "@tauri-apps/plugin-opener";
import { buildAboutReleases, buildReleaseSections } from "../core/changelog.ts";
import { IS_TAURI } from "../core/platform.ts";
import { UpdaterService } from "../core/updater.ts";
import type {
  SettingsChangelogRelease,
  SettingsLicenseItem,
} from "@ankred/toolkit-ui/types";
import type { ReleaseSection } from "../core/changelog.ts";
import type {
  LicenseAttribution,
  UpdateChannel,
  UpdateCheckSummary,
  UpdateProgressEvent,
} from "../core/types.ts";

/** ソフトウェア情報画面で表示するライセンス・OSS 帰属一覧 */
const LICENSE_ATTRIBUTIONS: LicenseAttribution[] = [
  {
    name: "Machirun Explorer",
    license: "GPL-3.0-only",
    description:
      "VRChat 向け汎用現地調査報告書 PDF 作成・Discord テキスト出力・地図閲覧・簡略 VR オーバーレイアプリ本体。",
    url: "https://github.com/Ank-red/machirun-explorer",
  },
  {
    name: "@ankred/toolkit-ui",
    license: "MPL-2.0",
    description:
      "共通タイトルバー・設定ダイアログ・ソフトウェア情報パネル・スクロールレイアウト基盤。",
    url: "https://github.com/Ank-red/toolkit-ui",
  },
  {
    name: "@ankred/toolkit-machirun",
    license: "MPL-2.0",
    description:
      "共通地図キャンバス・背景切替・境界制限・レイヤー検証・経路探索・位置追跡基盤。",
    url: "https://github.com/Ank-red/toolkit-machirun",
  },
  {
    name: "toolkit-vr",
    license: "MPL-2.0",
    description:
      "SteamVR / OpenVR オーバーレイ描画・コントローラ操作・複数アプリ競合調停クレート。",
    url: "https://github.com/Ank-red/toolkit-vr",
  },
  {
    name: "Noto Sans JP",
    license: "SIL OFL 1.1",
    description:
      "UI 本文およびオフライン公文書 PDF 生成向けに同梱しているオープンフォント。",
    url: "https://fonts.google.com/noto/specimen/Noto+Sans+JP",
  },
  {
    name: "Monaspace Neon",
    license: "SIL OFL 1.1",
    description:
      "座標・日時・バージョン・Discord 出力プレビュー向けの等幅オープンフォント。",
    url: "https://monaspace.githubnext.com/",
  },
  {
    name: "Tauri v2 / Svelte 5 / BeerCSS",
    license: "MIT / Apache-2.0",
    description:
      "デスクトップアプリ基盤（Windows / Linux 両対応）および UI フレームワーク。",
    url: "https://v2.tauri.app/",
  },
];

/**
 * ソフトウェア情報画面の状態管理・アップデート確認・外部リンク処理を担うクラス
 */
export class InfoState {
  /** アプリケーションタイトル */
  readonly title = __APP_TITLE__;
  /** アプリケーションバージョン */
  readonly version = __APP_VERSION__;
  /** アプリケーション説明文 */
  readonly description = __APP_DESCRIPTION__;
  /** ライセンス表記 */
  readonly license =
    typeof __APP_LICENSE__ === "string" ? __APP_LICENSE__ : "GPL-3.0-only";
  /** 作者名 */
  readonly authorName = __APP_AUTHOR_NAME__;
  /** 作者 URL */
  readonly authorUrl = __APP_AUTHOR_URL__;
  /** リポジトリ URL */
  readonly repositoryUrl = __APP_REPOSITORY_URL__;
  /** Issues URL */
  readonly issuesUrl: string;
  /** ホームページ URL */
  readonly homepageUrl = __APP_HOMEPAGE__;
  /** ビルド時注入の無害化 README HTML */
  readonly readmeHtml =
    typeof __APP_README_HTML__ === "string" ? __APP_README_HTML__ : "";
  /** ビルド時注入の README 目次 */
  readonly readmeToc = Array.isArray(__APP_README_TOC__)
    ? __APP_README_TOC__
    : [];
  /** ライセンス帰属表示一覧 */
  readonly licenseAttributions: LicenseAttribution[] = LICENSE_ATTRIBUTIONS;
  /** `SettingsAboutPanel` 向けのライセンス表記一覧 */
  readonly aboutLicenses: SettingsLicenseItem[];
  /** `SettingsAboutPanel` 向けの変更履歴一覧 */
  readonly aboutReleases: SettingsChangelogRelease[];
  /** バージョン・カテゴリ別変更履歴 */
  readonly sections: ReleaseSection[];

  /** アップデートチャンネル選択肢 */
  readonly channelOptions: { value: UpdateChannel; label: string }[] = [
    { value: "stable", label: "安定版" },
    { value: "pre-release", label: "プレリリース" },
  ];

  /** 選択中のアップデートチャンネル */
  updateChannel = $state<UpdateChannel>(UpdaterService.getChannel());

  /** 更新確認中フラグ */
  isCheckingUpdate = $state<boolean>(false);

  /** 更新確認の案内メッセージ */
  updateStatusMessage = $state<string>("");

  /** 更新確認時のエラーメッセージ */
  updateErrorMessage = $state<string>("");

  constructor() {
    this.issuesUrl = `${this.repositoryUrl.replace(/\/+$/, "")}/issues`;
    const rawChangelog = __APP_CHANGELOG__ ?? [];
    this.sections = buildReleaseSections(rawChangelog);
    this.aboutReleases = buildAboutReleases(rawChangelog);
    this.aboutLicenses = LICENSE_ATTRIBUTIONS.map((item) => ({
      name: item.name,
      license: item.license,
      copyright: item.description,
      url: item.url,
    }));
  }

  /** ダウンロード進捗バイト表記を整形する */
  formatDownloadBytes(progress: UpdateProgressEvent | null): string {
    if (!progress) return "";
    const dl = UpdaterService.formatBytes(progress.downloadedBytes);
    if (progress.totalBytes && progress.totalBytes > 0) {
      return `${dl} / ${UpdaterService.formatBytes(progress.totalBytes)}`;
    }
    return dl;
  }

  /** 外部 URL を OS 既定ブラウザで開く */
  async openExternalUrl(url: string): Promise<void> {
    const trimmed = url.trim();
    if (!trimmed) return;
    if (!IS_TAURI) {
      window.open(trimmed, "_blank", "noopener,noreferrer");
      return;
    }
    try {
      await openUrl(trimmed);
    } catch {
      window.open(trimmed, "_blank", "noopener,noreferrer");
    }
  }

  /** 更新チャンネルを変更して再確認する */
  async changeChannel(
    nextChannel: UpdateChannel,
    onResult: (summary: UpdateCheckSummary) => void,
    isUpdating: boolean,
  ): Promise<void> {
    this.updateChannel = nextChannel;
    UpdaterService.setChannel(nextChannel);
    onResult({ sameMajor: null, majorUpgrade: null });
    this.updateStatusMessage = "";
    this.updateErrorMessage = "";
    await this.checkUpdate(onResult, isUpdating);
  }

  /** 手動で最新アップデートを確認する */
  async checkUpdate(
    onResult: (summary: UpdateCheckSummary) => void,
    isUpdating: boolean,
  ): Promise<void> {
    if (!IS_TAURI || this.isCheckingUpdate || isUpdating) return;
    this.isCheckingUpdate = true;
    this.updateStatusMessage = "";
    this.updateErrorMessage = "";
    try {
      const summary = await UpdaterService.checkAllUpdates(
        this.updateChannel,
        true,
      );
      onResult(summary);
      if (!summary.sameMajor) {
        const notice = UpdaterService.getLastCheckNotice();
        if (notice) {
          this.updateStatusMessage = notice;
        } else if (summary.majorUpgrade) {
          const currentMajor = this.version.split(".")[0] || "1";
          this.updateStatusMessage = `お使いの ${this.title} (v${this.version}) は現在の v${currentMajor} 系で最新です。`;
        } else {
          this.updateStatusMessage = `お使いの ${this.title} (v${this.version}) は最新です。`;
        }
      }
    } catch (err) {
      this.updateErrorMessage =
        err instanceof Error ? err.message : String(err);
    } finally {
      this.isCheckingUpdate = false;
    }
  }
}
