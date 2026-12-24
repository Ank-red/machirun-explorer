/**
 * `@ankred/toolkit-machirun` を利用したローカル地図データ検証・座標変換・検索補助ヘルパー。
 */

// ─── ① 外部・標準モジュール import ───────────────────────────

import {
  buildRoadGraphFromGeoJson,
  computeGeoBoundsFromFeatures,
  findRoute,
  isMapLayerCategory,
  MAP_CATEGORY_SPECS,
  parseSafeGeoJson,
  resolveCategorySpec,
  resolveFeatureRouteAnchor,
  worldToGeo,
} from "@ankred/toolkit-machirun";

// ─── ② 型インポート ─────────────────────────────────────────

import type {
  CategoryVisualSpec,
  GeoBounds,
  GeoPoint,
  MapFeature,
  MapFeatureHit,
  MapLayerCategory,
  MapLayerSource,
  MapSearchResult,
  PositionSample,
  RoadGraph,
  RouteEndpointOption,
  RoutePlan,
  RouteSnapMode,
  TravelMode,
  WorldCoordinateTransform,
  WorldPoint,
} from "@ankred/toolkit-machirun";
import type { Pose } from "./types.ts";

// ─── ③ 定数 ─────────────────────────────────────────────────

/** クラウド配信される地図カタログ JSON の既定 URL */
export const CLOUD_MAP_CATALOG_URL =
  "https://maps.machirun.ank.red/catalog.json";

/** 経路探索で「現在地」を選択肢として扱う際の予約 ID */
export const CURRENT_POSITION_ENDPOINT_ID = "__current_position__";

/** 検索距離ソート用の現在地参照座標を更新する最小水平移動距離（メートル） */
export const SEARCH_REFERENCE_MOVE_THRESHOLD_M = 25;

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

/** Google マップ型カテゴリチップの表示優先順 */
export const MAP_CATEGORY_CHIP_ORDER: readonly MapLayerCategory[] = [
  "bus-stop",
  "railway",
  "public",
  "tourism",
  "shop",
  "landmark",
  "building",
  "bus-route",
  "road",
  "custom",
];

/** 公共交通ルート探索で利用するカテゴリ集合 */
const TRANSIT_LAYER_CATEGORIES = new Set<MapLayerCategory>([
  "bus-route",
  "bus-stop",
]);

/** 移動手段の日本語ラベル定義 */
export const TRAVEL_MODE_LABELS: Record<TravelMode, string> = {
  driving: "自動車",
  transit: "交通機関",
  walking: "徒歩",
};

// ─── ④ 型定義 ───────────────────────────────────────────────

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

/** 経路探索実行オプション */
export interface LocalRouteOptions {
  /** 移動手段（既定: `"driving"`） */
  readonly mode?: TravelMode;
  /** 出発時の進行方位角（度、0〜360、省略可） */
  readonly startYawDeg?: number;
  /** 出発地スナップモード */
  readonly startSnapMode?: RouteSnapMode;
  /** 目的地スナップモード */
  readonly goalSnapMode?: RouteSnapMode;
  /** 交通機関探索時に使用する路線・停留所レイヤー群 */
  readonly transitLayers?: readonly MapLayerSource[];
  /** 公共交通レイヤーのワールド⇔地理座標変換パラメータ */
  readonly coordinateTransform?: WorldCoordinateTransform;
  /** 平均移動速度の上書き値（メートル/秒、省略時は手段別の既定値を使用） */
  readonly averageSpeedMps?: number;
}

/** カテゴリチップ表示用の集計情報 */
export interface MapCategorySummary {
  /** カテゴリ識別子 */
  readonly category: MapLayerCategory;
  /** カテゴリ描画仕様（日本語ラベル・アイコン・既定色） */
  readonly spec: CategoryVisualSpec;
  /** 該当カテゴリに含まれる総地物数 */
  readonly featureCount: number;
}

// ─── ⑤ 公開関数 ─────────────────────────────────────────────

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
 * @param coordinateTransform ワールド⇔地理座標変換パラメータ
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
 * 読み込み済みレイヤーから公共交通探索用の路線・停留所レイヤーを抽出する（非表示含む）
 * @param layers 読み込み済みレイヤー一覧
 */
export function extractTransitLayers(
  layers: readonly MapLayerSource[],
): MapLayerSource[] {
  return layers.filter((layer) =>
    TRANSIT_LAYER_CATEGORIES.has(layer.entry.category),
  );
}

/**
 * 読み込み済みレイヤー群からカテゴリ別の地物数を集計し、チップ表示順で返す
 * @param layers 読み込み済みレイヤー一覧
 */
export function collectCategorySummaries(
  layers: readonly MapLayerSource[],
): MapCategorySummary[] {
  const counts = new Map<MapLayerCategory, number>();
  for (const layer of layers) {
    for (const feature of layer.collection.features) {
      const cat = isMapLayerCategory(feature.properties.category)
        ? feature.properties.category
        : resolveCategorySpec(layer.entry.category).category;
      counts.set(cat, (counts.get(cat) ?? 0) + 1);
    }
  }
  return MAP_CATEGORY_CHIP_ORDER.filter(
    (category) => (counts.get(category) ?? 0) > 0,
  ).map((category) => ({
    category,
    spec: MAP_CATEGORY_SPECS[category],
    featureCount: counts.get(category) ?? 0,
  }));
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
  const anchor = resolveFeatureRouteAnchor(
    hit.feature,
    roadGraph,
    coordinateTransform,
  );
  if (!anchor) return null;

  const rawName = hit.feature.properties.name;
  const label =
    typeof rawName === "string" && rawName.trim().length > 0
      ? rawName.trim()
      : "選択した地点";
  const featureId =
    hit.feature.id !== undefined && String(hit.feature.id).trim().length > 0
      ? String(hit.feature.id).trim()
      : `${hit.layerId}:${anchor.point.x.toFixed(1)}:${anchor.point.z.toFixed(1)}`;

  const existing = existingEndpoints.find(
    (option) =>
      option.id === featureId ||
      option.id === `hit:${featureId}` ||
      (option.label === label &&
        option.point !== undefined &&
        Math.hypot(
          option.point.x - anchor.point.x,
          option.point.z - anchor.point.z,
        ) <= 2.0),
  );
  if (existing) {
    return {
      endpoint: existing,
      nextEndpoints: [...existingEndpoints],
      added: false,
    };
  }

  const category: MapLayerCategory = isMapLayerCategory(
    hit.feature.properties.category,
  )
    ? hit.feature.properties.category
    : (layers.find((layer) => layer.entry.id === hit.layerId)?.entry.category ??
      "landmark");

  const endpoint: RouteEndpointOption = {
    id: `hit:${featureId}`,
    label,
    category,
    point: anchor.point,
    nodeId: anchor.nodeId,
    is2D: anchor.is2D,
  };
  return {
    endpoint,
    nextEndpoints: [...existingEndpoints, endpoint],
    added: true,
  };
}

/**
 * 道路・公共交通ネットワーク上で 2 点間の経路を探索する
 * @param graph 道路グラフ
 * @param start 出発地（ノード ID またはワールド座標）
 * @param goal 目的地（ノード ID またはワールド座標）
 * @param options 移動手段・公共交通レイヤー・座標変換等の探索オプション
 */
export function solveLocalRoute(
  graph: RoadGraph,
  start: string | WorldPoint,
  goal: string | WorldPoint,
  options: LocalRouteOptions = {},
): RoutePlan | null {
  if (typeof start === "string" && !start.trim()) return null;
  if (typeof goal === "string" && !goal.trim()) return null;
  if (typeof start === "string" && typeof goal === "string" && start === goal) {
    return null;
  }
  const mode: TravelMode = options.mode ?? "driving";
  return findRoute(graph, start, goal, {
    mode,
    ...(options.startSnapMode ? { startSnapMode: options.startSnapMode } : {}),
    ...(options.goalSnapMode ? { goalSnapMode: options.goalSnapMode } : {}),
    ...(options.startYawDeg !== undefined
      ? { startYawDeg: options.startYawDeg }
      : {}),
    ...(options.averageSpeedMps !== undefined
      ? { averageSpeedMps: options.averageSpeedMps }
      : {}),
    ...(options.transitLayers ? { transitLayers: options.transitLayers } : {}),
    ...(options.coordinateTransform
      ? { coordinateTransform: options.coordinateTransform }
      : {}),
  });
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
    ...(Number.isFinite(pose.rx) ? { pitchDeg: pose.rx } : {}),
    yawDeg: normalizedYaw,
    ...(Number.isFinite(pose.rz) ? { rollDeg: pose.rz } : {}),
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
 * 座標変換パラメータの同一性判定用キーを生成する
 * @param transform ワールド⇔地理座標変換パラメータ
 */
export function buildTransformKey(transform: WorldCoordinateTransform): string {
  return [
    transform.originX,
    transform.originZ,
    transform.originLon,
    transform.originLat,
    transform.metersPerDegreeLon,
    transform.metersPerDegreeLat,
    transform.rotationDeg ?? 0,
    transform.invertZ ? 1 : 0,
    transform.originY ?? 0,
  ].join(":");
}

/**
 * 検索距離ソート用の現在地参照座標を、水平移動距離が閾値以上のときだけ更新する
 * 閾値未満の移動や高頻度受信時は既存参照をそのまま返し、不要な再検索を抑止する
 * @param current 現在保持している参照ワールド座標（未設定時は `null`）
 * @param next 最新のワールド座標（現在地消失時は `null`）
 * @param thresholdM 更新を許可する最小水平移動距離（メートル、既定: `25`）
 * @returns 更新後の参照座標（閾値未満または無効値の場合は `current` と同一参照）
 */
export function updateSearchReferenceWorld(
  current: WorldPoint | null,
  next: WorldPoint | null,
  thresholdM: number = SEARCH_REFERENCE_MOVE_THRESHOLD_M,
): WorldPoint | null {
  if (!next) return null;
  if (![next.x, next.y, next.z].every(Number.isFinite)) return current;
  if (!current) {
    return { x: next.x, y: next.y, z: next.z };
  }
  const minDistanceM =
    Number.isFinite(thresholdM) && thresholdM >= 0
      ? thresholdM
      : SEARCH_REFERENCE_MOVE_THRESHOLD_M;
  const distanceM = Math.hypot(next.x - current.x, next.z - current.z);
  if (distanceM < minDistanceM) {
    return current;
  }
  return { x: next.x, y: next.y, z: next.z };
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

/**
 * 検索結果オブジェクトから利用者向け表示名を抽出する
 * @param result 横断検索結果
 */
export function getSearchResultName(result: MapSearchResult): string {
  const props = result.feature.properties;
  const candidates = [
    props.name,
    props.RouteName,
    props.routeName,
    props.BusStopName,
    props.busStopName,
  ];
  for (const candidate of candidates) {
    if (typeof candidate === "string" && candidate.trim().length > 0) {
      return candidate.trim();
    }
  }
  return result.layerName;
}

/**
 * 移動速度（m/s）を表示用文字列へ整形する
 * @param speedMps 移動速度（メートル/秒）
 */
export function formatSpeedLabel(speedMps: number | undefined): string {
  if (speedMps === undefined || !Number.isFinite(speedMps) || speedMps <= 0) {
    return "0.0 m/s";
  }
  return `${speedMps.toFixed(1)} m/s`;
}

/**
 * 水平距離（m）を表示用文字列へ整形する
 * @param distanceM 距離（メートル）
 */
export function formatDistanceLabel(distanceM: number | undefined): string {
  if (distanceM === undefined || !Number.isFinite(distanceM) || distanceM < 0) {
    return "";
  }
  if (distanceM >= 1000) {
    return `${(distanceM / 1000).toFixed(2)} km`;
  }
  return `${Math.round(distanceM)} m`;
}
