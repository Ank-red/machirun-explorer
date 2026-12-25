/** Explorer の 6DoF 姿勢・motionHint 連携と poi:... 沿道施設端点解決の単体テスト */
import { describe, expect, test } from "bun:test";
import type {
  MapFeatureHit,
  RoadGraph,
  RouteEndpointOption,
  WorldCoordinateTransform,
} from "@ankred/toolkit-machirun";
import { CameraPoseMotionDetector } from "@ankred/toolkit-machirun";
import {
  poseToPositionSample,
  resolveRouteEndpointFromHit,
  solveLocalRoute,
} from "../src/core/mapData.ts";

const TRANSFORM: WorldCoordinateTransform = {
  originX: 0,
  originY: 0,
  originZ: 0,
  originLon: 136.0,
  originLat: 36.0,
  metersPerDegreeLon: 90_000,
  metersPerDegreeLat: 110_000,
  rotationDeg: 0,
  invertZ: false,
};

describe("Explorer 姿勢運動判定連携と沿道施設端点解決", () => {
  test("poseToPositionSample と CameraPoseMotionDetector が pitchDeg / rollDeg / motionHint を連携する", () => {
    const sample = poseToPositionSample(
      {
        x: 12,
        y: 3,
        z: -4,
        rx: 1.5,
        ry: 90,
        rz: -2.0,
      },
      1_000,
    );
    expect(sample).not.toBeNull();
    expect(sample!.pitchDeg).toBe(1.5);
    expect(sample!.yawDeg).toBe(90);
    expect(sample!.rollDeg).toBe(-2.0);
    expect(sample!.timestampMs).toBe(1_000);

    const detector = new CameraPoseMotionDetector();
    let lastHint: string | undefined;
    for (let i = 0; i < 40; i += 1) {
      const assessed = detector.pushPose({
        timestampMs: 1_000 + i * 33,
        x: i * 0.4,
        y: 0,
        z: 0,
        rxDeg: 0,
        ryDeg: 90,
        rzDeg: 0,
      });
      if (assessed.motionHint) lastHint = assessed.motionHint;
    }
    expect(lastHint).toBe("vehicle");
  });

  test("resolveRouteEndpointFromHit と solveLocalRoute が長区間エッジ中間施設を poi:... で経路解決する", () => {
    const graph: RoadGraph = {
      schemaVersion: 1,
      nodes: [
        { id: "n0", layerId: "Roads", x: 0, y: 10, z: 0 },
        { id: "n1", layerId: "Roads", x: 500, y: 10, z: 0 },
      ],
      edges: [
        {
          id: "e0",
          layerId: "Roads",
          from: "n0",
          to: "n1",
          lengthM: 500,
          roadClass: "street",
          allowedModes: ["driving", "walking"],
          speedLimitKmh: 36,
          structure: "surface",
        },
      ],
    };
    const hit: MapFeatureHit = {
      layerId: "POI",
      distancePx: 2,
      geometryType: "Point",
      feature: {
        type: "Feature",
        id: "mid-shop",
        geometry: {
          type: "Point",
          coordinates: [
            TRANSFORM.originLon + 250 / TRANSFORM.metersPerDegreeLon,
            TRANSFORM.originLat + 3 / TRANSFORM.metersPerDegreeLat,
          ],
        },
        properties: { name: "沿道売店", category: "shop" },
      },
    };
    const resolved = resolveRouteEndpointFromHit(hit, {
      layers: [],
      roadGraph: graph,
      coordinateTransform: TRANSFORM,
      existingEndpoints: [],
    });
    expect(resolved).not.toBeNull();
    expect(resolved!.endpoint.point).toBeDefined();

    const startEp: RouteEndpointOption = {
      id: "start",
      label: "始点",
      nodeId: "n0",
      point: { x: 0, y: 10, z: 0 },
    };
    const plan = solveLocalRoute(
      graph,
      startEp.point ?? startEp.nodeId!,
      resolved!.endpoint.point ?? resolved!.endpoint.nodeId!,
      {
        mode: "driving",
        startSnapMode: "3d-strict",
        goalSnapMode: resolved!.endpoint.is2D ? "2d-surface" : "3d-strict",
      },
    );
    expect(plan).not.toBeNull();
    expect(plan!.totalDistanceM).toBeGreaterThan(240);
    expect(plan!.totalDistanceM).toBeLessThan(260);
  });
});
