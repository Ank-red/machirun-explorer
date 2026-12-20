/**
 * VR オーバーレイ設定正規化および既定値補完の単体テスト。
 */
import { describe, expect, test } from "bun:test";
import { VrOverlayService } from "../src/core/vrOverlay.ts";
import type { VrOverlayConfig } from "../src/core/types.ts";

describe("VrOverlayService.normalizeConfig", () => {
  test("置き場所未指定の旧設定は手首・既定視界固定設定で補完する", () => {
    const legacy = VrOverlayService.defaultConfig() as Partial<VrOverlayConfig>;
    delete legacy.placement;
    delete legacy.headLocked;
    const config = VrOverlayService.normalizeConfig(legacy);
    expect(config.placement).toBe("wrist");
    expect(config.headLocked).toEqual(VrOverlayService.defaultHeadLocked());
  });

  test("範囲外や不正な数値を安全な範囲へ丸める", () => {
    const config = VrOverlayService.normalizeConfig({
      widthM: 5,
      alpha: 0,
      placement: "headLocked",
      headLocked: {
        side: "left",
        infoPosition: "below",
        horizontalAngleDeg: 120,
        verticalAngleDeg: -80,
        distanceM: Number.NaN,
        buttonsWidthM: 0.3,
        infoWidthM: 0.01,
        idleAlpha: 0.6,
        infoAlpha: 2,
        pointerHand: "left",
        rayMaxDistanceM: 1.5,
      },
    });
    expect(config.widthM).toBe(0.35);
    expect(config.alpha).toBe(0.2);
    expect(config.headLocked.horizontalAngleDeg).toBe(60);
    expect(config.headLocked.verticalAngleDeg).toBe(-45);
    expect(config.headLocked.infoWidthM).toBe(0.05);
    expect(config.headLocked.infoAlpha).toBe(1);
  });
});
