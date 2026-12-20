/**
 * ローカル報告書履歴一覧・PDF 閲覧・Discord テキストコピー状態管理クラス。
 */
import {
  copyDiscordReport,
  formatDiscordReport,
} from "../core/discordReport.ts";
import { IS_TAURI } from "../core/platform.ts";
import { ReportService } from "../core/report.ts";
import type { ReportRecordSummary } from "../core/types.ts";

/** HistoryState が親状態と連携するためのコールバック群 */
export interface HistoryStateDeps {
  /** 現在の報告書控えベースディレクトリを返す */
  getReportsBaseDir: () => string;
  /** 通知メッセージ表示コールバック */
  onNotice: (message: string) => void;
  /** エラーメッセージ表示コールバック */
  onError: (message: string) => void;
}

/**
 * 作成済み報告書履歴一覧と Discord コピー処理を担う状態管理クラス
 */
export class HistoryState {
  /** ローカル報告書サマリー一覧（新しい順） */
  reports = $state<ReportRecordSummary[]>([]);

  /** 一覧読み込み中フラグ */
  isLoading = $state<boolean>(false);

  /** 直近で Discord コピーを完了した報告書 ID */
  copiedReportId = $state<string | null>(null);

  private readonly deps: HistoryStateDeps;
  private copiedTimer: ReturnType<typeof setTimeout> | null = null;

  constructor(deps: HistoryStateDeps) {
    this.deps = deps;
  }

  /** ローカル報告書一覧を再取得する */
  async refreshReports(): Promise<void> {
    if (!IS_TAURI) return;
    this.isLoading = true;
    try {
      this.reports = await ReportService.listLocalReports(
        this.deps.getReportsBaseDir().trim(),
      );
    } catch (err) {
      this.deps.onError(ReportService.extractErrorMessage(err));
    } finally {
      this.isLoading = false;
    }
  }

  /** 指定報告書の Discord 貼り付け用 Markdown テキストをコピーする */
  async copyReportForDiscord(report: ReportRecordSummary): Promise<void> {
    const text = formatDiscordReport({
      organizationName: report.organizationName,
      documentTitle: report.documentTitle,
      documentNumber: report.documentNumber,
      reportDate: report.reportDate,
      title: report.title,
      reporter: report.reporter,
      area: report.area,
      summary: report.summary,
      sourcePhotoName: report.sourcePhotoName,
      poseStatus: report.poseStatus,
    });
    const ok = await copyDiscordReport(text);
    if (ok) {
      this.copiedReportId = report.id;
      if (this.copiedTimer) clearTimeout(this.copiedTimer);
      this.copiedTimer = setTimeout(() => {
        if (this.copiedReportId === report.id) this.copiedReportId = null;
        this.copiedTimer = null;
      }, 2500);
      this.deps.onNotice("Discord 用 Markdown テキストをコピーしました");
    } else {
      this.deps.onError("クリップボードへのコピーに失敗しました");
    }
  }

  /** アンマウント時のタイマー破棄 */
  dispose(): void {
    if (this.copiedTimer) {
      clearTimeout(this.copiedTimer);
      this.copiedTimer = null;
    }
  }
}
