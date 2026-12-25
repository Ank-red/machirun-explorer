/**
 * Svelte 5 `$state` Proxy 境界で `structuredClone()` が失敗する問題を防止する検証テスト。
 */
import { describe, expect, test } from "bun:test";
import { createProxyTrapMock } from "@ankred/toolkit-dev/testing";
import { OscService } from "../src/core/osc.ts";
import { ReportService } from "../src/core/report.ts";
import { VrOverlayService } from "../src/core/vrOverlay.ts";

const wrapAsProxyTrap = createProxyTrapMock;

function clonePlainSnapshot<T extends object>(value: T): T {
  return structuredClone(JSON.parse(JSON.stringify(value)) as T);
}

describe("Svelte 5 Proxy boundary structuredClone safety", () => {
  test("VR overlay, OSC, and template configs clone cleanly after snapshotting", () => {
    const vrProxy = wrapAsProxyTrap(VrOverlayService.defaultConfig());
    const oscProxy = wrapAsProxyTrap(OscService.loadConfig());
    const tplProxy = wrapAsProxyTrap(ReportService.loadTemplateSettings());

    expect(() => structuredClone(vrProxy)).toThrow();
    expect(() => structuredClone(oscProxy)).toThrow();
    expect(() => structuredClone(tplProxy)).toThrow();

    expect(structuredClone(clonePlainSnapshot(vrProxy))).toEqual(
      VrOverlayService.defaultConfig(),
    );
    expect(structuredClone(clonePlainSnapshot(oscProxy))).toEqual(
      OscService.validateConfig(clonePlainSnapshot(oscProxy)),
    );
    expect(structuredClone(clonePlainSnapshot(tplProxy))).toEqual(
      ReportService.loadTemplateSettings(),
    );
  });
});
