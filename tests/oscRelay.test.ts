/**
 * OSC ステータス反映時の設定保持・リレー役割表示ラベルの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  DEFAULT_OSC_CONFIG,
  OscService,
  resolveSurveyStatusOscConfig,
} from "../src/core/osc.ts";

describe("osc relay helpers", () => {
  test("停止中のステータス反映では保存済みのカスタムポート設定を上書きしない", () => {
    const customConfig = { host: "127.0.0.1", recvPort: 9123 };
    const next = resolveSurveyStatusOscConfig(customConfig, {
      isListening: false,
      host: DEFAULT_OSC_CONFIG.host,
      recvPort: DEFAULT_OSC_CONFIG.recvPort,
    });
    expect(next).toEqual(customConfig);
  });

  test("稼働中のステータス反映ではバックエンド実効ホスト・ポートを採用する", () => {
    const customConfig = { host: "127.0.0.1", recvPort: 9123 };
    const next = resolveSurveyStatusOscConfig(customConfig, {
      isListening: true,
      host: "::1",
      recvPort: 9055,
    });
    expect(next).toEqual({ host: "::1", recvPort: 9055 });
  });

  test("リレー役割ごとの表示ラベルを返す", () => {
    expect(OscService.relayRoleLabel("stopped")).toBe("停止中");
    expect(OscService.relayRoleLabel("leader")).toContain("leader");
    expect(OscService.relayRoleLabel("follower")).toContain("follower");
    expect(OscService.relayRoleLabel("conflict")).toContain("conflict");
  });
});
