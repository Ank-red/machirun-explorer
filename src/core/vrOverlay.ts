/**
 * 簡略 VR オーバーレイ設定・起動制御・プレビュー描画の Tauri IPC ラッパー。
 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { IS_TAURI, readStorageJson, writeStorageJson } from "./platform.ts";
import type {
  CoexistenceMode,
  HudInfoPosition,
  MountPreset,
  PanelPlacement,
  PointerHand,
  ScreenSide,
  VrCalibratedHeadingPayload,
  VrHeadLockedConfig,
  VrOverlayConfig,
  VrOverlayStatus,
} from "./types.ts";

/** VR オーバーレイ設定を永続化する localStorage キー */
const OVERLAY_CONFIG_STORAGE_KEY = "explorer_vr_overlay_config";

/** VR オーバーレイ状態更新イベント名 */
const EVENT_OVERLAY_STATUS = "explorer://overlay-status";

/** VR 側操作による設定変更イベント名 */
const EVENT_OVERLAY_CONFIG_CHANGED = "explorer://overlay-config-changed";

/** VR オーバーレイ操作エラーイベント名 */
const EVENT_OVERLAY_ERROR = "explorer://overlay-error";

/** VR 側からの調査中モード切替に伴う再同期イベント名 */
const EVENT_SURVEY_REFRESH = "explorer://survey-refresh";

/** 装着プリセット日本語ラベル定義 */
const MOUNT_PRESET_LABELS: Record<MountPreset, string> = {
  leftInnerWrist: "左手首・内側",
  leftForearm: "左前腕・肘寄り",
  leftBackHand: "左手・甲側",
  rightInnerWrist: "右手首・内側",
};

/** 共存モード日本語ラベル定義 */
const COEXISTENCE_MODE_LABELS: Record<CoexistenceMode, string> = {
  exclusiveTab: "タブ切替（排他）",
  stackedOffset: "肘側並列表示",
};

/**
 * SteamVR / OpenVR 簡略オーバーレイの Tauri 通信・設定正規化・永続化を担うサービスクラス
 */
export class VrOverlayService {
  /** 既定のオーバーレイ設定を返す */
  static defaultConfig(): VrOverlayConfig {
    return {
      widthM: 0.145,
      alpha: 0.94,
      sortOrder: 50,
      mountPreset: "leftInnerWrist",
      coexistenceMode: "exclusiveTab",
      customOffset: {
        xM: 0,
        yM: 0,
        zM: 0,
        pitchDeg: 0,
        yawDeg: 0,
        rollDeg: 0,
      },
      watchGesture: {
        enabled: true,
        showNormalAngleDeg: 55,
        hideNormalAngleDeg: 65,
        showGazeAngleDeg: 45,
        hideGazeAngleDeg: 55,
        minDistanceM: 0.15,
        maxDistanceM: 0.85,
      },
      touch: {
        rayMaxDistanceM: 0.6,
        debounceMs: 350,
        hapticPulseUs: 1800,
        pointerOffsetM: [0, 0, -0.055],
      },
      fontPath: null,
      openvrDllPath: null,
      peerDir: null,
      extraExternalKeys: [],
      autoEvadeExternal: true,
      evadeSortOrderBoost: 200,
      diagnosticsEnabled: false,
      diagnosticsLogPath: null,
      placement: "wrist",
      headLocked: VrOverlayService.defaultHeadLocked(),
    };
  }

  /** 視界固定時の既定設定を返す */
  static defaultHeadLocked(): VrHeadLockedConfig {
    return {
      side: "right",
      infoPosition: "above",
      horizontalAngleDeg: 24,
      verticalAngleDeg: -10,
      distanceM: 0.9,
      buttonsWidthM: 0.2,
      infoWidthM: 0.2,
      idleAlpha: 0.45,
      infoAlpha: 0.85,
      pointerHand: "either",
      rayMaxDistanceM: 2.5,
    };
  }

  /** 視界固定設定を安全範囲へ正規化する */
  static normalizeHeadLocked(raw: unknown): VrHeadLockedConfig {
    const d = VrOverlayService.defaultHeadLocked();
    const src = (
      raw && typeof raw === "object" ? raw : {}
    ) as Partial<VrHeadLockedConfig>;
    return {
      side: pickAllowed<ScreenSide>(src.side, ["left", "right"], d.side),
      infoPosition: pickAllowed<HudInfoPosition>(
        src.infoPosition,
        ["above", "below", "oppositeSide", "hidden"],
        d.infoPosition,
      ),
      horizontalAngleDeg: clampNumber(
        src.horizontalAngleDeg,
        0,
        60,
        d.horizontalAngleDeg,
      ),
      verticalAngleDeg: clampNumber(
        src.verticalAngleDeg,
        -45,
        45,
        d.verticalAngleDeg,
      ),
      distanceM: clampNumber(src.distanceM, 0.3, 3, d.distanceM),
      buttonsWidthM: clampNumber(src.buttonsWidthM, 0.05, 1, d.buttonsWidthM),
      infoWidthM: clampNumber(src.infoWidthM, 0.05, 1, d.infoWidthM),
      idleAlpha: clampNumber(src.idleAlpha, 0.1, 1, d.idleAlpha),
      infoAlpha: clampNumber(src.infoAlpha, 0.1, 1, d.infoAlpha),
      pointerHand: pickAllowed<PointerHand>(
        src.pointerHand,
        ["either", "left", "right"],
        d.pointerHand,
      ),
      rayMaxDistanceM: clampNumber(
        src.rayMaxDistanceM,
        0.3,
        3,
        d.rayMaxDistanceM,
      ),
    };
  }

  /** 停止状態の既定ランタイムステータスを返す */
  static defaultStatus(config: VrOverlayConfig): VrOverlayStatus {
    return {
      running: false,
      steamvrConnected: false,
      backendName: "OpenVR (停止中)",
      visible: false,
      isActivePeer: false,
      activePeerId: null,
      peers: [],
      externalConflicts: [],
      hoveredButtonId: null,
      mountPreset: config.mountPreset,
      effectiveMountPreset: config.mountPreset,
      autoEvaded: false,
      coexistenceMode: config.coexistenceMode,
      lastError: null,
      diagnosticsSummary: null,
    };
  }

  /** オーバーレイ設定の各項目を安全範囲へ正規化する */
  static normalizeConfig(raw: Partial<VrOverlayConfig>): VrOverlayConfig {
    const defaults = VrOverlayService.defaultConfig();
    const rawOffset = raw.customOffset ?? defaults.customOffset;
    const rawGesture = raw.watchGesture ?? defaults.watchGesture;
    const rawTouch = raw.touch ?? defaults.touch;
    const pointerOffsetM: [number, number, number] =
      Array.isArray(rawTouch.pointerOffsetM) &&
      rawTouch.pointerOffsetM.length === 3
        ? [
            clampNumber(rawTouch.pointerOffsetM[0], -0.3, 0.3, 0),
            clampNumber(rawTouch.pointerOffsetM[1], -0.3, 0.3, 0),
            clampNumber(rawTouch.pointerOffsetM[2], -0.3, 0.3, -0.055),
          ]
        : [...defaults.touch.pointerOffsetM];

    return {
      widthM: clampNumber(raw.widthM, 0.08, 0.35, defaults.widthM),
      alpha: clampNumber(raw.alpha, 0.2, 1.0, defaults.alpha),
      sortOrder: Math.round(
        clampNumber(raw.sortOrder, 0, 10_000, defaults.sortOrder),
      ),
      mountPreset: pickAllowed<MountPreset>(
        raw.mountPreset,
        ["leftInnerWrist", "leftForearm", "leftBackHand", "rightInnerWrist"],
        defaults.mountPreset,
      ),
      coexistenceMode: pickAllowed<CoexistenceMode>(
        raw.coexistenceMode,
        ["exclusiveTab", "stackedOffset"],
        defaults.coexistenceMode,
      ),
      customOffset: {
        xM: clampNumber(rawOffset.xM, -0.3, 0.3, 0),
        yM: clampNumber(rawOffset.yM, -0.3, 0.3, 0),
        zM: clampNumber(rawOffset.zM, -0.3, 0.3, 0),
        pitchDeg: clampNumber(rawOffset.pitchDeg, -180, 180, 0),
        yawDeg: clampNumber(rawOffset.yawDeg, -180, 180, 0),
        rollDeg: clampNumber(rawOffset.rollDeg, -180, 180, 0),
      },
      watchGesture: {
        enabled:
          typeof rawGesture.enabled === "boolean"
            ? rawGesture.enabled
            : defaults.watchGesture.enabled,
        showNormalAngleDeg: clampNumber(
          rawGesture.showNormalAngleDeg,
          5,
          120,
          defaults.watchGesture.showNormalAngleDeg,
        ),
        hideNormalAngleDeg: clampNumber(
          rawGesture.hideNormalAngleDeg,
          5,
          140,
          defaults.watchGesture.hideNormalAngleDeg,
        ),
        showGazeAngleDeg: clampNumber(
          rawGesture.showGazeAngleDeg,
          5,
          120,
          defaults.watchGesture.showGazeAngleDeg,
        ),
        hideGazeAngleDeg: clampNumber(
          rawGesture.hideGazeAngleDeg,
          5,
          140,
          defaults.watchGesture.hideGazeAngleDeg,
        ),
        minDistanceM: clampNumber(
          rawGesture.minDistanceM,
          0.05,
          2.0,
          defaults.watchGesture.minDistanceM,
        ),
        maxDistanceM: clampNumber(
          rawGesture.maxDistanceM,
          0.1,
          3.0,
          defaults.watchGesture.maxDistanceM,
        ),
      },
      touch: {
        rayMaxDistanceM: clampNumber(
          rawTouch.rayMaxDistanceM,
          0.05,
          3.0,
          defaults.touch.rayMaxDistanceM,
        ),
        debounceMs: Math.round(
          clampNumber(rawTouch.debounceMs, 50, 2000, defaults.touch.debounceMs),
        ),
        hapticPulseUs: Math.round(
          clampNumber(
            rawTouch.hapticPulseUs,
            0,
            3999,
            defaults.touch.hapticPulseUs,
          ),
        ),
        pointerOffsetM,
      },
      fontPath: normalizeOptionalPath(raw.fontPath),
      openvrDllPath: normalizeOptionalPath(raw.openvrDllPath),
      peerDir: normalizeOptionalPath(raw.peerDir),
      extraExternalKeys: Array.isArray(raw.extraExternalKeys)
        ? raw.extraExternalKeys
            .filter((k): k is string => typeof k === "string")
            .map((k) => k.trim())
            .filter(Boolean)
        : [],
      autoEvadeExternal:
        typeof raw.autoEvadeExternal === "boolean"
          ? raw.autoEvadeExternal
          : defaults.autoEvadeExternal,
      evadeSortOrderBoost: Math.round(
        clampNumber(
          raw.evadeSortOrderBoost,
          0,
          1000,
          defaults.evadeSortOrderBoost,
        ),
      ),
      diagnosticsEnabled:
        typeof raw.diagnosticsEnabled === "boolean"
          ? raw.diagnosticsEnabled
          : defaults.diagnosticsEnabled,
      diagnosticsLogPath: normalizeOptionalPath(raw.diagnosticsLogPath),
      placement: raw.placement === "headLocked" ? "headLocked" : "wrist",
      headLocked: VrOverlayService.normalizeHeadLocked(raw.headLocked),
    };
  }

  /** 保存済みオーバーレイ設定を読み込む */
  static loadConfig(): VrOverlayConfig {
    const raw = readStorageJson(OVERLAY_CONFIG_STORAGE_KEY);
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
      return VrOverlayService.defaultConfig();
    }
    return VrOverlayService.normalizeConfig(raw as Partial<VrOverlayConfig>);
  }

  /** オーバーレイ設定を永続化する */
  static saveConfig(config: VrOverlayConfig): void {
    writeStorageJson(OVERLAY_CONFIG_STORAGE_KEY, config);
  }

  /** VR オーバーレイを開始する */
  static async start(config: VrOverlayConfig): Promise<VrOverlayStatus> {
    if (!IS_TAURI) return VrOverlayService.defaultStatus(config);
    return invoke<VrOverlayStatus>("start_vr_overlay", { config });
  }

  /** 稼働中の VR オーバーレイを停止する */
  static async stop(): Promise<VrOverlayStatus> {
    if (!IS_TAURI) {
      return VrOverlayService.defaultStatus(VrOverlayService.loadConfig());
    }
    return invoke<VrOverlayStatus>("stop_vr_overlay");
  }

  /** 現在の VR オーバーレイ状態を取得する */
  static async getStatus(): Promise<VrOverlayStatus> {
    if (!IS_TAURI) {
      return VrOverlayService.defaultStatus(VrOverlayService.loadConfig());
    }
    return invoke<VrOverlayStatus>("get_vr_overlay_status");
  }

  /** VR オーバーレイ設定を更新する */
  static async updateConfig(config: VrOverlayConfig): Promise<VrOverlayStatus> {
    if (!IS_TAURI) return VrOverlayService.defaultStatus(config);
    return invoke<VrOverlayStatus>("update_vr_overlay_config", { config });
  }

  /** Rust 側レンダラでプレビュー PNG Data URL を生成する */
  static async renderPreview(config?: VrOverlayConfig): Promise<string> {
    if (!IS_TAURI) return "";
    return invoke<string>("render_vr_overlay_preview", {
      config: config ?? null,
    });
  }

  /** 同一手の他アプリへアクティブタブを切り替える */
  static async switchPeer(targetAppId: string): Promise<void> {
    if (!IS_TAURI) return;
    await invoke<void>("switch_vr_overlay_peer", { targetAppId });
  }

  /** 自動方位補正済みの方位・速度スナップショットを Rust 側 VR パネルへ同期する */
  static async syncHeading(
    heading: VrCalibratedHeadingPayload | null,
  ): Promise<void> {
    if (!IS_TAURI) return;
    await invoke<void>("sync_vr_overlay_heading", { heading });
  }

  /** 状態変化イベントを購読する */
  static async listenStatus(
    handler: (status: VrOverlayStatus) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<VrOverlayStatus>(EVENT_OVERLAY_STATUS, (event) => {
      handler(event.payload);
    });
  }

  /** 設定変更イベントを購読する */
  static async listenConfigChanged(
    handler: (config: VrOverlayConfig) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<VrOverlayConfig>(EVENT_OVERLAY_CONFIG_CHANGED, (event) => {
      handler(event.payload);
    });
  }

  /** 操作エラーイベントを購読する */
  static async listenError(
    handler: (message: string) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<string>(EVENT_OVERLAY_ERROR, (event) => {
      handler(event.payload);
    });
  }

  /** VR 側からの調査モード切替後の再同期イベントを購読する */
  static async listenSurveyRefresh(handler: () => void): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<void>(EVENT_SURVEY_REFRESH, () => {
      handler();
    });
  }

  /** 装着プリセットの日本語表示ラベルを返す */
  static mountPresetLabel(preset: MountPreset): string {
    return MOUNT_PRESET_LABELS[preset];
  }

  /** 置き場所の日本語表示ラベルを返す */
  static placementLabel(placement: PanelPlacement): string {
    return placement === "headLocked" ? "視界に固定" : "手首";
  }

  /** 共存モードの日本語表示ラベルを返す */
  static coexistenceModeLabel(mode: CoexistenceMode): string {
    return COEXISTENCE_MODE_LABELS[mode];
  }
}

function clampNumber(
  value: unknown,
  min: number,
  max: number,
  fallback: number,
): number {
  const num = Number(value);
  if (!Number.isFinite(num)) return fallback;
  return Math.min(max, Math.max(min, num));
}

function normalizeOptionalPath(value: unknown): string | null {
  if (typeof value !== "string") return null;
  const trimmed = value.trim();
  return trimmed.length > 0 ? trimmed : null;
}

function pickAllowed<T extends string>(
  value: unknown,
  allowed: readonly T[],
  fallback: T,
): T {
  return allowed.includes(value as T) ? (value as T) : fallback;
}
