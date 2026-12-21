/**
 * `@ankred/toolkit-machirun` を利用したローカル地図データ検証・座標変換ヘルパー。
 */

import {
  buildRoadGraphFromGeoJson,
  computeGeoBoundsFromFeatures,
  findRoute,
  isMapLayerCategory,
  MAP_CATEGORY_SPECS,
  parseSafeGeoJson,
  resolveFeatureNearestRoadNodeId,
  worldToGeo,
} from "@ankred/toolkit-machirun";
import type {
  GeoBounds,
  GeoPoint,
  MapFeature,
  MapFeatureHit,
  MapLayerCategory,
  MapLayerSource,
  PositionSample,
  RoadGraph,
  RouteEndpointOption,
  RoutePlan,
  WorldCoordinateTransform,
} from "@ankred/toolkit-machirun";
import type { Pose } from "./types.ts";

/** クラウド配信される地図カタログ JSON の既定 URL */
export const CLOUD_MAP_CATALOG_URL =
  "https://maps.machirun.ank.red/catalog.json";

/** ワールド座標から地理座標へ投影するための既定パラメータ（1m ≈ 1/111320度） */
export const DEFAULT_WORLD_TRANSFORM: WorldCoordinateTransform = {
  originX: 0,
  originZ: 0,
  originLon: 0,
  originLat: 0,
  metersPerDegreeLon: 111_320,
  metersPerDegreeLat: 111_320,
  rotationDeg: 0,
  invertZ: false,
  originY: 0,
};

/** 初期表示の地図中心座標 */
export const DEFAULT_MAP_CENTER: GeoPoint = { lon: 0, lat: 0 };

/** 道路グラフ構築時の結果型 */
export interface ParsedLocalGeoJsonResult {
  /** 検証・構築された単一レイヤー */
  readonly layer: MapLayerSource;
  /** 地物群から計算された境界矩形（地物が空の場合は `null`） */
  readonly bounds: GeoBounds | null;
}

/** 地物ヒットから経路探索の端点候補を解決した結果型 */
export interface ResolvedHitRouteEndpoint {
  /** 出発地または目的地に設定する候補端点 */
  readonly endpoint: RouteEndpointOption;
  /** 必要に応じて追加反映した後の候補一覧 */
  readonly nextEndpoints: RouteEndpointOption[];
  /** 既存候補に未登録で新規追加したかどうか */
  readonly added: boolean;
}

/**
 * ローカル選択された GeoJSON ファイル文字列を安全に検証し、表示用レイヤーへ変換する
 * @param fileName 読み込みファイル名（レイヤー表示名および ID 生成に使用）
 * @param rawText JSON テキスト本体
 * @param category 既定カテゴリ（省略時は `"custom"`）
 */
export function parseLocalGeoJsonLayer(
  fileName: string,
  rawText: string,
  category: MapLayerCategory = "custom",
): ParsedLocalGeoJsonResult {
  const collection = parseSafeGeoJson(rawText, { enforceLonLatBounds: false });
  const baseName = fileName.replace(/\.(?:geo)?json$/i, "").trim() || "layer";
  const spec = MAP_CATEGORY_SPECS[category];
  const layer: MapLayerSource = {
    entry: {
      id: `${baseName}-${Date.now()}`,
      name: baseName,
      category,
      url: `/local/${encodeURIComponent(fileName)}`,
      defaultVisible: spec.defaultVisible,
      color: spec.defaultColor,
      zIndex: spec.zIndex,
      featureCount: collection.features.length,
    },
    collection,
    visible: true,
  };
  const bounds = computeGeoBoundsFromFeatures([collection]);
  return { layer, bounds };
}

/**
 * 読み込み済みレイヤー群から道路グラフを構築し、経路探索用の候補一覧を返す
 * @param layers 現在読み込まれている地図レイヤー配列
 */
export function buildLocalRoadNetwork(
  layers: readonly MapLayerSource[],
  coordinateTransform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM,
): {
  graph: RoadGraph;
  endpoints: RouteEndpointOption[];
} {
  const roadInputs = layers
    .filter(
      (layer) =>
        layer.visible &&
        layer.collection.features.some(
          (f) =>
            f.geometry.type === "LineString" ||
            f.geometry.type === "MultiLineString",
        ),
    )
    .map((layer) => ({
      layerId: layer.entry.id,
      collection: layer.collection,
    }));

  if (roadInputs.length === 0) {
    return {
      graph: { schemaVersion: 1, nodes: [], edges: [] },
      endpoints: [],
    };
  }

  const graph = buildRoadGraphFromGeoJson(roadInputs, { coordinateTransform });
  const endpoints: RouteEndpointOption[] = graph.nodes
    .slice(0, 200)
    .map((node, index) => ({
      id: node.id,
      label: `ノード ${index + 1} (${node.x.toFixed(1)}, ${node.z.toFixed(1)})`,
      category: "road",
    }));

  return { graph, endpoints };
}

/**
 * 選択した地物の最寄り道路ノード ID を解決し、候補一覧に未登録であれば追加した一覧を返す
 * @param hit 選択された地物ヒット情報
 * @param layers 現在読み込まれている地図レイヤー一覧
 * @param roadGraph 探索対象の道路グラフ
 * @param coordinateTransform 座標変換パラメータ
 * @param existingEndpoints 既存の経路端点候補一覧
 * @returns 解決結果（近くに道路ノードがない場合は `null`）
 */
export function resolveRouteEndpointFromHit(
  hit: MapFeatureHit,
  layers: readonly MapLayerSource[],
  roadGraph: RoadGraph,
  coordinateTransform: WorldCoordinateTransform,
  existingEndpoints: readonly RouteEndpointOption[],
): ResolvedHitRouteEndpoint | null {
  const nodeId = resolveFeatureNearestRoadNodeId(
    hit.feature,
    roadGraph,
    coordinateTransform,
  );
  if (!nodeId) return null;

  const existing = existingEndpoints.find((option) => option.id === nodeId);
  if (existing) {
    return {
      endpoint: existing,
      nextEndpoints: [...existingEndpoints],
      added: false,
    };
  }

  const rawName = hit.feature.properties.name;
  const label =
    typeof rawName === "string" && rawName.trim().length > 0
      ? rawName.trim()
      : "選択した地点";
  const category: MapLayerCategory = isMapLayerCategory(
    hit.feature.properties.category,
  )
    ? hit.feature.properties.category
    : (layers.find((layer) => layer.entry.id === hit.layerId)?.entry.category ??
      "landmark");

  const endpoint: RouteEndpointOption = { id: nodeId, label, category };
  return {
    endpoint,
    nextEndpoints: [...existingEndpoints, endpoint],
    added: true,
  };
}

/**
 * 道路グラフ上で 2 点間の経路を探索する
 * @param graph 道路グラフ
 * @param startId 出発ノード ID
 * @param goalId 目的ノード ID
 */
export function solveLocalRoute(
  graph: RoadGraph,
  startId: string,
  goalId: string,
): RoutePlan | null {
  if (!startId || !goalId || startId === goalId) return null;
  return findRoute(graph, startId, goalId, { averageSpeedMps: 10 });
}

/**
 * OSC `/usercamera/Pose` 生値を `@ankred/toolkit-machirun` の `PositionSample` へ変換する
 * @param pose OSC 座標・姿勢（未取得時は `null`）
 * @param timestampMs 受信エポックミリ秒
 */
export function poseToPositionSample(
  pose: Pose | null,
  timestampMs: number = Date.now(),
): PositionSample | null {
  if (!pose) return null;
  if (![pose.x, pose.y, pose.z, pose.ry].every(Number.isFinite)) {
    return null;
  }
  const normalizedYaw = ((pose.ry % 360) + 360) % 360;
  return {
    timestampMs,
    x: pose.x,
    y: pose.y,
    z: pose.z,
    yawDeg: normalizedYaw,
    source: "osc",
  };
}

/**
 * OSC 座標を現在変換パラメータで地理座標へ投影する
 * @param pose OSC 座標・姿勢
 * @param transform 座標変換パラメータ
 */
export function poseToGeoCenter(
  pose: Pose,
  transform: WorldCoordinateTransform = DEFAULT_WORLD_TRANSFORM,
): GeoPoint {
  return worldToGeo({ x: pose.x, y: pose.y, z: pose.z }, transform);
}

/**
 * 境界矩形の中心座標を算出する
 * @param bounds 境界矩形
 */
export function boundsCenter(bounds: GeoBounds): GeoPoint {
  return {
    lon: (bounds.minLon + bounds.maxLon) * 0.5,
    lat: (bounds.minLat + bounds.maxLat) * 0.5,
  };
}

/**
 * 道路ノード ID ではなく地物中心座標から最寄りノードを探すための座標抽出
 * @param feature 対象地物
 */
export function extractFeatureRepresentativePoint(
  feature: MapFeature,
): GeoPoint | null {
  const geom = feature.geometry;
  if (geom.type === "Point") {
    return { lon: geom.coordinates[0], lat: geom.coordinates[1] };
  }
  if (geom.type === "LineString" && geom.coordinates[0]) {
    return { lon: geom.coordinates[0][0], lat: geom.coordinates[0][1] };
  }
  if (geom.type === "MultiLineString" && geom.coordinates[0]?.[0]) {
    return { lon: geom.coordinates[0][0][0], lat: geom.coordinates[0][0][1] };
  }
  if (geom.type === "Polygon" && geom.coordinates[0]?.[0]) {
    return { lon: geom.coordinates[0][0][0], lat: geom.coordinates[0][0][1] };
  }
  return null;
}

/**
 * 角度（度）を 8 方位ラベル（`N`〜`NW`）へ変換する
 * @param yawDeg 方位角（度）
 */
export function compassLabelFromYaw(yawDeg: number | undefined): string {
  if (yawDeg === undefined || !Number.isFinite(yawDeg)) return "--";
  const norm = ((yawDeg % 360) + 360) % 360;
  const dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"] as const;
  return dirs[Math.floor((norm + 22.5) / 45) % 8] ?? "N";
}
