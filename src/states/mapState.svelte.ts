/**
 * `@ankred/toolkit-machirun` 統合地図タブの状態管理クラス。
 */
import { fetchCloudMapBundle } from "@ankred/toolkit-machirun/cloud";
import type {
  GeoPoint,
  MapBackgroundConfig,
  MapFeatureHit,
  MapLayerSource,
  PositionSample,
  RoadGraph,
  RouteEndpointOption,
  RouteGuidanceStep,
  RoutePlan,
  WorldCoordinateTransform,
} from "@ankred/toolkit-machirun";
import {
  CLOUD_MAP_CATALOG_URL,
  DEFAULT_MAP_CENTER,
  DEFAULT_WORLD_TRANSFORM,
  poseToGeoCenter,
  poseToPositionSample,
  resolveRouteEndpointFromHit,
  solveLocalRoute,
} from "../core/mapData.ts";
import type { Pose } from "../core/types.ts";

/**
 * クラウド地図の自動読込・レイヤー表示切替・経路探索・現在地追従を担う状態クラス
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

  /** 現在地を受信した際に地図中心を追従するかどうか */
  followOscPosition = $state<boolean>(false);

  /** クラウド地図を読み込み中かどうか */
  isLoading = $state<boolean>(false);

  /** 最終読み込み完了時刻の表示用文字列（未読込時は空文字） */
  lastLoadedAt = $state<string>("");

  /** 地図読み込み・経路探索時のエラーメッセージ */
  errorMessage = $state<string>("");

  /** 読み込み完了・操作直後の案内メッセージ */
  noticeMessage = $state<string>("");

  /** 最新の VRChat 座標を変換した位置サンプル */
  toPositionSample(pose: Pose | null): PositionSample | null {
    return poseToPositionSample(pose);
  }

  /** 現在地追従が有効な場合に現在地へ中心を寄せる */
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

  /** クラウド配信中の最新地図データを一括取得して反映する */
  async loadCloudMap(): Promise<void> {
    if (this.isLoading) return;
    this.isLoading = true;
    this.errorMessage = "";
    this.noticeMessage = "";

    try {
      const bundle = await fetchCloudMapBundle({
        catalogUrl: CLOUD_MAP_CATALOG_URL,
      });
      this.layers = [...bundle.layers];
      this.coordinateTransform = { ...bundle.coordinateTransform };
      this.roadGraph = bundle.roadGraph;
      this.routeEndpoints = [...bundle.routeEndpoints];
      this.center = { ...bundle.center };
      this.zoom = bundle.zoom;
      this.background = { kind: "none" };
      this.selectedHit = null;
      this.routePlan = null;

      const validNodeIds = new Set(
        bundle.roadGraph.nodes.map((node) => node.id),
      );
      if (this.routeStartId && !validNodeIds.has(this.routeStartId)) {
        this.routeStartId = "";
      }
      if (this.routeGoalId && !validNodeIds.has(this.routeGoalId)) {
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

  /** レイヤー表示状態を切り替える（道路ネットワークとスポット候補は維持する） */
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

  /** 道路グラフ上で 2 点間の経路を探索する */
  findRoute(startId: string, goalId: string): void {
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

  private assignRouteEndpointFromHit(
    hit: MapFeatureHit,
    target: "start" | "goal",
  ): void {
    const resolved = resolveRouteEndpointFromHit(
      hit,
      $state.snapshot(this.layers),
      $state.snapshot(this.roadGraph),
      $state.snapshot(this.coordinateTransform),
      $state.snapshot(this.routeEndpoints),
    );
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
