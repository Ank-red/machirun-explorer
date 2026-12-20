/**
 * `@ankred/toolkit-machirun` 連携マップデータ・OSC 座標変換ヘルパーの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  buildLocalRoadNetwork,
  compassLabelFromYaw,
  DEFAULT_WORLD_TRANSFORM,
  parseLocalGeoJsonLayer,
  poseToGeoCenter,
  poseToPositionSample,
  solveLocalRoute,
} from "../src/core/mapData.ts";

describe("mapData helpers", () => {
  test("GeoJSON を検証してレイヤーと道路グラフを構築できる", () => {
    const raw = JSON.stringify({
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          properties: { name: "主要道路" },
          geometry: {
            type: "LineString",
            coordinates: [
              [0, 0],
              [0.001, 0],
              [0.002, 0],
            ],
          },
        },
      ],
    });

    const parsed = parseLocalGeoJsonLayer("sample.geojson", raw, "road");
    expect(parsed.layer.entry.name).toBe("sample");
    expect(parsed.layer.collection.features.length).toBe(1);
    expect(parsed.bounds).not.toBeNull();

    const net = buildLocalRoadNetwork([parsed.layer]);
    expect(net.endpoints.length).toBeGreaterThanOrEqual(2);
    const plan = solveLocalRoute(
      net.graph,
      net.endpoints[0].id,
      net.endpoints[net.endpoints.length - 1].id,
    );
    expect(plan).not.toBeNull();
  });

  test("OSC Pose を PositionSample および地理座標へ変換できる", () => {
    expect(poseToPositionSample(null)).toBeNull();

    const sample = poseToPositionSample(
      { x: 100, y: 5, z: -50, rx: 0, ry: -90, rz: 0 },
      12345,
    );
    expect(sample).toEqual({
      timestampMs: 12345,
      x: 100,
      y: 5,
      z: -50,
      yawDeg: 270,
      source: "osc",
    });

    const geo = poseToGeoCenter(
      { x: 0, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
      DEFAULT_WORLD_TRANSFORM,
    );
    expect(geo.lon).toBeCloseTo(0, 6);
    expect(geo.lat).toBeCloseTo(0, 6);
    expect(compassLabelFromYaw(0)).toBe("N");
    expect(compassLabelFromYaw(90)).toBe("E");
    expect(compassLabelFromYaw(270)).toBe("W");
  });
});
