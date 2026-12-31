/** 汎用公文書 PDF テンプレート設定の正規化・既定値補完テスト。 */
import { describe, expect, test } from "bun:test";
import { normalizeTemplateSettings } from "../src/core/report.ts";
import { DEFAULT_REPORT_TEMPLATE } from "../src/core/types.ts";

describe("normalizeTemplateSettings", () => {
  test("未指定・破損時は汎用既定値へ安全にフォールバックする", () => {
    expect(normalizeTemplateSettings(undefined)).toEqual(
      DEFAULT_REPORT_TEMPLATE,
    );
    expect(normalizeTemplateSettings(null)).toEqual(DEFAULT_REPORT_TEMPLATE);
  });

  test("制御文字除去（C0 および C1 制御文字含む）・最大長丸め・空欄必須項目の補完を行う", () => {
    const normalized = normalizeTemplateSettings({
      organizationName: "  サンプル\n\u0085調査団\u009f  ",
      recipientTitle: "運営\t\u007f各位",
      documentTitle: "   ",
      stampTop: "確認完了ラベル上限超",
      stampBottom: "",
      footerName: " ",
    });

    expect(normalized.organizationName).toBe("サンプル調査団");
    expect(normalized.recipientTitle).toBe("運営各位");
    expect(normalized.documentTitle).toBe("現地調査報告書");
    expect(Array.from(normalized.stampTop).length).toBe(6);
    expect(normalized.stampBottom).toBe("");
    expect(normalized.footerName).toBe("Machirun Explorer");
  });
});
