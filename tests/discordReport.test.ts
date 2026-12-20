/**
 * Discord 貼り付け用 Markdown 出力・2,000 文字制限・座標非記載原則の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  countDiscordChars,
  DISCORD_MAX_CHARS,
  formatDiscordReport,
} from "../src/core/discordReport.ts";

describe("formatDiscordReport", () => {
  test("組織名・文書番号・件名・所見・写真ファイル名を整形出力し、座標を含めない", () => {
    const output = formatDiscordReport({
      organizationName: "任意調査グループ",
      documentTitle: "巡回報告書",
      documentNumber: "DOC-2026-001",
      reportDate: "2026-12-20",
      title: "駅前照明の視認性確認",
      reporter: "担当A",
      area: "北口エリア",
      summary: "街灯の点灯状態は良好で、案内板も明瞭に視認できた。",
      sourcePhotoName: "VRChat_2026-12-20_01.png",
      poseStatus: "cached",
    });

    expect(output).toContain("## 任意調査グループ — 巡回報告書");
    expect(output).toContain("**文書番号**: DOC-2026-001");
    expect(output).toContain("**報告日**: 2026-12-20");
    expect(output).toContain("**件名**: 駅前照明の視認性確認");
    expect(output).toContain("**報告者**: 担当A");
    expect(output).toContain("**対象地区・区分**: 北口エリア");
    expect(output).toContain("`VRChat_2026-12-20_01.png`");
    expect(output).toContain("非記載");
    expect(output).not.toContain("worldId");
    expect(output).not.toContain("world_id");
    expect(countDiscordChars(output)).toBeLessThanOrEqual(DISCORD_MAX_CHARS);
  });

  test("組織名や任意項目が空欄の場合に既定見出し・プレースホルダへ整形される", () => {
    const output = formatDiscordReport({
      documentNumber: "",
      reportDate: "",
      title: "",
      reporter: "",
      area: "",
      summary: "",
    });

    expect(output.startsWith("## 現地調査報告書\n")).toBe(true);
    expect(output).toContain("**文書番号**: -");
    expect(output).toContain("**件名**: （件名未入力）");
    expect(output).toContain("（所見・報告事項の記載なし）");
  });

  test("長文所見が入力されても Discord の 2,000 文字制限内に安全に切り詰める", () => {
    const longSummary = "あいうえおかきくけこ".repeat(350);
    const output = formatDiscordReport({
      organizationName: "長文テスト団体",
      documentTitle: "現地調査報告書",
      documentNumber: "DOC-999",
      reportDate: "2026-12-20",
      title: "文字数上限テスト",
      reporter: "調査員",
      area: "全域",
      summary: longSummary,
    });

    expect(countDiscordChars(output)).toBeLessThanOrEqual(DISCORD_MAX_CHARS);
    expect(output.endsWith("…（文字数制限により省略）")).toBe(true);
  });

  test("バッククォートや改行を含むメタデータが崩れない", () => {
    const output = formatDiscordReport({
      documentNumber: "DOC\n001",
      reportDate: "2026-12-20",
      title: "改行\r\nテスト",
      reporter: "担当",
      area: "区分",
      summary: "本文",
      sourcePhotoName: "bad`name.png",
    });

    expect(output).toContain("**文書番号**: DOC 001");
    expect(output).toContain("**件名**: 改行 テスト");
    expect(output).toContain("`badname.png`");
  });
});
