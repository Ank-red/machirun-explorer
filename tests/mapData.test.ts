/**
 * `@ankred/toolkit-machirun` 連携マップデータ・OSC 座標変換ヘルパーの単体テスト。
 */
import { describe, expect, test } from "bun:test";
import {
  PositionTracker,
  searchMapFeatures,
  worldToGeo,
} from "@ankred/toolkit-machirun";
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
  SEARCH_REFERENCE_MOVE_THRESHOLD_M,
  solveLocalRoute,
  updateSearchReferenceWorld,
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
      pitchDeg: 0,
      yawDeg: 270,
      rollDeg: 0,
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

    const first = resolveRouteEndpointFromHit(hit, {
      layers: [parsedRoad.layer],
      roadGraph: net.graph,
      coordinateTransform: DEFAULT_WORLD_TRANSFORM,
      existingEndpoints: [],
    });
    expect(first).not.toBeNull();
    expect(first?.added).toBe(true);
    expect(first?.endpoint.label).toBe("町林駅前");
    expect(first?.endpoint.category).toBe("landmark");
    expect(first?.nextEndpoints.length).toBe(1);

    const second = resolveRouteEndpointFromHit(hit, {
      layers: [parsedRoad.layer],
      roadGraph: net.graph,
      coordinateTransform: DEFAULT_WORLD_TRANSFORM,
      existingEndpoints: first?.nextEndpoints ?? [],
    });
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
      resolveRouteEndpointFromHit(farHit, {
        layers: [parsedRoad.layer],
        roadGraph: net.graph,
        coordinateTransform: DEFAULT_WORLD_TRANSFORM,
        existingEndpoints: [],
      }),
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
    const railway = parseLocalGeoJsonLayer(
      "railways.geojson",
      JSON.stringify({
        type: "FeatureCollection",
        features: [
          {
            type: "Feature",
            properties: { name: "町林本線" },
            geometry: {
              type: "LineString",
              coordinates: [
                [0, 0],
                [0.002, 0],
              ],
            },
          },
        ],
      }),
      "railway",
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

    const summaries = collectCategorySummaries([road, railway, hiddenBusStop]);
    expect(summaries.map((item) => item.category)).toEqual([
      "bus-stop",
      "railway",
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
    let last = tracker.pushSample({
      ...poseToPositionSample(
        { x: 0, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
        baseMs,
      )!,
      motionHint: "vehicle",
    });
    for (let i = 1; i <= 5; i += 1) {
      last = tracker.pushSample({
        ...poseToPositionSample(
          { x: i * 4, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
          baseMs + i * 1000,
        )!,
        motionHint: "vehicle",
      });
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
              bounds: {
                minLon: -0.01,
                minLat: -0.01,
                maxLon: 0.01,
                maxLat: 0.01,
              },
              defaultBasemapId: "osm",
              basemaps: [
                {
                  id: "vector",
                  label: "ベクター",
                  kind: "vector",
                },
                {
                  id: "osm",
                  label: "航空写真",
                  kind: "xyz",
                  url: "https://example.com/{z}/{x}/{y}.png",
                  maxNativeZoom: 18,
                },
              ],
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
    const normalBundle = await fetchCloudMapBundle({
      catalogUrl: CLOUD_MAP_CATALOG_URL,
      fetchFn: normal.mockFetch,
    });
    expect(normalBundle.manifest.basemaps?.length).toBe(2);
    expect(normalBundle.manifest.defaultBasemapId).toBe("osm");
    expect(normalBundle.manifest.bounds).toEqual({
      minLon: -0.01,
      minLat: -0.01,
      maxLon: 0.01,
      maxLat: 0.01,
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

  test("updateSearchReferenceWorld は 25m 未満の移動を抑止し、25m 以上で更新する", () => {
    expect(SEARCH_REFERENCE_MOVE_THRESHOLD_M).toBe(25);

    const initial = updateSearchReferenceWorld(null, { x: 0, y: 1, z: 0 });
    expect(initial).toEqual({ x: 0, y: 1, z: 0 });

    // 水平 24.9m 以内の移動や垂直方向のみの変化では同一参照を維持する
    const sameHorizontal = updateSearchReferenceWorld(initial, {
      x: 15,
      y: 20,
      z: 19.9,
    });
    expect(sameHorizontal).toBe(initial);

    // 水平 25m 到達で新しい座標へ切り替える
    const moved = updateSearchReferenceWorld(initial, {
      x: 15,
      y: 2,
      z: 20,
    });
    expect(moved).not.toBe(initial);
    expect(moved).toEqual({ x: 15, y: 2, z: 20 });

    // 更新直後に元の方向へ 24.9m 戻ってもチャタリングせず参照を維持する
    const stayedAfterMove = updateSearchReferenceWorld(moved, {
      x: 0.1,
      y: 2,
      z: 0,
    });
    expect(stayedAfterMove).toBe(moved);

    // 無効値では既存参照を維持し、null ではリセットする
    expect(
      updateSearchReferenceWorld(moved, { x: Number.NaN, y: 0, z: 0 }),
    ).toBe(moved);
    expect(updateSearchReferenceWorld(moved, null)).toBeNull();
  });

  test("25m 閾値ゲート後の参照座標で searchMapFeatures の距離ソートが整合する", () => {
    const landmarkLayer = parseLocalGeoJsonLayer(
      "spots.geojson",
      JSON.stringify({
        type: "FeatureCollection",
        features: [
          {
            type: "Feature",
            id: "west",
            properties: { name: "西スポット" },
            geometry: { type: "Point", coordinates: [0, 0] },
          },
          {
            type: "Feature",
            id: "east",
            properties: { name: "東スポット" },
            geometry: { type: "Point", coordinates: [0.0005, 0] },
          },
        ],
      }),
      "landmark",
    ).layer;

    const anchor0 = updateSearchReferenceWorld(null, { x: 0, y: 0, z: 0 })!;
    const geo0 = worldToGeo(anchor0, DEFAULT_WORLD_TRANSFORM);
    const results0 = searchMapFeatures([landmarkLayer], {
      query: "スポット",
      referencePoint: [geo0.lon, geo0.lat],
    });
    expect(results0.map((r) => r.feature.id)).toEqual(["west", "east"]);

    // 20m 移動時はアンカー不変のため検索順も維持される
    const anchor1 = updateSearchReferenceWorld(anchor0, { x: 20, y: 0, z: 0 })!;
    expect(anchor1).toBe(anchor0);

    // 60m（約 0.00054°）移動時はアンカー更新により東スポットが先頭になる
    const anchor2 = updateSearchReferenceWorld(anchor1, { x: 60, y: 0, z: 0 })!;
    expect(anchor2).not.toBe(anchor0);
    const geo2 = worldToGeo(anchor2, DEFAULT_WORLD_TRANSFORM);
    const results2 = searchMapFeatures([landmarkLayer], {
      query: "スポット",
      referencePoint: [geo2.lon, geo2.lat],
    });
    expect(results2.map((r) => r.feature.id)).toEqual(["east", "west"]);
  });
});
