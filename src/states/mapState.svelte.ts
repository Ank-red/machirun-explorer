/**
 * `@ankred/toolkit-machirun` 統合地図タブの状態管理クラス。
 */
import type {
  GeoPoint,
  MapBackgroundConfig,
  MapFeatureHit,
  MapLayerCategory,
  MapLayerSource,
  PositionSample,
  RoadGraph,
  RouteEndpointOption,
  RouteGuidanceStep,
  RoutePlan,
  WorldCoordinateTransform,
} from "@ankred/toolkit-machirun";
import {
  boundsCenter,
  buildLocalRoadNetwork,
  DEFAULT_MAP_CENTER,
  DEFAULT_WORLD_TRANSFORM,
  parseLocalGeoJsonLayer,
  poseToGeoCenter,
  poseToPositionSample,
  solveLocalRoute,
} from "../core/mapData.ts";
import type { Pose } from "../core/types.ts";

/**
 * 地図レイヤー・背景設定・ローカル GeoJSON 読込・経路探索・OSC 現在地追従を担う状態クラス
 */
export class MapState {
  /** 読み込み済みの地図レイヤー一覧 */
  layers = $state<MapLayerSource[]>([]);

  /** 背景レイヤー設定 */
  background = $state<MapBackgroundConfig>({ kind: "none" });

  /** レイヤー検索クエリ */
  searchQuery = $state<string>("");

  /** 現在の地図中心地理座標 */
  center = $state<GeoPoint>({ ...DEFAULT_MAP_CENTER });

  /** 現在のズームレベル */
  zoom = $state<number>(15);

  /** ワールド座標⇔地理座標変換パラメータ */
  coordinateTransform = $state<WorldCoordinateTransform>({
    ...DEFAULT_WORLD_TRANSFORM,
  });

  /** 選択中の地物ヒット情報 */
  selectedHit = $state<MapFeatureHit | null>(null);

  /** 経路探索用の出発ノード ID */
  routeStartId = $state<string>("");

  /** 経路探索用の目的ノード ID */
  routeGoalId = $state<string>("");

  /** 探索済み経路計画 */
  routePlan = $state<RoutePlan | null>(null);

  /** 構築済み道路グラフ */
  roadGraph = $state<RoadGraph>({ schemaVersion: 1, nodes: [], edges: [] });

  /** 経路探索の候補端点一覧 */
  routeEndpoints = $state<RouteEndpointOption[]>([]);

  /** OSC 現在地を受信した際に地図中心を追従するかどうか */
  followOscPosition = $state<boolean>(false);

  /** 地図読み込み・解析時のエラーメッセージ */
  errorMessage = $state<string>("");

  /** 読み込み直後の案内メッセージ */
  noticeMessage = $state<string>("");

  /** 最新の OSC 座標を変換した位置サンプル */
  toPositionSample(pose: Pose | null): PositionSample | null {
    return poseToPositionSample(pose);
  }

  /** OSC 追従が有効な場合に現在地へ中心を寄せる */
  syncOscCenter(pose: Pose | null): void {
    if (!this.followOscPosition || !pose) return;
    this.center = poseToGeoCenter(
      pose,
      $state.snapshot(this.coordinateTransform),
    );
  }

  /** 現在地へ地図中心を即座に移動する */
  centerOnPose(pose: Pose | null): void {
    if (!pose) return;
    this.center = poseToGeoCenter(
      pose,
      $state.snapshot(this.coordinateTransform),
    );
    this.noticeMessage = "現在地へ移動しました";
  }

  /** ローカルの GeoJSON ファイル群を読み込みレイヤーへ追加する */
  async loadLocalGeoJsonFiles(
    fileList: FileList | null,
    defaultCategory: MapLayerCategory = "custom",
  ): Promise<void> {
    if (!fileList || fileList.length === 0) return;
    this.errorMessage = "";
    this.noticeMessage = "";

    const added: MapLayerSource[] = [];
    let focusCenter: GeoPoint | null = null;

    for (const file of Array.from(fileList)) {
      try {
        const text = await file.text();
        const parsed = parseLocalGeoJsonLayer(file.name, text, defaultCategory);
        added.push(parsed.layer);
        if (!focusCenter && parsed.bounds) {
          focusCenter = boundsCenter(parsed.bounds);
        }
      } catch (err) {
        this.errorMessage = `${file.name} の読み込みに失敗しました: ${err instanceof Error ? err.message : String(err)}`;
      }
    }

    if (added.length > 0) {
      this.layers = [...this.layers, ...added];
      this.rebuildRoadNetwork();
      if (focusCenter) {
        this.center = focusCenter;
      }
      this.noticeMessage = `${added.length} 件のレイヤーを読み込みました`;
    }
  }

  /** レイヤー表示状態を切り替える */
  toggleLayer(layerId: string, visible: boolean): void {
    this.layers = this.layers.map((layer) =>
      layer.entry.id === layerId ? { ...layer, visible } : layer,
    );
    this.rebuildRoadNetwork();
  }

  /** 読み込み済みレイヤーをすべてクリアする */
  clearLayers(): void {
    this.layers = [];
    this.selectedHit = null;
    this.routePlan = null;
    this.routeStartId = "";
    this.routeGoalId = "";
    this.roadGraph = { schemaVersion: 1, nodes: [], edges: [] };
    this.routeEndpoints = [];
    this.errorMessage = "";
    this.noticeMessage = "地図レイヤーをクリアしました";
  }

  /** 背景レイヤー設定を更新する */
  updateBackground(next: MapBackgroundConfig): void {
    this.background = next;
  }

  /** 道路グラフ上で 2 点間の経路を探索する */
  findRoute(startId: string, goalId: string): void {
    this.errorMessage = "";
    const plan = solveLocalRoute(this.roadGraph, startId, goalId);
    if (!plan) {
      this.routePlan = null;
      this.errorMessage = "指定された 2 点間の経路が見つかりませんでした";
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
    this.center = poseToGeoCenter(
      {
        x: step.point.x,
        y: step.point.y,
        z: step.point.z,
        rx: 0,
        ry: 0,
        rz: 0,
      },
      $state.snapshot(this.coordinateTransform),
    );
  }

  private rebuildRoadNetwork(): void {
    const net = buildLocalRoadNetwork(
      this.layers,
      $state.snapshot(this.coordinateTransform),
    );
    this.roadGraph = net.graph;
    this.routeEndpoints = net.endpoints;
  }
}
