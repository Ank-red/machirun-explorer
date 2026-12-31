/** セッション非依存の報告書作成・テンプレート設定・調査中モード・OSC 状態管理クラス。 */
import type { UnlistenFn } from "@tauri-apps/api/event";
import type { ToneRole } from "aquarim";
import { ToastState } from "aquarim/svelte";
import {
  copyDiscordReport,
  countDiscordChars,
  DISCORD_MAX_CHARS,
  formatDiscordReport,
} from "../core/discordReport.ts";
import { OscService, resolveSurveyStatusOscConfig } from "../core/osc.ts";
import { IS_TAURI } from "../core/platform.ts";
import { ReportService } from "../core/report.ts";
import { DEFAULT_REPORT_TEMPLATE } from "../core/types.ts";
import type {
  AppMode,
  CreateReportResult,
  OscConfig,
  OscRelayRole,
  Pose,
  ReportTemplateSettings,
  SurveyStatus,
  VrchatPhotoItem,
} from "../core/types.ts";

function resolveSurveyModeLabel(
  surveyMode: boolean,
  isMonitoring: boolean,
): string {
  if (!surveyMode) return "待機中 (OFF)";
  return isMonitoring ? "調査中 (ON)" : "調査中 (OSC のみ)";
}

function resolveSelectedPhotoPoseStatus(
  photo: VrchatPhotoItem | null,
): "cached" | "not_found" | undefined {
  if (!photo) return undefined;
  return photo.poseCached ? "cached" : "not_found";
}

function formatOscToggleNotice(status: {
  isListening: boolean;
  relayRole: OscRelayRole;
  host: string;
  recvPort: number;
  boundPort?: number | null;
}): string {
  if (!status.isListening) {
    return "OSC 受信を停止しポートを解放しました";
  }
  if (status.relayRole === "oscquery") {
    const portText = status.boundPort ?? "自動";
    return `OSC 自動割当受信を開始しました (${status.host}:${portText})`;
  }
  if (status.relayRole === "follower") {
    return `OSC 共有受信を開始しました (${status.host}:${status.recvPort})`;
  }
  return `OSC 受信を開始しました (${status.host}:${status.recvPort})`;
}

/** 報告書作成画面および調査中モード・OSC 受信の状態管理クラス */
export class ReportState {
  // --- Navigation & Form State ---

  /** 現在の表示タブ */
  currentMode = $state<AppMode>("report");

  /** 汎用公文書 PDF テンプレート設定 */
  template = $state<ReportTemplateSettings>(
    ReportService.loadTemplateSettings(),
  );

  /** 文書番号（任意） */
  reportDocumentNumber = $state<string>("");

  /** 報告日 (`YYYY-MM-DD`) */
  reportDate = $state<string>(ReportService.todayIsoDate());

  /** 調査件名（必須） */
  reportTitle = $state<string>("");

  /** 報告者名 */
  reportReporter = $state<string>(ReportService.loadDefaultReporter());

  /** 対象地区・区分 */
  reportArea = $state<string>("");

  /** 調査報告内容・所見 */
  reportSummary = $state<string>("");

  /** 控えフォルダへメタデータ除去済み写真ファイルを複製するか */
  copyPhotoLocally = $state<boolean>(false);

  /** 直近に作成した報告書の出力結果 */
  lastReportResult = $state<CreateReportResult | null>(null);

  /** PDF 生成中フラグ */
  isCreatingReport = $state<boolean>(false);

  // --- Photo & Folder State ---

  /** 報告書控えの保存先ベースディレクトリ */
  reportsBaseDir = $state<string>("");

  /** VRChat スクリーンショット監視先ディレクトリ */
  watchDir = $state<string>("");

  /** 取得済み VRChat 写真一覧 */
  vrchatPhotos = $state<VrchatPhotoItem[]>([]);

  /** 写真一覧読み込み中フラグ */
  isLoadingPhotos = $state<boolean>(false);

  /** 選択中の写真ファイルパス */
  selectedPhotoPath = $state<string | null>(null);

  /** 選択写真の軽量 JPEG Data URL プレビュー */
  selectedPhotoPreviewUrl = $state<string>("");

  /** プレビュー読み込み中フラグ */
  isLoadingPhotoPreview = $state<boolean>(false);

  // --- Survey Mode & OSC State ---

  /** 調査中モード（VRChat 写真監視＋OSC 受信スイッチ） */
  surveyMode = $state<boolean>(false);

  /** 写真フォルダ監視が有効かどうか */
  isMonitoring = $state<boolean>(false);

  /** バックエンドメモリ上の座標キャッシュ件数 */
  cachedPhotoCount = $state<number>(0);

  /** OSC 受信設定（ループバック限定） */
  oscConfig = $state<OscConfig>(OscService.loadConfig());

  /** OSC UDP 受信稼働中フラグ */
  isOscListening = $state<boolean>(false);

  /** 実効バインド中のローカル UDP ポート番号（稼働中のみ） */
  oscBoundPort = $state<number | null>(null);

  /** OSC 共有リレー上の現在役割 */
  oscRelayRole = $state<OscRelayRole>("stopped");

  /** 直近で受信した OSC 生座標・姿勢 */
  latestPose = $state<Pose | null>(null);

  /** 直近の OSC 座標受信日時 */
  lastPoseReceivedAt = $state<string | null>(null);

  /** 起動時の初期化中フラグ */
  isInitializing = $state<boolean>(true);

  /** 調査中モード／OSC 切替中フラグ */
  isBusy = $state<boolean>(false);

  /** OSC 受信の個別切替中フラグ */
  isTogglingOsc = $state<boolean>(false);

  // --- Feedback State ---

  /** 通知スナックバーの文言 */
  noticeMessage = $state<string>("");

  /** 直近のエラーメッセージ */
  errorMessage = $state<string>("");

  /** Top Layer 自動消去トースト通知ストア */
  readonly toasts = new ToastState();

  private noticeTimer: ReturnType<typeof setTimeout> | null = null;

  // --- Derived ---

  /** 選択中の写真メタ情報 */
  readonly selectedPhoto: VrchatPhotoItem | null;

  /** 「報告書作成」を実行できるか（デスクトップ版・件名入力済み） */
  readonly canCreateReport: boolean;

  /** 有効な OSC 座標を受信済みかどうか */
  readonly hasPose: boolean;

  /** 調査中モードの状態ラベル */
  readonly surveyModeLabel: string;

  /** OSC 受信の状態ラベル */
  readonly oscStatusLabel: string;

  /** OSC 共有リレー役割の日本語ラベル */
  readonly oscRelayRoleLabel: string;

  /** 最終 OSC 受信時刻の整形文字列 */
  readonly lastPoseTimeLabel: string;

  /** Discord 貼り付け用 Markdown プレビュー文字列（座標非記載・2,000 文字制限済み） */
  readonly discordMarkdownPreview: string;

  /** Discord プレビュー文字列の文字数 */
  readonly discordCharCount: number;

  /** Discord 文字数上限 */
  readonly discordMaxChars = DISCORD_MAX_CHARS;

  /** 座標表示ラベル群 */
  readonly poseXLabel: string;
  readonly poseYLabel: string;
  readonly poseZLabel: string;
  readonly poseRxLabel: string;
  readonly poseRyLabel: string;
  readonly poseRzLabel: string;

  constructor() {
    this.selectedPhoto = $derived(
      this.vrchatPhotos.find((p) => p.path === this.selectedPhotoPath) ?? null,
    );
    this.canCreateReport = $derived(
      IS_TAURI &&
        !this.isInitializing &&
        !this.isCreatingReport &&
        this.reportTitle.trim().length > 0,
    );
    this.hasPose = $derived(this.latestPose !== null);
    this.surveyModeLabel = $derived(
      resolveSurveyModeLabel(this.surveyMode, this.isMonitoring),
    );
    this.oscRelayRoleLabel = $derived(
      OscService.relayRoleLabel(this.oscRelayRole),
    );
    this.oscStatusLabel = $derived.by(() => {
      if (this.oscRelayRole === "conflict") return "OSC ポート競合";
      if (!this.isOscListening) return "OSC 停止中";
      if (this.oscRelayRole === "follower") {
        return this.hasPose ? "OSC 共有受信中" : "OSC 共有待機中";
      }
      return this.hasPose ? "OSC 受信中" : "OSC 待機中";
    });
    this.lastPoseTimeLabel = $derived(
      OscService.formatReceivedTime(this.lastPoseReceivedAt),
    );
    this.discordMarkdownPreview = $derived(
      formatDiscordReport({
        organizationName: this.template.organizationName,
        documentTitle: this.template.documentTitle,
        documentNumber: this.reportDocumentNumber,
        reportDate: this.reportDate,
        title: this.reportTitle,
        reporter: this.reportReporter,
        area: this.reportArea,
        summary: this.reportSummary,
        sourcePhotoName: this.selectedPhoto?.fileName ?? null,
        poseStatus: resolveSelectedPhotoPoseStatus(this.selectedPhoto),
      }),
    );
    this.discordCharCount = $derived(
      countDiscordChars(this.discordMarkdownPreview),
    );
    this.poseXLabel = $derived(OscService.formatCoord(this.latestPose?.x));
    this.poseYLabel = $derived(OscService.formatCoord(this.latestPose?.y));
    this.poseZLabel = $derived(OscService.formatCoord(this.latestPose?.z));
    this.poseRxLabel = $derived(OscService.formatAngle(this.latestPose?.rx));
    this.poseRyLabel = $derived(OscService.formatAngle(this.latestPose?.ry));
    this.poseRzLabel = $derived(OscService.formatAngle(this.latestPose?.rz));
  }

  /** 初期状態読込およびバックエンドイベント購読を開始する */
  mount(): () => void {
    void this.initialize();

    let disposed = false;
    const unlisteners: UnlistenFn[] = [];
    const register = (promise: Promise<UnlistenFn>): void => {
      promise
        .then((unlisten) => {
          if (disposed) unlisten();
          else unlisteners.push(unlisten);
        })
        .catch(() => {});
    };

    if (IS_TAURI) {
      register(
        ReportService.listenPhotoDetected((payload) => {
          if (disposed) return;
          this.cachedPhotoCount = payload.cachedPhotoCount;
          void this.refreshPhotos(payload.path);
          this.showNotice(
            payload.poseCached
              ? `撮影検知: ${payload.fileName}（OSC座標をメモリにキャッシュしました）`
              : `撮影検知: ${payload.fileName}（座標: 未取得）`,
          );
        }),
      );
      register(
        ReportService.listenWatcherError((message) => {
          if (!disposed) this.errorMessage = message;
        }),
      );
      register(
        OscService.listenPose((payload) => {
          if (disposed) return;
          this.latestPose = payload.pose;
          this.lastPoseReceivedAt = payload.receivedAt;
        }),
      );
      register(
        OscService.listenStatus((status) => {
          if (disposed) return;
          this.isOscListening = status.isListening;
          this.oscBoundPort = status.isListening
            ? (status.boundPort ?? null)
            : null;
          this.oscRelayRole = status.relayRole;
          this.oscConfig = resolveSurveyStatusOscConfig(
            $state.snapshot(this.oscConfig),
            status,
          );
          if (status.latestPose) {
            this.latestPose = status.latestPose;
          }
          if (status.lastReceivedAt) {
            this.lastPoseReceivedAt = status.lastReceivedAt;
          }
        }),
      );
    }

    return () => {
      disposed = true;
      for (const unlisten of unlisteners) {
        unlisten();
      }
      if (this.noticeTimer) {
        clearTimeout(this.noticeTimer);
        this.noticeTimer = null;
      }
    };
  }

  /** タブを切り替える */
  handleChangeMode(nextMode: AppMode): boolean {
    if (this.currentMode === nextMode) return false;
    this.errorMessage = "";
    this.currentMode = nextMode;
    return true;
  }

  /** フォルダ設定を永続化する */
  handleSaveSettings(): void {
    ReportService.saveSettings({
      reportsBaseDir: this.reportsBaseDir.trim(),
      watchDir: this.watchDir.trim(),
    });
  }

  /** 公文書 PDF テンプレート設定を正規化・保存する */
  handleSaveTemplate(options?: { silent?: boolean }): void {
    this.template = ReportService.saveTemplateSettings(
      $state.snapshot(this.template),
    );
    if (!options?.silent) {
      this.showNotice("公文書テンプレート設定を保存しました");
    }
  }

  /** 公文書 PDF テンプレート設定を既定値へ戻す */
  handleResetTemplate(): void {
    this.template = ReportService.saveTemplateSettings({
      ...DEFAULT_REPORT_TEMPLATE,
    });
    this.showNotice("公文書テンプレート設定を既定値へ戻しました");
  }

  /** 作成中の報告書を Discord 貼り付け用 Markdown としてコピーする */
  async handleCopyDiscordDraft(): Promise<void> {
    const ok = await copyDiscordReport(this.discordMarkdownPreview);
    if (ok) {
      this.showNotice("Discord 用 Markdown テキストをコピーしました");
    } else {
      this.errorMessage = "クリップボードへのコピーに失敗しました";
    }
  }

  /** セッション非依存でオフライン公文書 PDF 報告書を作成する */
  async handleCreateReport(): Promise<boolean> {
    if (!this.canCreateReport) return false;
    this.isCreatingReport = true;
    this.errorMessage = "";

    try {
      this.handleSaveSettings();
      const savedTemplate = ReportService.saveTemplateSettings(
        $state.snapshot(this.template),
      );
      this.template = savedTemplate;
      ReportService.saveDefaultReporter(this.reportReporter);

      const res = await ReportService.createReport({
        reportsBaseDir: this.reportsBaseDir.trim(),
        documentNumber: this.reportDocumentNumber.trim(),
        reportDate: this.reportDate.trim() || ReportService.todayIsoDate(),
        title: this.reportTitle.trim(),
        reporter: this.reportReporter.trim(),
        area: this.reportArea.trim(),
        summary: this.reportSummary.trim(),
        template: savedTemplate,
        selectedPhotoPath: this.selectedPhotoPath,
        copyPhotoLocally: this.copyPhotoLocally,
      });

      this.lastReportResult = res;
      this.showNotice(
        `公文書 PDF を保存しました (${res.pageCount} ページ): ${res.record.id}`,
      );
      return true;
    } catch (err) {
      this.errorMessage = ReportService.extractErrorMessage(err);
      return false;
    } finally {
      this.isCreatingReport = false;
    }
  }

  /** 調査中モード ON/OFF を切り替える（写真監視＋OSC 受信） */
  async handleToggleSurveyMode(nextEnabled?: boolean): Promise<void> {
    if (!IS_TAURI || this.isBusy) return;
    const target = nextEnabled ?? !this.surveyMode;
    this.isBusy = true;
    this.errorMessage = "";

    try {
      this.handleSaveSettings();
      let oscSnapshot = $state.snapshot(this.oscConfig);
      if (target) {
        oscSnapshot = OscService.validateConfig(oscSnapshot);
        this.oscConfig = oscSnapshot;
        OscService.saveConfig(oscSnapshot);
      }
      const result = await ReportService.setSurveyMode(
        target,
        this.watchDir.trim(),
        oscSnapshot,
      );
      this.applySurveyStatus(result.status);
      if (result.warning) {
        this.errorMessage = result.warning;
        this.showNotice(result.warning, "warning");
      } else {
        this.showNotice(
          result.status.surveyMode
            ? "調査中モードを ON にしました（写真監視・OSC 受信有効）"
            : "調査中モードを OFF にしました",
        );
      }
    } catch (err) {
      const msg = ReportService.extractErrorMessage(err);
      this.errorMessage = msg;
      this.showNotice(msg, "error");
    } finally {
      this.isBusy = false;
    }
  }

  /** OSC 受信を個別に ON/OFF 切り替える */
  async handleToggleOsc(nextEnabled?: boolean): Promise<void> {
    if (!IS_TAURI || this.isTogglingOsc) return;
    const target = nextEnabled ?? !this.isOscListening;
    this.isTogglingOsc = true;
    this.errorMessage = "";

    try {
      const rawSnapshot = $state.snapshot(this.oscConfig);
      const snapshot = target
        ? OscService.validateConfig(rawSnapshot)
        : rawSnapshot;
      if (target) {
        this.oscConfig = snapshot;
        OscService.saveConfig(snapshot);
      }
      const status = target
        ? await OscService.start(snapshot)
        : await OscService.stop();
      this.isOscListening = status.isListening;
      this.oscBoundPort = status.isListening
        ? (status.boundPort ?? null)
        : null;
      this.oscRelayRole = status.relayRole;
      if (status.isListening) {
        this.oscConfig = {
          mode: status.mode ?? snapshot.mode ?? "auto",
          host: status.host,
          recvPort: status.recvPort,
        };
      }
      this.latestPose = status.latestPose;
      this.lastPoseReceivedAt = status.lastReceivedAt;
      this.showNotice(formatOscToggleNotice(status));
    } catch (err) {
      if (target) {
        this.isOscListening = false;
        this.oscBoundPort = null;
        const latest = await OscService.getStatus().catch(() => null);
        this.oscRelayRole = latest?.relayRole ?? "conflict";
      }
      const msg = ReportService.extractErrorMessage(err);
      this.errorMessage = msg;
      this.showNotice(msg, "error");
    } finally {
      this.isTogglingOsc = false;
    }
  }

  /** OSC 接続設定を保存して稼働中であれば再起動する */
  async handleApplyOscConfig(): Promise<void> {
    if (this.isTogglingOsc) return;
    const snapshot = $state.snapshot(this.oscConfig);
    try {
      const saved = await OscService.saveSharedConfig(snapshot);
      this.oscConfig = saved;
    } catch (err) {
      const msg = ReportService.extractErrorMessage(err);
      this.errorMessage = msg;
      this.showNotice(msg, "error");
      return;
    }
    if (this.isOscListening) {
      await this.handleToggleOsc(true);
    } else {
      this.showNotice("OSC 設定を保存しました");
    }
  }

  /** VRChat 写真フォルダ一覧を再読込する */
  async refreshPhotos(autoSelectPath?: string): Promise<void> {
    if (!IS_TAURI) return;
    this.isLoadingPhotos = true;
    try {
      const photos = await ReportService.listVrchatPhotos(
        this.watchDir.trim(),
        120,
      );
      this.vrchatPhotos = photos;
      if (autoSelectPath && photos.some((p) => p.path === autoSelectPath)) {
        await this.selectPhoto(autoSelectPath);
      } else if (
        this.selectedPhotoPath &&
        !photos.some((p) => p.path === this.selectedPhotoPath)
      ) {
        this.selectedPhotoPath = null;
        this.selectedPhotoPreviewUrl = "";
      }
    } catch (err) {
      this.errorMessage = ReportService.extractErrorMessage(err);
    } finally {
      this.isLoadingPhotos = false;
    }
  }

  /** 添付写真を選択してプレビューを取得する */
  async selectPhoto(photoPath: string | null): Promise<void> {
    const normalized = photoPath?.trim() || null;
    this.selectedPhotoPath = normalized;
    if (!normalized) {
      this.selectedPhotoPreviewUrl = "";
      return;
    }
    this.isLoadingPhotoPreview = true;
    try {
      const url = await ReportService.getPhotoPreview(
        normalized,
        this.watchDir.trim(),
        this.reportsBaseDir.trim(),
      );
      if (this.selectedPhotoPath === normalized) {
        this.selectedPhotoPreviewUrl = url;
      }
    } catch (err) {
      this.selectedPhotoPreviewUrl = "";
      this.errorMessage = ReportService.extractErrorMessage(err);
    } finally {
      this.isLoadingPhotoPreview = false;
    }
  }

  /** バックエンドの現在状態を再同期する（VR オーバーレイ操作後など） */
  async refreshSurveyStatus(): Promise<void> {
    if (!IS_TAURI) return;
    try {
      const status = await ReportService.getStatus();
      this.applySurveyStatus(status);
    } catch {
      // 再同期失敗は無視
    }
  }

  /** 許可ルート配下の実在ディレクトリを OS 既定アプリで開く */
  async handleOpenDirectory(path: string): Promise<void> {
    if (!IS_TAURI) return;
    this.errorMessage = "";
    try {
      await ReportService.openDirectory(path);
    } catch (err) {
      this.errorMessage = ReportService.extractErrorMessage(err);
    }
  }

  /** 許可された報告書保存先配下の実在 PDF ファイルを OS 既定アプリで開く */
  async handleOpenReportPdf(path: string): Promise<void> {
    if (!IS_TAURI) return;
    this.errorMessage = "";
    try {
      await ReportService.openReportPdf(path);
    } catch (err) {
      this.errorMessage = ReportService.extractErrorMessage(err);
    }
  }

  /** 通知トーストを一定時間表示する */
  showNotice(message: string, tone: ToneRole = "info"): void {
    this.noticeMessage = message;
    this.toasts.push({ message, tone });
    if (this.noticeTimer) {
      clearTimeout(this.noticeTimer);
    }
    this.noticeTimer = setTimeout(() => {
      if (this.noticeMessage === message) {
        this.noticeMessage = "";
      }
      this.noticeTimer = null;
    }, 4000);
  }

  /** エラーバナーを閉じる */
  clearError(): void {
    this.errorMessage = "";
  }

  private async initialize(): Promise<void> {
    this.isInitializing = true;
    try {
      if (!IS_TAURI) {
        this.isInitializing = false;
        return;
      }
      const saved = ReportService.loadSettings();
      const [defaults, status, sharedOsc] = await Promise.all([
        ReportService.getDefaultPaths(),
        ReportService.getStatus(),
        OscService.getSharedConfig().catch(() => null),
      ]);
      if (sharedOsc && !status.osc.isListening) {
        this.oscConfig = sharedOsc;
        OscService.saveConfig(sharedOsc);
      }
      this.reportsBaseDir = saved.reportsBaseDir || defaults.reportsBaseDir;
      this.watchDir = status.watchDir || saved.watchDir || defaults.watchDir;
      this.applySurveyStatus(status);
      await this.refreshPhotos();
    } catch (err) {
      this.errorMessage = ReportService.extractErrorMessage(err);
    } finally {
      this.isInitializing = false;
    }
  }

  private applySurveyStatus(status: SurveyStatus): void {
    this.surveyMode = status.surveyMode;
    this.isMonitoring = status.isMonitoring;
    this.cachedPhotoCount = status.cachedPhotoCount;
    this.isOscListening = status.osc.isListening;
    this.oscBoundPort = status.osc.isListening
      ? (status.osc.boundPort ?? null)
      : null;
    this.oscRelayRole = status.osc.relayRole;
    this.oscConfig = resolveSurveyStatusOscConfig(
      $state.snapshot(this.oscConfig),
      status.osc,
    );
    this.latestPose = status.osc.latestPose;
    this.lastPoseReceivedAt = status.osc.lastReceivedAt;
  }
}
