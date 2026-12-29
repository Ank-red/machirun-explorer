/** ローカルループバック OSC Read-Only 受信（`OSCQuery` 自動割当／共有リレー）・座標フォーマットの Tauri IPC ラッパー。 */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { IS_TAURI, readStorageJson, writeStorageJson } from "./platform.ts";
import type {
  OscBindMode,
  OscConfig,
  OscPoseEvent,
  OscRelayRole,
  OscStatus,
} from "./types.ts";

/** OSC 接続設定を永続化する localStorage キー */
const OSC_SETTINGS_STORAGE_KEY = "explorer_osc_settings";

/** OSC 座標受信イベント名（Rust 側定数と一致） */
const EVENT_OSC_POSE = "explorer://osc-pose";

/** OSC リレーロール・ステータス変更イベント名（Rust 側定数と一致） */
const EVENT_OSC_STATUS = "explorer://osc-status";

/** 既定の VRChat OSC 受信設定 */
export const DEFAULT_OSC_CONFIG: OscConfig = {
  mode: "auto",
  host: "127.0.0.1",
  recvPort: 9001,
};

/** OSC 受信役割ごとの日本語表示ラベル */
const OSC_RELAY_ROLE_LABELS: Record<OscRelayRole, string> = {
  stopped: "停止中",
  oscquery: "自動割当 (OSCQuery)",
  leader: "共有親 (leader)",
  follower: "共有受信 (follower)",
  conflict: "ポート競合 (conflict)",
};

function normalizeOscMode(rawMode: unknown): OscBindMode {
  return rawMode === "manual" ? "manual" : "auto";
}

/**
 * 調査ステータス反映後の OSC 接続設定を解決する（停止時は既存設定を上書きしない）
 *
 * @param current 現在 UI が保持している接続設定（`localStorage` 復元値含む）
 * @param osc バックエンドから返された OSC 稼働ステータス
 */
export function resolveSurveyStatusOscConfig(
  current: OscConfig,
  osc: Pick<OscStatus, "isListening" | "mode" | "host" | "recvPort">,
): OscConfig {
  if (!osc.isListening) {
    return current;
  }
  return {
    mode: normalizeOscMode(osc.mode ?? current.mode),
    host: osc.host,
    recvPort: osc.recvPort,
  };
}

function normalizeOscPort(value: unknown, fallback: number): number {
  const num = Number(value);
  if (!Number.isInteger(num) || num < 1 || num > 65535) {
    return fallback;
  }
  return num;
}

/** VRChat OSC Read-Only 受信の Tauri 連携・ループバック検証・設定永続化を担うサービス */
export const OscService = {
  /**
   * OSC ホスト文字列をループバック限定で検証・正規化する
   *
   * @param rawHost 検証対象のホスト文字列
   * @returns 正規化済みホスト（許可外時は `null`）
   */
  normalizeLoopbackHost(rawHost: string): string | null {
    const trimmed = rawHost.trim();
    if (trimmed === "127.0.0.1" || trimmed.toLowerCase() === "localhost") {
      return "127.0.0.1";
    }
    if (trimmed === "::1" || trimmed === "[::1]") {
      return "::1";
    }
    return null;
  },

  /**
   * OSC 接続設定を検証・正規化する
   *
   * @param config 検証する OSC 接続設定
   */
  validateConfig(config: OscConfig): OscConfig {
    const normalizedHost = OscService.normalizeLoopbackHost(config.host);
    if (!normalizedHost) {
      throw new Error(
        "OSC ホストにはループバックアドレス（127.0.0.1 / localhost / ::1）のみ指定できます",
      );
    }

    const recvPort = Number(config.recvPort);
    if (!Number.isInteger(recvPort) || recvPort < 1 || recvPort > 65535) {
      throw new Error(
        "OSC 受信ポート番号には 1〜65535 の整数を指定してください",
      );
    }

    return {
      mode: normalizeOscMode(config.mode),
      host: normalizedHost,
      recvPort,
    };
  },

  /** 保存済みの OSC 接続設定を読み込む */
  loadConfig(): OscConfig {
    const raw = readStorageJson(OSC_SETTINGS_STORAGE_KEY);
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
      return { ...DEFAULT_OSC_CONFIG };
    }
    const parsed = raw as Partial<OscConfig>;
    const host =
      typeof parsed.host === "string"
        ? (OscService.normalizeLoopbackHost(parsed.host) ??
          DEFAULT_OSC_CONFIG.host)
        : DEFAULT_OSC_CONFIG.host;
    return {
      mode: normalizeOscMode(parsed.mode),
      host,
      recvPort: normalizeOscPort(parsed.recvPort, DEFAULT_OSC_CONFIG.recvPort),
    };
  },

  /** OSC 接続設定を永続化する */
  saveConfig(config: OscConfig): void {
    const safeHost =
      OscService.normalizeLoopbackHost(config.host) ?? DEFAULT_OSC_CONFIG.host;
    writeStorageJson(OSC_SETTINGS_STORAGE_KEY, {
      mode: normalizeOscMode(config.mode),
      host: safeHost,
      recvPort: normalizeOscPort(config.recvPort, DEFAULT_OSC_CONFIG.recvPort),
    });
  },

  /** エコシステム共有の OSC 設定を読み込む（非 Tauri ではローカル設定へフォールバック） */
  async getSharedConfig(): Promise<OscConfig> {
    if (!IS_TAURI) {
      return OscService.loadConfig();
    }
    return invoke<OscConfig>("get_shared_osc_config");
  },

  /** エコシステム共有の OSC 設定を保存する */
  async saveSharedConfig(config: OscConfig): Promise<OscConfig> {
    const validated = OscService.validateConfig(config);
    OscService.saveConfig(validated);
    if (!IS_TAURI) {
      return validated;
    }
    return invoke<OscConfig>("save_shared_osc_config", { config: validated });
  },

  /** 指定設定で OSC UDP 受信を開始する */
  async start(config: OscConfig): Promise<OscStatus> {
    const validated = OscService.validateConfig(config);
    if (!IS_TAURI) {
      return {
        isListening: false,
        ...validated,
        boundPort: null,
        relayRole: "stopped",
        latestPose: null,
        lastReceivedAt: null,
      };
    }
    return invoke<OscStatus>("start_osc", { config: validated });
  },

  /** OSC UDP 受信を停止しポートを解放する */
  async stop(): Promise<OscStatus> {
    if (!IS_TAURI) {
      return {
        isListening: false,
        ...DEFAULT_OSC_CONFIG,
        boundPort: null,
        relayRole: "stopped",
        latestPose: null,
        lastReceivedAt: null,
      };
    }
    return invoke<OscStatus>("stop_osc");
  },

  /** 現在の OSC 受信ステータスを取得する */
  async getStatus(): Promise<OscStatus> {
    if (!IS_TAURI) {
      return {
        isListening: false,
        ...DEFAULT_OSC_CONFIG,
        boundPort: null,
        relayRole: "stopped",
        latestPose: null,
        lastReceivedAt: null,
      };
    }
    return invoke<OscStatus>("get_osc_status");
  },

  /** 共有リレー役割の日本語表示ラベルを返す */
  relayRoleLabel(role: OscRelayRole): string {
    return OSC_RELAY_ROLE_LABELS[role];
  },

  /** Rust 側からのリアルタイム座標イベントを購読する */
  async listenPose(
    handler: (payload: OscPoseEvent) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<OscPoseEvent>(EVENT_OSC_POSE, (event) => {
      handler(event.payload);
    });
  },

  /** Rust 側からの OSC 稼働ステータス・リレー役割変化イベントを購読する */
  async listenStatus(
    handler: (status: OscStatus) => void,
  ): Promise<UnlistenFn> {
    if (!IS_TAURI) return () => {};
    return listen<OscStatus>(EVENT_OSC_STATUS, (event) => {
      handler(event.payload);
    });
  },

  /** 座標値を小数点以下 2 桁の表示文字列へ整形する */
  formatCoord(value: number | undefined): string {
    return value === undefined ? "--" : value.toFixed(2);
  },

  /** 回転角を小数点以下 1 桁の度数文字列へ整形する */
  formatAngle(value: number | undefined): string {
    return value === undefined ? "--" : `${value.toFixed(1)}°`;
  },

  /** 最終受信日時をローカル時刻 (`HH:mm:ss`) へ整形する */
  formatReceivedTime(iso: string | null): string {
    if (!iso) return "未受信";
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    return date.toLocaleTimeString("ja-JP", {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hour12: false,
    });
  },
} as const;
