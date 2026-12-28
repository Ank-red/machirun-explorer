/**
 * OSC ステータス反映時の設定保持・モード正規化・リレー役割表示ラベルの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  DEFAULT_OSC_CONFIG,
  OscService,
  resolveSurveyStatusOscConfig,
} from "../src/core/osc.ts";

describe("osc relay helpers", () => {
  test("停止中のステータス反映では保存済みのカスタムポート・モード設定を上書きしない", () => {
    const customConfig = {
      mode: "manual" as const,
      host: "127.0.0.1",
      recvPort: 9123,
    };
    const next = resolveSurveyStatusOscConfig(customConfig, {
      isListening: false,
      mode: DEFAULT_OSC_CONFIG.mode,
      host: DEFAULT_OSC_CONFIG.host,
      recvPort: DEFAULT_OSC_CONFIG.recvPort,
    });
    expect(next).toEqual(customConfig);
  });

  test("稼働中のステータス反映ではバックエンド実効モード・ホスト・ポートを採用する", () => {
    const customConfig = {
      mode: "manual" as const,
      host: "127.0.0.1",
      recvPort: 9123,
    };
    const next = resolveSurveyStatusOscConfig(customConfig, {
      isListening: true,
      mode: "auto",
      host: "::1",
      recvPort: 9055,
    });
    expect(next).toEqual({ mode: "auto", host: "::1", recvPort: 9055 });
  });

  test("validateConfig がループバックホストとモード既定値 (auto) を正規化する", () => {
    expect(
      OscService.validateConfig({ host: "localhost", recvPort: 9001 }),
    ).toEqual({
      mode: "auto",
      host: "127.0.0.1",
      recvPort: 9001,
    });
    expect(
      OscService.validateConfig({
        mode: "manual",
        host: "::1",
        recvPort: 9005,
      }),
    ).toEqual({
      mode: "manual",
      host: "::1",
      recvPort: 9005,
    });
  });

  test("リレー役割ごとの表示ラベルを返す", () => {
    expect(OscService.relayRoleLabel("stopped")).toBe("停止中");
    expect(OscService.relayRoleLabel("oscquery")).toContain("OSCQuery");
    expect(OscService.relayRoleLabel("leader")).toContain("leader");
    expect(OscService.relayRoleLabel("follower")).toContain("follower");
    expect(OscService.relayRoleLabel("conflict")).toContain("conflict");
  });
});
