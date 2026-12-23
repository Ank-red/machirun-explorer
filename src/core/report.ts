/**
 * 現地調査報告書 PDF 作成・履歴一覧・テンプレート設定・調査中モード制御の Tauri IPC ラッパー。
 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  IS_TAURI,
  readStorageJson,
  readStorageString,
  writeStorageJson,
  writeStorageString,
} from "./platform.ts";
import { DEFAULT_REPORT_TEMPLATE } from "./types.ts";
import type {
  CreateReportInput,
  CreateReportResult,
  DefaultPaths,
  OscConfig,
  PhotoDetectedEvent,
  ReportRecordSummary,
  ReportTemplateSettings,
  SurveyModeResult,
  SurveySettings,
  SurveyStatus,
  VrchatPhotoItem,
} from "./types.ts";

/** フォルダパス設定を永続化する localStorage キー */
const SETTINGS_STORAGE_KEY = "explorer_survey_settings";

/** 公文書 PDF テンプレート設定を永続化する localStorage キー */
const TEMPLATE_STORAGE_KEY = "explorer_report_template";

/** 既定の報告者名を永続化する localStorage キー */
const REPORTER_STORAGE_KEY = "explorer_default_reporter";

/** 新規写真検知イベント名（Rust 側定数と一致） */
const EVENT_PHOTO_DETECTED = "explorer://photo-detected";

/** 監視エラーイベント名（Rust 側定数と一致） */
const EVENT_WATCHER_ERROR = "explorer://watcher-error";

/**
 * テンプレート設定項目から制御文字を取り除き最大長へ丸める
 * @param raw 入力値（部分指定可）
 */
export function normalizeTemplateSettings(
  raw: Partial<ReportTemplateSettings> | null | undefined,
): ReportTemplateSettings {
  const clean = (value: unknown, maxChars: number, fallback = ""): string => {
    if (typeof value !== "string") return fallback;
    const stripped = Array.from(value)
      .filter((ch) => ch.charCodeAt(0) >= 0x20 && ch.charCodeAt(0) !== 0x7f)
      .join("")
      .trim();
    return Array.from(stripped).slice(0, maxChars).join("");
  };

  const docTitle = clean(
    raw?.documentTitle,
    40,
    DEFAULT_REPORT_TEMPLATE.documentTitle,
  );
  const footerName = clean(
    raw?.footerName,
    48,
    DEFAULT_REPORT_TEMPLATE.footerName,
  );

  return {
    organizationName: clean(raw?.organizationName, 64),
    recipientTitle: clean(raw?.recipientTitle, 64),
    documentTitle: docTitle || DEFAULT_REPORT_TEMPLATE.documentTitle,
    stampTop:
      raw?.stampTop === undefined
        ? DEFAULT_REPORT_TEMPLATE.stampTop
        : clean(raw.stampTop, 6),
    stampBottom:
      raw?.stampBottom === undefined
        ? DEFAULT_REPORT_TEMPLATE.stampBottom
        : clean(raw.stampBottom, 6),
    footerName: footerName || DEFAULT_REPORT_TEMPLATE.footerName,
  };
}

/**
 * 報告書操作・写真参照・テンプレート設定・調査中モード切替を担うサービスクラス
 */
export class ReportService {
  /** 保存済みのフォルダパス設定を読み込む */
  static loadSettings(): Partial<SurveySettings> {
    const raw = readStorageJson(SETTINGS_STORAGE_KEY);
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) return {};
    const record = raw as Partial<SurveySettings>;
    return {
      reportsBaseDir:
        typeof record.reportsBaseDir === "string"
          ? record.reportsBaseDir
          : undefined,
      watchDir:
        typeof record.watchDir === "string" ? record.watchDir : undefined,
    };
  }

  /** フォルダパス設定を永続化する */
  static saveSettings(settings: SurveySettings): void {
    writeStorageJson(SETTINGS_STORAGE_KEY, settings);
  }

  /** 保存済みの公文書 PDF テンプレート設定を読み込む */
  static loadTemplateSettings(): ReportTemplateSettings {
    const raw = readStorageJson(TEMPLATE_STORAGE_KEY);
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
      return { ...DEFAULT_REPORT_TEMPLATE };
    }
    return normalizeTemplateSettings(raw as Partial<ReportTemplateSettings>);
  }

  /** 公文書 PDF テンプレート設定を正規化して永続化する */
  static saveTemplateSettings(
    settings: ReportTemplateSettings,
  ): ReportTemplateSettings {
    const normalized = normalizeTemplateSettings(settings);
    writeStorageJson(TEMPLATE_STORAGE_KEY, normalized);
    return normalized;
  }

  /** 保存済みの既定報告者名を読み込む */
  static loadDefaultReporter(): string {
    return readStorageString(REPORTER_STORAGE_KEY, "");
  }

  /** 既定の報告者名を永続化する */
  static saveDefaultReporter(reporter: string): void {
    const trimmed = reporter.trim();
    if (trimmed) {
      writeStorageString(REPORTER_STORAGE_KEY, trimmed);
    }
  }

  /** 本日のローカル日付文字列 (`YYYY-MM-DD`) を返す */
  static todayIsoDate(): string {
    const now = new Date();
    const y = now.getFullYear();
    const m = String(now.getMonth() + 1).padStart(2, "0");
    const d = String(now.getDate()).padStart(2, "0");
    return `${y}-${m}-${d}`;
  }

  /** OS 標準の既定フォルダパスを取得する */
  static async getDefaultPaths(): Promise<DefaultPaths> {
    if (!IS_TAURI) {
      return {
        reportsBaseDir: "",
        watchDir: "",
      };
    }
    return invoke<DefaultPaths>("get_default_paths");
  }

  /** 許可ルート配下の実在ディレクトリを OS の既定アプリで開く */
  static async openDirectory(path: string): Promise<void> {
    if (!IS_TAURI) return;
    await invoke<void>("open_directory", { path });
  }

  /** 許可された報告書保存先配下の実在 PDF ファイルを OS の既定アプリで開く */
  static async openReportPdf(path: string): Promise<void> {
    if (!IS_TAURI) return;
    await invoke<void>("open_report_pdf", { path });
  }

  /** 現在の調査中モード・写真監視・キャッシュ件数・OSC 状態を一括取得する */
  static async getStatus(): Promise<SurveyStatus> {
    if (!IS_TAURI) {
      return {
        surveyMode: false,
        isMonitoring: false,
        watchDir: null,
        cachedPhotoCount: 0,
        osc: {
          isListening: false,
          host: "127.0.0.1",
          recvPort: 9001,
          relayRole: "stopped",
          latestPose: null,
          lastReceivedAt: null,
        },
      };
    }
    return invoke<SurveyStatus>("get_survey_status");
  }

  /** 調査中モード ON/OFF（VRChat 写真監視と OSC 受信の有効／無効）を切り替える */
  static async setSurveyMode(
    enabled: boolean,
    watchDir?: string,
    oscConfig?: OscConfig,
  ): Promise<SurveyModeResult> {
    if (!IS_TAURI) {
      return {
        status: await ReportService.getStatus(),
        warning: null,
      };
    }
    return invoke<SurveyModeResult>("set_survey_mode", {
      enabled,
      watchDir: watchDir?.trim() || null,
      oscConfig: oscConfig ?? null,
    });
  }

  /** VRChat 写真フォルダを Read-Only 走査して一覧を取得する */
  static async listVrchatPhotos(
    watchDir?: string,
    limit = 120,
  ): Promise<VrchatPhotoItem[]> {
    if (!IS_TAURI) return [];
    return invoke<VrchatPhotoItem[]>("list_vrchat_photos", {
      watchDir: watchDir?.trim() || null,
      limit,
    });
  }

  /** 許可ルート内の写真の軽量 JPEG Data URL プレビューを取得する */
  static async getPhotoPreview(
    photoPath: string,
    watchDir?: string,
    reportsBaseDir?: string,
  ): Promise<string> {
    if (!IS_TAURI) return "";
    return invoke<string>("get_photo_preview", {
      photoPath,
      watchDir: watchDir?.trim() || null,
      reportsBaseDir: reportsBaseDir?.trim() || null,
      maxEdge: 960,
    });
  }

  /** セッション非依存で「報告書作成」（汎用公文書 PDF ＋ 控え保存）を実行する */
  static async createReport(
    input: CreateReportInput,
  ): Promise<CreateReportResult> {
    if (!IS_TAURI) {
      throw new Error(
        "PDF 作成・ローカル保存はデスクトップアプリ版でのみ利用できます",
      );
    }
    return invoke<CreateReportResult>("create_report", { input });
  }

  /** ローカル報告書控え一覧を新しい順で取得する */
  static async listLocalReports(
    reportsBaseDir?: string,
  ): Promise<ReportRecordSummary[]> {
    if (!IS_TAURI) return [];
    return invoke<ReportRecordSummary[]>("list_local_reports", {
      reportsBaseDir: reportsBaseDir?.trim() || null,
    });
  }

  /** 写真シャッター検知イベントを購読する */
  static async listenPhotoDetected(
    handler: (payload: PhotoDetectedEvent) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<PhotoDetectedEvent>(EVENT_PHOTO_DETECTED, (event) => {
      handler(event.payload);
    });
  }

  /** 監視エラーイベントを購読する */
  static async listenWatcherError(
    handler: (message: string) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<string>(EVENT_WATCHER_ERROR, (event) => {
      handler(event.payload);
    });
  }

  /** ISO-8601 日時文字列をローカル表記へ整形する */
  static formatTimestamp(iso: string): string {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    return date.toLocaleString("ja-JP", {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hour12: false,
    });
  }

  /** バイトサイズを KB / MB 表記へ整形する */
  static formatBytes(bytes: number): string {
    if (!Number.isFinite(bytes) || bytes < 0) return "0 B";
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  /** 例外値からユーザー向けエラーメッセージを取り出す */
  static extractErrorMessage(err: unknown): string {
    if (typeof err === "string") return err;
    if (err instanceof Error) return err.message;
    return "予期しないエラーが発生しました";
  }
}
