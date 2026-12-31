/** 自動アップデート確認・ダウンロード進捗・適用状態スライス */
import type { ToneRole } from "aquarim";
import { IS_TAURI } from "../core/platform.ts";
import type {
  AvailableUpdateInfo,
  UpdateProgressEvent,
  UpdateScope,
} from "../core/types.ts";
import { checkAllUpdates, downloadAndInstallUpdate } from "../core/updater.ts";

/** UpdateState が親状態と連携するためのコールバック群 */
export interface UpdateStateDeps {
  /** 通知スナックバー表示コールバック */
  onNotice: (message: string, tone?: ToneRole) => void;
}

/** 同一メジャー優先更新・大型アップデートの状態と適用処理を一元管理するクラス */
export class UpdateState {
  private readonly deps: UpdateStateDeps;

  /** 利用可能な通常アップデート情報 */
  availableUpdate = $state<AvailableUpdateInfo | null>(null);

  /** 利用可能な大型アップデート情報 */
  availableMajorUpdate = $state<AvailableUpdateInfo | null>(null);

  /** ダウンロード・適用進行中フラグ */
  isUpdating = $state<boolean>(false);

  /** ダウンロード進捗率 (0〜100) */
  updateProgress = $state<number>(0);

  /** ダウンロード進捗詳細 */
  updateProgressEvent = $state<UpdateProgressEvent | null>(null);

  constructor(deps: UpdateStateDeps) {
    this.deps = deps;
  }

  /** 起動時の自動アップデート確認（デスクトップ版のみ） */
  checkOnStartup(): void {
    if (!IS_TAURI) return;
    void checkAllUpdates().then((outcome) => {
      if (outcome.stale) return;
      this.availableUpdate = outcome.summary.sameMajor;
      this.availableMajorUpdate = outcome.summary.majorUpgrade;
    });
  }

  /** 通常アップデートを適用する */
  async applySameMajorUpdate(): Promise<void> {
    if (!IS_TAURI || !this.availableUpdate || this.isUpdating) return;
    await this.runInstall("same-major", "アップデート");
  }

  /** 大型アップデートを適用する */
  async applyMajorUpdate(): Promise<void> {
    if (!IS_TAURI || !this.availableMajorUpdate || this.isUpdating) return;
    if (this.availableUpdate) {
      this.deps.onNotice(
        `先に同一メジャー更新 (v${this.availableUpdate.version}) を適用してください`,
        "warning",
      );
      return;
    }
    await this.runInstall("major", "大型アップデート");
  }

  private async runInstall(scope: UpdateScope, label: string): Promise<void> {
    this.isUpdating = true;
    this.updateProgress = 0;
    this.updateProgressEvent = {
      downloadedBytes: 0,
      totalBytes: null,
      percent: 0,
    };
    try {
      await downloadAndInstallUpdate((progress) => {
        this.updateProgress = progress.percent;
        this.updateProgressEvent = progress;
      }, scope);
    } catch (err) {
      this.deps.onNotice(
        `${label}の適用に失敗しました: ${err instanceof Error ? err.message : String(err)}`,
        "error",
      );
    } finally {
      this.isUpdating = false;
    }
  }
}
