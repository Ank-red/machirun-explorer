/**
 * 簡略 VR オーバーレイ状態・設定同期・ライブプレビュー管理クラス。
 */
import type { PositionSnapshot } from "@ankred/toolkit-machirun";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { IS_TAURI } from "../core/platform.ts";
import { ReportService } from "../core/report.ts";
import { VrOverlayService } from "../core/vrOverlay.ts";
import type {
  CoexistenceMode,
  MountPreset,
  PanelPlacement,
  VrOverlayConfig,
  VrOverlayStatus,
} from "../core/types.ts";

/** VrOverlayState が外部状態と連携するためのコールバック群 */
export interface VrOverlayStateDeps {
  /** 通知スナックバー表示ハンドラ */
  onNotice: (message: string) => void;
  /** エラーバナー表示ハンドラ */
  onError: (message: string) => void;
  /** VR 側からの調査中モード切替時の再同期ハンドラ */
  onSurveyRefresh: () => void;
}

/**
 * SteamVR / OpenVR 簡略オーバーレイの状態管理・イベント購読・プレビューを担うクラス
 */
export class VrOverlayState {
  /** オーバーレイ動作設定 */
  config = $state<VrOverlayConfig>(VrOverlayService.loadConfig());

  /** 現在のランタイム稼働状態 */
  status = $state<VrOverlayStatus>(
    VrOverlayService.defaultStatus(VrOverlayService.loadConfig()),
  );

  /** Rust 側パネルのライブ PNG プレビュー（Data URL） */
  previewDataUrl = $state<string>("");

  /** 起動・停止・設定反映中フラグ */
  isBusy = $state<boolean>(false);

  /** PNG プレビュー生成中フラグ */
  isRenderingPreview = $state<boolean>(false);

  /** 任意 openvr_api.dll パス入力文字列 */
  openvrDllPathInput = $state<string>("");

  /** 診断ログ出力先パス入力文字列 */
  diagnosticsLogPathInput = $state<string>("");

  /** `PositionTracker` で自動方位補正・速度平滑化済みの現在地スナップショット */
  positionSnapshot = $state<PositionSnapshot | null>(null);

  private readonly deps: VrOverlayStateDeps;
  private previewTimer: ReturnType<typeof setTimeout> | null = null;
  private lastSyncedHeadingKey = "";

  /** オーバーレイスレッド稼働中かどうか */
  readonly isRunning: boolean;
  /** SteamVR ランタイム接続中かどうか */
  readonly isSteamVrConnected: boolean;
  /** 状態バッジ用ラベル */
  readonly statusBadgeLabel: string;
  /** 外部競合が存在するか */
  readonly hasExternalConflicts: boolean;
  /** 自動方位補正後の進行方位角（度、未確定時は `null`） */
  readonly headingDeg: number | null;
  /** 平滑化済みの移動速度（メートル/秒） */
  readonly speedMps: number;
  /** 自動方位補正が確立済みかどうか */
  readonly headingCalibrated: boolean;

  constructor(deps: VrOverlayStateDeps) {
    this.deps = deps;
    this.openvrDllPathInput = this.config.openvrDllPath ?? "";
    this.diagnosticsLogPathInput = this.config.diagnosticsLogPath ?? "";
    this.isRunning = $derived(this.status.running);
    this.isSteamVrConnected = $derived(this.status.steamvrConnected);
    this.hasExternalConflicts = $derived(
      this.status.externalConflicts.length > 0,
    );
    this.headingDeg = $derived(this.positionSnapshot?.yawDeg ?? null);
    this.speedMps = $derived(this.positionSnapshot?.speedMps ?? 0);
    this.headingCalibrated = $derived(
      this.positionSnapshot?.headingCalibrated ?? false,
    );
    this.statusBadgeLabel = $derived.by(() => {
      if (!this.status.running) return "停止中";
      if (!this.status.steamvrConnected) return "SteamVR 接続待ち";
      return this.status.visible ? "VR 表示中" : "待機中";
    });
  }

  /** 自動方位補正・速度平滑化済みの現在地スナップショットを反映し、変化時はバックエンドへ同期する */
  updatePositionSnapshot(
    snapshot: PositionSnapshot | null,
    refreshPreview = true,
  ): void {
    this.positionSnapshot = snapshot;
    const payload =
      snapshot &&
      snapshot.yawDeg !== undefined &&
      Number.isFinite(snapshot.yawDeg)
        ? {
            yawDeg: ((snapshot.yawDeg % 360) + 360) % 360,
            headingCalibrated: snapshot.headingCalibrated ?? false,
            speedMps: Math.max(
              0,
              snapshot.speedMps !== undefined &&
                Number.isFinite(snapshot.speedMps)
                ? snapshot.speedMps
                : 0,
            ),
          }
        : null;
    const nextKey = payload
      ? `${payload.yawDeg.toFixed(1)}:${payload.headingCalibrated ? 1 : 0}:${payload.speedMps.toFixed(1)}`
      : "none";
    if (nextKey === this.lastSyncedHeadingKey) return;
    this.lastSyncedHeadingKey = nextKey;

    if (!IS_TAURI) return;
    void VrOverlayService.syncHeading(payload)
      .then(() => {
        if (refreshPreview) {
          this.schedulePreviewRefresh();
        }
      })
      .catch(() => {
        // 終了時・未起動時の同期失敗は静かに無視
      });
  }

  /** 初期ステータス同期および Tauri イベント購読を開始する */
  mount(): () => void {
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
      void this.initialize();
      register(
        VrOverlayService.listenStatus((nextStatus) => {
          if (!disposed) this.status = nextStatus;
        }),
      );
      register(
        VrOverlayService.listenConfigChanged((nextConfig) => {
          if (disposed) return;
          const normalized = VrOverlayService.normalizeConfig(nextConfig);
          this.config = normalized;
          this.openvrDllPathInput = normalized.openvrDllPath ?? "";
          this.diagnosticsLogPathInput = normalized.diagnosticsLogPath ?? "";
          VrOverlayService.saveConfig(normalized);
          this.schedulePreviewRefresh();
        }),
      );
      register(
        VrOverlayService.listenError((message) => {
          if (!disposed) this.deps.onError(message);
        }),
      );
      register(
        VrOverlayService.listenSurveyRefresh(() => {
          if (disposed) return;
          this.deps.onSurveyRefresh();
          this.schedulePreviewRefresh();
        }),
      );
    }

    return () => {
      disposed = true;
      for (const unlisten of unlisteners) {
        unlisten();
      }
      if (this.previewTimer) {
        clearTimeout(this.previewTimer);
        this.previewTimer = null;
      }
    };
  }

  /** 調査状態変化に合わせてプレビュー更新をデバウンス予約する */
  schedulePreviewRefresh(): void {
    if (!IS_TAURI) return;
    if (this.previewTimer) clearTimeout(this.previewTimer);
    this.previewTimer = setTimeout(() => {
      this.previewTimer = null;
      void this.handleRefreshPreview();
    }, 220);
  }

  /** VR オーバーレイの開始／停止を切り替える */
  async handleToggleRunning(): Promise<void> {
    if (!IS_TAURI || this.isBusy) return;
    this.isBusy = true;
    try {
      if (this.status.running) {
        this.status = await VrOverlayService.stop();
        this.deps.onNotice("VR オーバーレイを停止しました");
      } else {
        const snapshot = this.buildSnapshot();
        VrOverlayService.saveConfig(snapshot);
        this.status = await VrOverlayService.start(snapshot);
        this.deps.onNotice("VR オーバーレイを開始しました");
      }
      await this.handleRefreshPreview();
    } catch (err) {
      this.deps.onError(ReportService.extractErrorMessage(err));
    } finally {
      this.isBusy = false;
    }
  }

  /** 装着プリセットを切り替える */
  async handleSelectMountPreset(preset: MountPreset): Promise<void> {
    this.config.mountPreset = preset;
    await this.handleApplyConfig(
      `装着位置を「${VrOverlayService.mountPresetLabel(preset)}」へ変更しました`,
    );
  }

  /** 共存モードを切り替える */
  async handleSelectCoexistenceMode(mode: CoexistenceMode): Promise<void> {
    this.config.coexistenceMode = mode;
    await this.handleApplyConfig(
      `競合調停モードを「${VrOverlayService.coexistenceModeLabel(mode)}」へ変更しました`,
    );
  }

  /** 置き場所（手首 / 視界固定）を切り替える */
  async handleSelectPlacement(placement: PanelPlacement): Promise<void> {
    this.config.placement = placement;
    await this.handleApplyConfig(
      `パネル配置を「${VrOverlayService.placementLabel(placement)}」へ変更しました`,
    );
  }

  /** 現在の設定を保存・バックエンドへ反映する */
  async handleApplyConfig(noticeText?: string): Promise<void> {
    if (!IS_TAURI || this.isBusy) return;
    this.isBusy = true;
    try {
      const snapshot = this.buildSnapshot();
      this.config = snapshot;
      VrOverlayService.saveConfig(snapshot);
      this.status = await VrOverlayService.updateConfig(snapshot);
      await this.handleRefreshPreview();
      this.deps.onNotice(noticeText ?? "VR オーバーレイ設定を反映しました");
    } catch (err) {
      this.deps.onError(ReportService.extractErrorMessage(err));
    } finally {
      this.isBusy = false;
    }
  }

  /** 微調整オフセットを初期化する */
  async handleResetOffset(): Promise<void> {
    this.config.customOffset = {
      xM: 0,
      yM: 0,
      zM: 0,
      pitchDeg: 0,
      yawDeg: 0,
      rollDeg: 0,
    };
    await this.handleApplyConfig("位置微調整をリセットしました");
  }

  /** 同一手のアクティブピアを切り替える */
  async handleSwitchPeer(targetAppId: string): Promise<void> {
    try {
      await VrOverlayService.switchPeer(targetAppId);
    } catch (err) {
      this.deps.onError(ReportService.extractErrorMessage(err));
    }
  }

  /** プレビュー画像を再取得する */
  async handleRefreshPreview(): Promise<void> {
    if (!IS_TAURI || this.isRenderingPreview) return;
    this.isRenderingPreview = true;
    try {
      const cfg = this.status.running ? undefined : this.buildSnapshot();
      this.previewDataUrl = await VrOverlayService.renderPreview(cfg);
    } catch {
      // プレビュー生成失敗時は静かに無視
    } finally {
      this.isRenderingPreview = false;
    }
  }

  private async initialize(): Promise<void> {
    try {
      this.status = await VrOverlayService.getStatus();
    } catch {
      // 初期状態維持
    }
    await this.handleRefreshPreview();
  }

  private buildSnapshot(): VrOverlayConfig {
    const raw = $state.snapshot(this.config);
    return VrOverlayService.normalizeConfig({
      ...raw,
      openvrDllPath: this.openvrDllPathInput,
      diagnosticsLogPath: this.diagnosticsLogPathInput,
    });
  }
}
