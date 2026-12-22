/**
 * `@ankred/toolkit-machirun` 連携マップデータ・OSC 座標変換ヘルパーの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import { PositionTracker } from "@ankred/toolkit-machirun";
import { fetchCloudMapBundle } from "@ankred/toolkit-machirun/cloud";
import type { MapFeatureHit, MapLayerSource } from "@ankred/toolkit-machirun";
import {
  buildLocalRoadNetwork,
  buildTransformKey,
  CLOUD_MAP_CATALOG_URL,
  collectCategorySummaries,
  compassLabelFromYaw,
  DEFAULT_WORLD_TRANSFORM,
  extractTransitLayers,
  formatDistanceLabel,
  formatSpeedLabel,
  getSearchResultName,
  parseLocalGeoJsonLayer,
  poseToGeoCenter,
  poseToPositionSample,
  resolveRouteEndpointFromHit,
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

  test("クラウド地図カタログ URL が既定の配信先を指す", () => {
    expect(CLOUD_MAP_CATALOG_URL).toBe(
      "https://maps.machirun.ank.red/catalog.json",
    );
  });

  test("選択地物の最寄り道路ノードを解決し、未登録時のみ候補に追加する", () => {
    const roadRaw = JSON.stringify({
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          properties: { name: "中央通り" },
          geometry: {
            type: "LineString",
            coordinates: [
              [0, 0],
              [0.001, 0],
            ],
          },
        },
      ],
    });
    const parsedRoad = parseLocalGeoJsonLayer("road.geojson", roadRaw, "road");
    const net = buildLocalRoadNetwork([parsedRoad.layer]);

    const hit: MapFeatureHit = {
      layerId: parsedRoad.layer.entry.id,
      geometryType: "Point",
      distancePx: 2,
      feature: {
        type: "Feature",
        id: "spot-1",
        properties: { name: "町林駅前", category: "landmark" },
        geometry: { type: "Point", coordinates: [0.00001, 0] },
      },
    };

    const first = resolveRouteEndpointFromHit(
      hit,
      [parsedRoad.layer],
      net.graph,
      DEFAULT_WORLD_TRANSFORM,
      [],
    );
    expect(first).not.toBeNull();
    expect(first?.added).toBe(true);
    expect(first?.endpoint.label).toBe("町林駅前");
    expect(first?.endpoint.category).toBe("landmark");
    expect(first?.nextEndpoints.length).toBe(1);

    const second = resolveRouteEndpointFromHit(
      hit,
      [parsedRoad.layer],
      net.graph,
      DEFAULT_WORLD_TRANSFORM,
      first?.nextEndpoints ?? [],
    );
    expect(second).not.toBeNull();
    expect(second?.added).toBe(false);
    expect(second?.endpoint.id).toBe(first?.endpoint.id);
    expect(second?.nextEndpoints.length).toBe(1);

    const farHit: MapFeatureHit = {
      ...hit,
      feature: {
        ...hit.feature,
        geometry: { type: "Point", coordinates: [0.1, 0.1] },
      },
    };
    expect(
      resolveRouteEndpointFromHit(
        farHit,
        [parsedRoad.layer],
        net.graph,
        DEFAULT_WORLD_TRANSFORM,
        [],
      ),
    ).toBeNull();
  });

  test("カテゴリ集計・交通レイヤー抽出・表示整形ヘルパーが正しく動作する", () => {
    const busStop = parseLocalGeoJsonLayer(
      "bus-stops.geojson",
      JSON.stringify({
        type: "FeatureCollection",
        features: [
          {
            type: "Feature",
            properties: { name: "中央停留所" },
            geometry: { type: "Point", coordinates: [0, 0] },
          },
        ],
      }),
      "bus-stop",
    ).layer;
    const hiddenBusStop: MapLayerSource = { ...busStop, visible: false };
    const road = parseLocalGeoJsonLayer(
      "roads.geojson",
      JSON.stringify({
        type: "FeatureCollection",
        features: [
          {
            type: "Feature",
            properties: { name: "本通り" },
            geometry: {
              type: "LineString",
              coordinates: [
                [0, 0],
                [0.001, 0],
              ],
            },
          },
        ],
      }),
      "road",
    ).layer;

    const summaries = collectCategorySummaries([road, hiddenBusStop]);
    expect(summaries.map((item) => item.category)).toEqual([
      "bus-stop",
      "road",
    ]);
    expect(summaries[0]?.featureCount).toBe(1);

    const transitLayers = extractTransitLayers([road, hiddenBusStop]);
    expect(transitLayers.length).toBe(1);
    expect(transitLayers[0]?.entry.category).toBe("bus-stop");

    expect(formatSpeedLabel(undefined)).toBe("0.0 m/s");
    expect(formatSpeedLabel(3.26)).toBe("3.3 m/s");
    expect(formatDistanceLabel(420.4)).toBe("420 m");
    expect(formatDistanceLabel(1250)).toBe("1.25 km");
    expect(
      getSearchResultName({
        layerId: hiddenBusStop.entry.id,
        layerName: hiddenBusStop.entry.name,
        category: "bus-stop",
        feature: hiddenBusStop.collection.features[0]!,
        center: [0, 0],
        score: 1000,
      }),
    ).toBe("中央停留所");
    expect(buildTransformKey(DEFAULT_WORLD_TRANSFORM)).toContain("111320");
  });

  test("マルチモーダル経路探索および現在地座標出発が動作する", () => {
    const roadLayer = parseLocalGeoJsonLayer(
      "roads.geojson",
      JSON.stringify({
        type: "FeatureCollection",
        features: [
          {
            type: "Feature",
            properties: { name: "東西通り" },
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
      }),
      "road",
    ).layer;
    const net = buildLocalRoadNetwork([roadLayer]);
    const goalId = net.endpoints[net.endpoints.length - 1]!.id;

    const drivingPlan = solveLocalRoute(
      net.graph,
      { x: 50, y: 0, z: 0 },
      goalId,
      { mode: "driving", coordinateTransform: DEFAULT_WORLD_TRANSFORM },
    );
    const walkingPlan = solveLocalRoute(
      net.graph,
      { x: 50, y: 0, z: 0 },
      goalId,
      { mode: "walking", coordinateTransform: DEFAULT_WORLD_TRANSFORM },
    );
    const transitPlan = solveLocalRoute(
      net.graph,
      { x: 50, y: 0, z: 0 },
      goalId,
      {
        mode: "transit",
        transitLayers: [],
        coordinateTransform: DEFAULT_WORLD_TRANSFORM,
      },
    );

    expect(drivingPlan).not.toBeNull();
    expect(walkingPlan).not.toBeNull();
    expect(transitPlan).not.toBeNull();
    expect(walkingPlan!.estimatedDurationSec!).toBeGreaterThan(
      drivingPlan!.estimatedDurationSec!,
    );
  });

  test("PositionTracker が coordinateTransform 付きで自動方位補正を行う", () => {
    const tracker = new PositionTracker({
      coordinateTransform: DEFAULT_WORLD_TRANSFORM,
    });
    const baseMs = 1_700_000_000_000;
    let last = tracker.pushSample(
      poseToPositionSample({ x: 0, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, baseMs)!,
    );
    for (let i = 1; i <= 5; i += 1) {
      last = tracker.pushSample(
        poseToPositionSample(
          { x: i * 2, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
          baseMs + i * 1000,
        )!,
      );
    }
    expect(last.headingCalibrated).toBe(true);
    expect(last.speedMps).toBeGreaterThan(0);
    expect(last.yawDeg).toBeCloseTo(90, 0);
  });

  test("fetchCloudMapBundle が bustCache オプションに応じてキャッシュ回避を伝搬する", async () => {
    const createMockFetch = () => {
      const calls: Array<{ url: string; cache?: RequestCache }> = [];
      const mockFetch = (async (
        input: RequestInfo | URL,
        init?: RequestInit,
      ) => {
        const url = String(input);
        calls.push({ url, cache: init?.cache });
        const parsedUrl = new URL(url);
        const path = parsedUrl.pathname;

        if (path === "/catalog.json") {
          return new Response(
            JSON.stringify({
              schemaVersion: 1,
              generatedAt: "2026-12-22T00:00:00Z",
              defaultWorldId: "sample-world",
              worlds: [
                {
                  id: "sample-world",
                  name: "サンプル街",
                  manifestUrl: "./worlds/sample/manifest.json",
                },
              ],
            }),
            { status: 200, headers: { "content-type": "application/json" } },
          );
        }

        if (path === "/worlds/sample/manifest.json") {
          return new Response(
            JSON.stringify({
              schemaVersion: 2,
              generatedAt: "2026-12-22T00:00:00Z",
              dataVersion: "v20261222",
              layers: [
                {
                  id: "roads",
                  name: "道路",
                  category: "road",
                  url: "./roads.geojson",
                },
              ],
            }),
            { status: 200, headers: { "content-type": "application/json" } },
          );
        }

        if (path === "/worlds/sample/roads.geojson") {
          return new Response(
            JSON.stringify({
              type: "FeatureCollection",
              features: [],
            }),
            { status: 200, headers: { "content-type": "application/json" } },
          );
        }

        return new Response("Not Found", { status: 404 });
      }) as typeof fetch;

      return { calls, mockFetch };
    };

    const normal = createMockFetch();
    await fetchCloudMapBundle({
      catalogUrl: CLOUD_MAP_CATALOG_URL,
      fetchFn: normal.mockFetch,
    });
    expect(normal.calls.length).toBe(3);
    for (const call of normal.calls) {
      expect(call.cache).toBeUndefined();
      expect(new URL(call.url).searchParams.has("_cb")).toBe(false);
    }
    expect(new URL(normal.calls[2]!.url).searchParams.get("v")).toBe(
      "v20261222",
    );

    const busted = createMockFetch();
    await fetchCloudMapBundle({
      catalogUrl: CLOUD_MAP_CATALOG_URL,
      bustCache: true,
      fetchFn: busted.mockFetch,
    });
    expect(busted.calls.length).toBe(3);
    for (const call of busted.calls) {
      expect(call.cache).toBe("no-store");
      expect(new URL(call.url).searchParams.has("_cb")).toBe(true);
    }
    expect(new URL(busted.calls[2]!.url).searchParams.get("v")).toBe(
      "v20261222",
    );
  });
});
