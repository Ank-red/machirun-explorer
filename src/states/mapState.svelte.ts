/** `@ankred/toolkit-machirun` 統合地図タブの状態管理クラス。 */

// ─── ① 外部・標準モジュール import ───────────────────────────

import {
  CameraPoseMotionDetector,
  computeGeoBoundsFromFeatures,
  PositionTracker,
  resolveActiveBasemapId,
  searchMapFeatures,
  worldToGeo,
} from "@ankred/toolkit-machirun";
import type {
  GeoBounds,
  GeoPoint,
  GeoPosition,
  MapBackgroundConfig,
  MapBasemapEntry,
  MapFeatureHit,
  MapLayerCategory,
  MapLayerSource,
  MapOrientationMode,
  MapSearchResult,
  PositionSample,
  PositionSnapshot,
  RoadGraph,
  RouteEndpointOption,
  RouteGuidanceStep,
  RoutePlan,
  TravelMode,
  WorldCoordinateTransform,
  WorldPoint,
} from "@ankred/toolkit-machirun";
import { fetchCloudMapBundle } from "@ankred/toolkit-machirun/cloud";
// ─── ② 型インポート ─────────────────────────────────────────
import {
  buildTransformKey,
  CLOUD_MAP_CATALOG_URL,
  collectCategorySummaries,
  CURRENT_POSITION_ENDPOINT_ID,
  DEFAULT_MAP_CENTER,
  DEFAULT_WORLD_TRANSFORM,
  extractTransitLayers,
  poseToGeoCenter,
  poseToPositionSample,
  resolveRouteEndpointFromHit,
  solveLocalRoute,
  TRAVEL_MODE_LABELS,
  updateSearchReferenceWorld,
} from "../core/mapData.ts";
import type { MapCategorySummary } from "../core/mapData.ts";
import type { Pose } from "../core/types.ts";

// ─── ③ 定数 ─────────────────────────────────────────────────

/** 検索結果の最大表示・ハイライト件数 */
const MAX_SEARCH_RESULTS = 30;

// ─── ⑤ 公開クラス ───────────────────────────────────────────

/** クラウド地図の自動読込・検索・カテゴリフィルタ・Heading-Up・マルチモーダル経路探索・ 自動方位補正付き位置追跡を担う状態クラス */
export class MapState {
  /** 読み込み済みの地図レイヤー一覧（大型データのため参照置換のみ追跡） */
  layers = $state.raw<MapLayerSource[]>([]);

  /** 背景レイヤー設定（`basemaps` 未提供時のフォールバック） */
  background = $state.raw<MapBackgroundConfig>({ kind: "none" });

  /** 切替可能な背景レイヤー定義一覧 */
  basemaps = $state.raw<MapBasemapEntry[]>([]);

  /** 現在選択中の背景レイヤー ID */
  activeBasemapId = $state<string>("");

  /** パン・最小ズームを制限する地理境界 */
  maxBounds = $state.raw<GeoBounds | undefined>(undefined);

  /** Google マップ型検索バーのクエリ */
  searchQuery = $state<string>("");

  /** 折りたたみ詳細レイヤーパネル内の検索クエリ */
  layerSearchQuery = $state<string>("");

  /** 選択中の検索カテゴリチップ一覧（空配列時は全カテゴリ対象） */
  selectedCategories = $state.raw<MapLayerCategory[]>([]);

  /** 現在の地図中心地理座標 */
  center = $state<GeoPoint>({ ...DEFAULT_MAP_CENTER });

  /** 現在のズームレベル */
  zoom = $state<number>(15);

  /** 地図の時計回り回転角（度、0 = North-Up） */
  bearingDeg = $state<number>(0);

  /** 地図の回転追従モード（`north-up` / `heading-up`） */
  orientationMode = $state<MapOrientationMode>("north-up");

  /** 現在地へ地図中心を追従するかどうか */
  followPosition = $state<boolean>(false);

  /** ワールド座標⇔地理座標変換パラメータ */
  coordinateTransform = $state.raw<WorldCoordinateTransform>({
    ...DEFAULT_WORLD_TRANSFORM,
  });

  /** 選択中の地物ヒット情報（GeoJSON 地物を含むため参照置換のみ追跡） */
  selectedHit = $state.raw<MapFeatureHit | null>(null);

  /** 経路探索用の出発ノード ID（または `CURRENT_POSITION_ENDPOINT_ID`） */
  routeStartId = $state<string>("");

  /** 経路探索用の目的ノード ID（または `CURRENT_POSITION_ENDPOINT_ID`） */
  routeGoalId = $state<string>("");

  /** 選択中の移動手段（`driving` / `transit` / `walking`） */
  travelMode = $state<TravelMode>("driving");

  /** 探索済み経路計画（参照置換のみ追跡） */
  routePlan = $state.raw<RoutePlan | null>(null);

  /** 構築済み道路グラフ（大型データのため参照置換のみ追跡） */
  roadGraph = $state.raw<RoadGraph>({ schemaVersion: 1, nodes: [], edges: [] });

  /** 経路探索の候補端点一覧（参照置換のみ追跡） */
  routeEndpoints = $state.raw<RouteEndpointOption[]>([]);

  /** 自動方位補正・平滑化済みの現在地スナップショット */
  positionSnapshot = $state<PositionSnapshot | null>(null);

  /** 検索距離ソート用の現在地参照ワールド座標（25m 移動閾値で更新） */
  private searchReferenceWorld = $state.raw<WorldPoint | null>(null);

  /** クラウド地図を読み込み中かどうか */
  isLoading = $state<boolean>(false);

  /** 最終読み込み完了時刻の表示用文字列（未読込時は空文字） */
  lastLoadedAt = $state<string>("");

  /** 地図読み込み・経路探索時のエラーメッセージ */
  errorMessage = $state<string>("");

  /** 読み込み完了・操作直後の案内メッセージ */
  noticeMessage = $state<string>("");

  /** 実データに存在するカテゴリチップ集計一覧 */
  readonly availableCategories: MapCategorySummary[];

  /** 検索クエリ・選択カテゴリに基づく横断検索結果（未指定時は空） */
  readonly searchResults: MapSearchResult[];

  /** 親レイヤー非表示時でも強調表示する検索結果一覧 */
  readonly highlightedFeatures: MapSearchResult[];

  /** 検索またはカテゴリ絞り込みが有効かどうか */
  readonly hasActiveSearch: boolean;

  /** 有効な現在地スナップショットを保持しているかどうか */
  readonly hasCurrentPosition: boolean;

  private positionTracker: PositionTracker;
  private readonly motionDetector = new CameraPoseMotionDetector();
  private readonly sampleConverter = poseToPositionSample;
  private trackerTransformKey: string;
  private lastTrackedPoseKey = "";
  private lastPoseInput: { pose: Pose; receivedAtIso?: string | null } | null =
    null;

  constructor() {
    this.trackerTransformKey = buildTransformKey(DEFAULT_WORLD_TRANSFORM);
    this.positionTracker = new PositionTracker({
      coordinateTransform: DEFAULT_WORLD_TRANSFORM,
    });

    this.availableCategories = $derived(collectCategorySummaries(this.layers));
    this.hasActiveSearch = $derived(
      this.searchQuery.trim().length > 0 || this.selectedCategories.length > 0,
    );
    this.hasCurrentPosition = $derived(this.positionSnapshot !== null);

    this.searchResults = $derived.by(() => {
      if (!this.hasActiveSearch) return [];
      const transform = this.coordinateTransform;
      const refWorld = this.searchReferenceWorld;
      const referenceGeo = refWorld
        ? worldToGeo(refWorld, transform)
        : this.center;
      const referencePoint: GeoPosition = [referenceGeo.lon, referenceGeo.lat];

      return searchMapFeatures(this.layers, {
        query: this.searchQuery,
        categories: this.selectedCategories,
        referencePoint,
        limit: MAX_SEARCH_RESULTS,
      });
    });

    this.highlightedFeatures = $derived(this.searchResults);
  }

  /** OSC 生座標を変換した位置サンプルを返す */
  toPositionSample(pose: Pose | null): PositionSample | null {
    return this.sampleConverter(pose);
  }

  /**
   * 最新の VRChat OSC 座標を `PositionTracker` へ投入し、 自動方位補正・速度平滑化済みスナップショットを更新する
   *
   * @param pose OSC 座標・姿勢（未取得時は `null`）
   * @param receivedAtIso 受信日時 ISO-8601 文字列
   */
  pushPose(
    pose: Pose | null,
    receivedAtIso?: string | null,
  ): PositionSnapshot | null {
    if (!pose) {
      this.lastPoseInput = null;
      this.resetPositionTracking();
      return null;
    }

    this.lastPoseInput = { pose, receivedAtIso };
    const parsedTime = receivedAtIso ? Date.parse(receivedAtIso) : Number.NaN;
    const timestampMs = Number.isFinite(parsedTime) ? parsedTime : Date.now();
    const poseKey = `${timestampMs}:${pose.x}:${pose.y}:${pose.z}:${pose.ry}`;
    if (poseKey === this.lastTrackedPoseKey && this.positionSnapshot) {
      return this.positionSnapshot;
    }

    const sample = poseToPositionSample(pose, timestampMs);
    if (!sample) return this.positionSnapshot;

    const assessment = this.motionDetector.pushPose({
      timestampMs,
      x: pose.x,
      y: pose.y,
      z: pose.z,
      ...(Number.isFinite(pose.rx) ? { rxDeg: pose.rx } : {}),
      ...(Number.isFinite(pose.ry) ? { ryDeg: pose.ry } : {}),
      ...(Number.isFinite(pose.rz) ? { rzDeg: pose.rz } : {}),
    });
    const enrichedSample: PositionSample = {
      ...sample,
      ...(assessment.motionHint ? { motionHint: assessment.motionHint } : {}),
    };

    this.ensurePositionTracker(this.coordinateTransform);
    const snapshot = this.positionTracker.pushSample(enrichedSample);
    this.lastTrackedPoseKey = poseKey;
    this.positionSnapshot = snapshot;
    const nextSearchRef = updateSearchReferenceWorld(
      this.searchReferenceWorld,
      { x: snapshot.x, y: snapshot.y, z: snapshot.z },
    );
    if (nextSearchRef !== this.searchReferenceWorld) {
      this.searchReferenceWorld = nextSearchRef;
    }
    return snapshot;
  }

  /** 位置追跡履歴と自動方位補正バイアスを初期化する */
  resetPositionTracking(): void {
    this.motionDetector.reset();
    this.positionTracker.reset();
    this.lastTrackedPoseKey = "";
    this.positionSnapshot = null;
    this.searchReferenceWorld = null;
  }

  /** 現在地へ地図中心を即座に移動し、追従を有効化する */
  centerOnPose(pose: Pose | null): void {
    const snap = this.positionSnapshot;
    if (snap) {
      this.center = worldToGeo(
        { x: snap.x, y: snap.y, z: snap.z },
        this.coordinateTransform,
      );
      this.followPosition = true;
      this.noticeMessage = "現在地へ移動しました";
      return;
    }
    if (!pose) return;
    this.center = poseToGeoCenter(pose, this.coordinateTransform);
    this.followPosition = true;
    this.noticeMessage = "現在地へ移動しました";
  }

  /** 地図の向き追従モードを切り替える（`north-up` / `heading-up`） */
  toggleOrientationMode(): void {
    this.orientationMode =
      this.orientationMode === "north-up" ? "heading-up" : "north-up";
    if (this.orientationMode === "north-up") {
      this.bearingDeg = 0;
    }
  }

  /** 検索カテゴリチップの選択状態をトグルする */
  toggleCategory(category: MapLayerCategory): void {
    if (this.selectedCategories.includes(category)) {
      this.selectedCategories = this.selectedCategories.filter(
        (item) => item !== category,
      );
    } else {
      this.selectedCategories = [...this.selectedCategories, category];
    }
  }

  /** 検索クエリと選択カテゴリをクリアする */
  clearSearch(): void {
    this.searchQuery = "";
    this.selectedCategories = [];
  }

  /** 検索結果を選択し、地図中心を該当施設へ移動する */
  selectSearchResult(result: MapSearchResult): void {
    this.selectedHit = {
      layerId: result.layerId,
      feature: result.feature,
      distancePx: 0,
      geometryType: result.feature.geometry.type,
    };
    this.followPosition = false;
    this.center = { lon: result.center[0], lat: result.center[1] };
    this.zoom = Math.max(this.zoom, 16);
  }

  /** 背景レイヤーの選択 ID を切り替える */
  setActiveBasemap(id: string): void {
    this.activeBasemapId = resolveActiveBasemapId(this.basemaps, id);
  }

  /**
   * クラウド配信中の最新地図データを一括取得して反映する
   *
   * @param options 取得オプション（`bustCache: true` でキャッシュを回避して再取得）
   */
  async loadCloudMap(options?: { bustCache?: boolean }): Promise<void> {
    if (this.isLoading) return;
    this.isLoading = true;
    this.errorMessage = "";
    this.noticeMessage = "";

    try {
      const bundle = await fetchCloudMapBundle({
        catalogUrl: CLOUD_MAP_CATALOG_URL,
        bustCache: options?.bustCache,
      });
      const basemaps = bundle.manifest.basemaps ?? [];
      const bounds =
        bundle.world?.bounds ??
        bundle.manifest.bounds ??
        computeGeoBoundsFromFeatures(
          bundle.layers.map((layer) => layer.collection),
        ) ??
        undefined;
      this.layers = [...bundle.layers];
      this.basemaps = [...basemaps];
      this.activeBasemapId = resolveActiveBasemapId(
        basemaps,
        bundle.manifest.defaultBasemapId,
      );
      this.maxBounds = bounds;
      this.coordinateTransform = { ...bundle.coordinateTransform };
      this.roadGraph = bundle.roadGraph;
      this.routeEndpoints = [...bundle.routeEndpoints];
      this.followPosition = false;
      this.center = { ...bundle.center };
      this.zoom = bundle.zoom;
      this.background = { kind: "none" };
      this.selectedHit = null;
      this.routePlan = null;

      this.ensurePositionTracker(bundle.coordinateTransform);
      if (this.lastPoseInput) {
        this.lastTrackedPoseKey = "";
        this.pushPose(
          this.lastPoseInput.pose,
          this.lastPoseInput.receivedAtIso,
        );
      }

      const validEndpointIds = new Set([
        ...bundle.roadGraph.nodes.map((node) => node.id),
        ...bundle.routeEndpoints.map((ep) => ep.id),
      ]);
      if (
        this.routeStartId &&
        this.routeStartId !== CURRENT_POSITION_ENDPOINT_ID &&
        !validEndpointIds.has(this.routeStartId)
      ) {
        this.routeStartId = "";
      }
      if (
        this.routeGoalId &&
        this.routeGoalId !== CURRENT_POSITION_ENDPOINT_ID &&
        !validEndpointIds.has(this.routeGoalId)
      ) {
        this.routeGoalId = "";
      }

      this.lastLoadedAt = new Date().toLocaleTimeString("ja-JP", {
        hour: "2-digit",
        minute: "2-digit",
      });
      this.noticeMessage = bundle.world
        ? `${bundle.world.name}の地図を読み込みました`
        : "最新の地図を読み込みました";
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err);
      this.errorMessage = `地図の読み込みに失敗しました。通信状況を確認して「最新の地図に更新」をお試しください。（${detail}）`;
    } finally {
      this.isLoading = false;
    }
  }

  /** レイヤー表示状態を切り替える */
  toggleLayer(layerId: string, visible: boolean): void {
    this.layers = this.layers.map((layer) =>
      layer.entry.id === layerId ? { ...layer, visible } : layer,
    );
  }

  /** 選択中の地物を最寄り道路ノードへ接続し、出発地として設定する */
  setRouteStartFromHit(hit: MapFeatureHit): void {
    this.assignRouteEndpointFromHit(hit, "start");
  }

  /** 選択中の地物を最寄り道路ノードへ接続し、目的地として設定する */
  setRouteGoalFromHit(hit: MapFeatureHit): void {
    this.assignRouteEndpointFromHit(hit, "goal");
  }

  /** 出発地・目的地の選択変更に合わせて経路探索結果を再計算またはクリアする */
  syncRouteEndpoints(): void {
    const start = this.routeStartId.trim();
    const goal = this.routeGoalId.trim();
    if (!start || !goal) {
      this.routePlan = null;
      this.errorMessage = "";
      return;
    }
    if (start === goal) {
      this.routePlan = null;
      this.errorMessage = "出発地と目的地には別の地点を指定してください";
      return;
    }
    this.findRoute(start, goal);
  }

  /** 移動手段を切り替え、両端点が指定済みであれば即座に再探索する */
  changeTravelMode(mode: TravelMode): void {
    this.travelMode = mode;
    if (
      this.routeStartId &&
      this.routeGoalId &&
      this.routeStartId !== this.routeGoalId
    ) {
      this.findRoute(this.routeStartId, this.routeGoalId, mode);
    }
  }

  /**
   * 道路・公共交通ネットワーク上で 2 点間の経路を探索する
   *
   * @param startId 出発地ノード ID または `CURRENT_POSITION_ENDPOINT_ID`
   * @param goalId 目的地ノード ID または `CURRENT_POSITION_ENDPOINT_ID`
   * @param modeOverride 移動手段の上書き指定（省略時は `this.travelMode`）
   */
  findRoute(startId: string, goalId: string, modeOverride?: TravelMode): void {
    this.errorMessage = "";
    this.noticeMessage = "";
    if (!startId || !goalId) {
      this.routePlan = null;
      return;
    }
    if (startId === goalId) {
      this.routePlan = null;
      this.errorMessage = "出発地と目的地には別の地点を指定してください";
      return;
    }

    const startResolved = this.resolveRouteTarget(startId);
    const goalResolved = this.resolveRouteTarget(goalId);
    if (!startResolved || !goalResolved) {
      this.routePlan = null;
      this.errorMessage =
        "現在地が未取得のため、現在地を使った経路検索ができません";
      return;
    }

    const mode = modeOverride ?? this.travelMode;
    const transitLayers = extractTransitLayers(this.layers);
    const transform = this.coordinateTransform;
    const plan = solveLocalRoute(
      this.roadGraph,
      startResolved.target,
      goalResolved.target,
      {
        mode,
        startSnapMode: startResolved.snapMode,
        goalSnapMode: goalResolved.snapMode,
        startYawDeg:
          startId === CURRENT_POSITION_ENDPOINT_ID
            ? this.positionSnapshot?.yawDeg
            : undefined,
        transitLayers,
        coordinateTransform: transform,
      },
    );

    if (!plan) {
      this.routePlan = null;
      this.errorMessage = `指定された 2 点間の${TRAVEL_MODE_LABELS[mode]}経路が見つかりませんでした`;
      return;
    }
    this.routePlan = plan;
  }

  /** 探索結果をクリアする */
  clearRoute(): void {
    this.routePlan = null;
  }

  /** 案内ステップ位置へ地図中心を移動する */
  focusStep(step: RouteGuidanceStep): void {
    this.followPosition = false;
    this.center = poseToGeoCenter(
      {
        x: step.point.x,
        y: step.point.y,
        z: step.point.z,
        rx: 0,
        ry: 0,
        rz: 0,
      },
      this.coordinateTransform,
    );
  }

  private ensurePositionTracker(transform: WorldCoordinateTransform): void {
    const nextKey = buildTransformKey(transform);
    if (nextKey === this.trackerTransformKey) return;
    this.trackerTransformKey = nextKey;
    this.positionTracker = new PositionTracker({
      coordinateTransform: transform,
    });
    this.lastTrackedPoseKey = "";
    this.searchReferenceWorld = null;
  }

  private resolveRouteTarget(id: string): {
    target: string | WorldPoint;
    snapMode: "2d-surface" | "3d-strict";
  } | null {
    if (id === CURRENT_POSITION_ENDPOINT_ID) {
      const snap = this.positionSnapshot;
      if (!snap) return null;
      return {
        target: { x: snap.x, y: snap.y, z: snap.z },
        snapMode: "3d-strict",
      };
    }
    const ep = this.routeEndpoints.find((item) => item.id === id);
    if (ep?.point) {
      return {
        target: { x: ep.point.x, y: ep.point.y, z: ep.point.z },
        snapMode: ep.is2D === false ? "3d-strict" : "2d-surface",
      };
    }
    if (ep?.nodeId) {
      return { target: ep.nodeId, snapMode: "2d-surface" };
    }
    return { target: id, snapMode: "2d-surface" };
  }

  private assignRouteEndpointFromHit(
    hit: MapFeatureHit,
    target: "start" | "goal",
  ): void {
    const resolved = resolveRouteEndpointFromHit(hit, {
      layers: this.layers,
      roadGraph: this.roadGraph,
      coordinateTransform: this.coordinateTransform,
      existingEndpoints: this.routeEndpoints,
    });
    if (!resolved) {
      this.noticeMessage = "";
      this.errorMessage =
        "この地点の近くに接続できる道路が見つかりませんでした";
      return;
    }

    this.errorMessage = "";
    if (resolved.added) {
      this.routeEndpoints = resolved.nextEndpoints;
    }

    if (target === "start") {
      this.routeStartId = resolved.endpoint.id;
    } else {
      this.routeGoalId = resolved.endpoint.id;
    }

    if (this.routeStartId && this.routeGoalId) {
      this.findRoute(this.routeStartId, this.routeGoalId);
      return;
    }

    this.noticeMessage = `「${resolved.endpoint.label}」を${target === "start" ? "出発地" : "目的地"}に指定しました`;
  }
}
