<!-- `@ankred/toolkit-machirun` + `aquarim` 統合地図タブ画面（TectLayout + TectStage 構成） -->
<script lang="ts">
  import {
    formatDistanceM,
    formatDurationSec,
    resolveCategorySpec,
  } from "@ankred/toolkit-machirun";
  import type {
    RouteGuidanceManeuver,
    TravelMode,
  } from "@ankred/toolkit-machirun";
  import { MapCanvas } from "@ankred/toolkit-machirun/svelte";
  import type { SegmentedItem, SelectOption, TectStageMode } from "aquarim";
  import {
    Accordion,
    Badge,
    Button,
    Callout,
    Card,
    Checkbox,
    Chip,
    Icon,
    SegmentedButton,
    Select,
    TectLayout,
    TectStage,
    TextInput,
    Toolbar,
  } from "aquarim/svelte";
  import {
    compassLabelFromYaw,
    CURRENT_POSITION_ENDPOINT_ID,
    formatDistanceLabel,
    formatSpeedLabel,
    getSearchResultName,
  } from "../core/mapData.ts";
  import { IS_TAURI } from "../core/platform.ts";
  import type { Pose } from "../core/types.ts";
  import type { MapState } from "../states/mapState.svelte.ts";

  const TRAVEL_MODE_ITEMS: readonly SegmentedItem<TravelMode>[] = [
    { value: "driving", label: "自動車", icon: "directions_car" },
    { value: "transit", label: "交通機関", icon: "directions_bus" },
    { value: "walking", label: "徒歩", icon: "directions_walk" },
  ];

  const MANEUVER_ICONS: Record<RouteGuidanceManeuver, string> = {
    depart: "trip_origin",
    straight: "straight",
    "slight-right": "turn_slight_right",
    right: "turn_right",
    "sharp-right": "turn_sharp_right",
    uturn: "u_turn_right",
    "sharp-left": "turn_sharp_left",
    left: "turn_left",
    "slight-left": "turn_slight_left",
    "board-transit": "directions_bus",
    "alight-transit": "hail",
    "transfer-transit": "transfer_within_a_station",
    arrive: "flag",
  };

  const RESERVED_FEATURE_KEYS = new Set([
    "name",
    "description",
    "category",
    "color",
    "strokeWidth",
    "icon",
    "tags",
    "id",
    "fid",
    "layerId",
    "oneWay",
    "widthM",
    "featureKind",
    "targetCategory",
  ]);

  const FEATURE_PROP_LABELS: Record<string, string> = {
    targetFeatureName: "対象施設",
    sampleCount: "観測数",
    confidence: "信頼度",
  };

  let {
    id,
    mapState,
    latestPose = null,
    isOscListening = false,
    surveyMode = false,
    errorMessage = "",
    ontogglesurveymode,
    onclearerror,
  }: {
    id?: string;
    mapState: MapState;
    latestPose: Pose | null;
    isOscListening: boolean;
    surveyMode: boolean;
    errorMessage?: string;
    ontogglesurveymode: (enabled: boolean) => void;
    onclearerror?: () => void;
  } = $props();

  let workspaceEl = $state<HTMLDivElement | null>(null);
  let searchHostEl = $state<HTMLDivElement | null>(null);
  let tectMode = $state<TectStageMode>("full-inline");

  const activePosition = $derived(mapState.positionSnapshot);
  const headingDeg = $derived(activePosition?.yawDeg ?? null);
  const headingLabel = $derived(
    headingDeg !== null ? compassLabelFromYaw(headingDeg) : "--",
  );
  const speedLabel = $derived(formatSpeedLabel(activePosition?.speedMps));

  const categoryItems = $derived(
    mapState.availableCategories.map((cat) => ({
      ...cat,
      selected: mapState.selectedCategories.includes(cat.category),
    })),
  );

  const searchResultRows = $derived(
    mapState.searchResults.map((item, idx) => ({
      item,
      key: `${item.layerId}-${item.feature.id ?? ""}-${idx}`,
      name: getSearchResultName(item),
      distText: formatDistanceLabel(item.distanceM),
    })),
  );

  const selectedHit = $derived(mapState.selectedHit);
  const activeRoutePlan = $derived(mapState.routePlan);
  const selectedFeatureTitle = $derived.by(() => {
    if (!selectedHit) return "";
    const rawName = selectedHit.feature.properties.name;
    if (typeof rawName === "string" && rawName.trim().length > 0) {
      return rawName.trim();
    }
    return String(
      selectedHit.feature.id ??
        selectedHit.feature.properties.id ??
        "名称未設定の地物",
    );
  });
  const selectedFeatureSpec = $derived(
    resolveCategorySpec(selectedHit?.feature.properties.category),
  );
  const selectedFeatureEntries = $derived.by(() => {
    if (!selectedHit) {
      return [] as Array<{ key: string; label: string; value: string }>;
    }
    return Object.entries(selectedHit.feature.properties)
      .filter(
        ([key, value]) =>
          !RESERVED_FEATURE_KEYS.has(key) &&
          value !== undefined &&
          value !== null &&
          value !== "",
      )
      .map(([key, value]) => ({
        key,
        label: FEATURE_PROP_LABELS[key] ?? key,
        value: formatFeaturePropValue(key, value),
      }));
  });

  const routeEndpointOptions = $derived.by<readonly SelectOption<string>[]>(
    () => {
      const list: SelectOption<string>[] = [];
      if (mapState.hasCurrentPosition) {
        list.push({
          value: CURRENT_POSITION_ENDPOINT_ID,
          label: "現在地",
          icon: "my_location",
        });
      }
      for (const ep of mapState.routeEndpoints) {
        const spec = resolveCategorySpec(ep.category);
        list.push({
          value: ep.id,
          label: ep.label,
          description: spec.label,
          icon: spec.icon,
        });
      }
      return list;
    },
  );

  const canFindRoute = $derived(
    mapState.routeStartId.trim().length > 0 &&
      mapState.routeGoalId.trim().length > 0 &&
      mapState.routeStartId !== mapState.routeGoalId,
  );

  const filteredLayers = $derived.by(() => {
    const q = mapState.layerSearchQuery.trim().toLowerCase();
    if (!q) return mapState.layers;
    return mapState.layers.filter((layer) =>
      layer.entry.name.toLowerCase().includes(q),
    );
  });

  function formatFeaturePropValue(key: string, value: unknown): string {
    if (
      key === "confidence" &&
      typeof value === "number" &&
      Number.isFinite(value) &&
      value >= 0 &&
      value <= 1
    ) {
      return `${Math.round(value * 100)}%`;
    }
    if (typeof value === "string") return value;
    if (
      typeof value === "number" ||
      typeof value === "boolean" ||
      typeof value === "bigint"
    ) {
      return String(value);
    }
    return JSON.stringify(value) ?? "";
  }

  function resolveTravelModeIcon(mode: TravelMode): string {
    if (mode === "transit") return "directions_bus";
    if (mode === "walking") return "directions_walk";
    return "directions_car";
  }

  function isTravelMode(value: string): value is TravelMode {
    return value === "driving" || value === "transit" || value === "walking";
  }

  function handleTravelModeChange(nextValue: string): void {
    if (isTravelMode(nextValue)) {
      mapState.changeTravelMode(nextValue);
    }
  }

  function isEndDrawerOpen(): boolean {
    return (
      workspaceEl
        ?.querySelector(".aq-tect-pane.is-end")
        ?.matches(":popover-open") === true
    );
  }

  function setEndDrawerOpen(wantOpen: boolean): void {
    if (tectMode === "full-inline") return;
    if (isEndDrawerOpen() === wantOpen) return;
    workspaceEl
      ?.querySelector<HTMLButtonElement>(".aq-tect-dock-bar button")
      ?.click();
  }

  /**
   * 地図タブ内の検索入力欄へフォーカスを移動する（`/` ショートカット連携用）
   *
   * @returns 検索欄が存在しフォーカスを移動できた場合は `true`
   */
  export function focusSearch(): boolean {
    if (tectMode !== "full-inline" && !isEndDrawerOpen()) {
      setEndDrawerOpen(true);
      requestAnimationFrame(() => {
        const input = searchHostEl?.querySelector("input");
        if (input instanceof HTMLInputElement) {
          input.focus();
          input.select();
        }
      });
      return true;
    }
    const input = searchHostEl?.querySelector("input");
    if (!(input instanceof HTMLInputElement)) return false;
    input.focus();
    input.select();
    return true;
  }
</script>

<div bind:this={workspaceEl} {id} class="map-workspace">
  <TectLayout
    mainAs="main"
    mainMin={380}
    endMin={300}
    endWidth={340}
    endLabel="検索・経路・レイヤー"
    endIcon="search"
    onModeChange={(mode) => {
      tectMode = mode;
    }}
  >
    <TectStage ariaLabel="インタラクティブ地図ステージ">
      {#snippet stage()}
        <MapCanvas
          layers={mapState.layers}
          background={mapState.background}
          basemaps={mapState.basemaps}
          bind:activeBasemapId={
            () => mapState.activeBasemapId,
            (v) => {
              mapState.activeBasemapId = v;
            }
          }
          onBasemapChange={(nextId) => mapState.setActiveBasemap(nextId)}
          showBasemapSwitcher={false}
          showNavigationControls={false}
          maxBounds={mapState.maxBounds}
          coordinateTransform={mapState.coordinateTransform}
          bind:center={
            () => mapState.center,
            (v) => {
              mapState.center = v;
            }
          }
          bind:zoom={
            () => mapState.zoom,
            (v) => {
              mapState.zoom = v;
            }
          }
          bind:bearingDeg={
            () => mapState.bearingDeg,
            (v) => {
              mapState.bearingDeg = v;
            }
          }
          bind:orientationMode={
            () => mapState.orientationMode,
            (v) => {
              mapState.orientationMode = v;
            }
          }
          bind:followPosition={
            () => mapState.followPosition,
            (v) => {
              mapState.followPosition = v;
            }
          }
          selectedFeature={mapState.selectedHit?.feature ?? null}
          highlightedFeatures={mapState.highlightedFeatures}
          allowHiddenPoiSelect={true}
          routePlan={mapState.routePlan}
          position={activePosition}
          onSelectFeature={(hit) => {
            mapState.selectedHit = hit;
          }}
        />
      {/snippet}

      {#snippet hudTopStart()}
        <div class="aq-stack aq-gap-2 hud-status-stack">
          <div class="hud-pill aq-cluster">
            {#if IS_TAURI}
              {#if activePosition}
                <Badge value="現在地を表示中" tone="primary" />
                {#if headingDeg !== null}
                  <span class="mono-data hud-meta-text">
                    {headingLabel} ({headingDeg.toFixed(
                      0,
                    )}°){activePosition.headingCalibrated ? "・補正済" : ""}
                  </span>
                {/if}
                <span class="mono-data hud-meta-text">{speedLabel}</span>
              {:else if isOscListening}
                <Badge value="VRChat 連携待機中" tone="secondary" />
              {:else}
                <Badge value="VRChat 連携停止中" tone="neutral" />
              {/if}
            {:else}
              <Badge value="インタラクティブ地図" tone="neutral" />
            {/if}

            {#if mapState.lastLoadedAt}
              <span class="mono-data aq-muted hud-meta-text">
                更新 {mapState.lastLoadedAt}
              </span>
            {/if}
          </div>

          {#if errorMessage}
            <div class="hud-alert is-error">
              <span>{errorMessage}</span>
              {#if onclearerror}
                <Button
                  icon="close"
                  size="sm"
                  ariaLabel="エラーを閉じる"
                  onClick={onclearerror}
                />
              {/if}
            </div>
          {:else if mapState.errorMessage}
            <div class="hud-alert is-error">
              <span>{mapState.errorMessage}</span>
            </div>
          {:else if mapState.noticeMessage}
            <div class="hud-alert">
              <span>{mapState.noticeMessage}</span>
            </div>
          {/if}
        </div>
      {/snippet}

      {#snippet hudTopEnd()}
        <div class="hud-pill">
          <Toolbar ariaLabel="地図操作コントロール">
            <Button
              variant="tonal"
              size="sm"
              icon="refresh"
              loading={mapState.isLoading}
              disabled={mapState.isLoading}
              onClick={() => void mapState.loadCloudMap({ bustCache: true })}
            >
              {mapState.isLoading ? "読込中" : "地図更新"}
            </Button>

            {#if IS_TAURI}
              <Button
                variant={surveyMode ? "filled" : "outlined"}
                size="sm"
                icon={surveyMode ? "sensors" : "sensors_off"}
                pressed={surveyMode}
                onClick={() => ontogglesurveymode(!surveyMode)}
              >
                {surveyMode ? "調査中 ON" : "調査中 OFF"}
              </Button>

              <Button
                variant={mapState.orientationMode === "heading-up"
                  ? "filled"
                  : "outlined"}
                size="sm"
                icon="explore"
                pressed={mapState.orientationMode === "heading-up"}
                ariaLabel={mapState.orientationMode === "heading-up"
                  ? "北上向きへ切り替え"
                  : "進行方向上向きへ切り替え"}
                onClick={() => mapState.toggleOrientationMode()}
              />

              <Button
                variant={mapState.followPosition ? "filled" : "outlined"}
                size="sm"
                icon="my_location"
                pressed={mapState.followPosition}
                disabled={!activePosition && !latestPose}
                ariaLabel="現在地へ移動して追従"
                onClick={() => mapState.centerOnPose(latestPose)}
              />
            {/if}
          </Toolbar>
        </div>
      {/snippet}

      {#snippet hudBottomStart()}
        <div class="aq-stack aq-gap-2">
          {#if mapState.basemaps.length > 1}
            <div class="hud-pill">
              <Toolbar ariaLabel="背景地図切り替え">
                {#each mapState.basemaps as entry (entry.id)}
                  <Button
                    variant={entry.id === mapState.activeBasemapId
                      ? "filled"
                      : "text"}
                    size="sm"
                    pressed={entry.id === mapState.activeBasemapId}
                    title={entry.attribution ?? entry.label}
                    onClick={() => mapState.setActiveBasemap(entry.id)}
                  >
                    {entry.label}
                  </Button>
                {/each}
              </Toolbar>
            </div>
          {/if}

          {#if tectMode !== "full-inline" && selectedHit}
            <div
              class="hud-pill aq-stack aq-gap-2 hud-selected-card"
              role="region"
              aria-label="選択中の地点"
            >
              <div class="hud-selected-head">
                <div class="aq-cluster hud-selected-title-wrap">
                  <Icon name={selectedFeatureSpec.icon} size="1.05rem" />
                  <strong class="aq-truncate hud-selected-title">
                    {selectedFeatureTitle}
                  </strong>
                  <Badge value={selectedFeatureSpec.label} tone="secondary" />
                </div>
                <Button
                  icon="close"
                  size="sm"
                  ariaLabel="詳細を閉じる"
                  onClick={() => {
                    mapState.selectedHit = null;
                  }}
                />
              </div>
              <div class="aq-cluster">
                <Button
                  variant="outlined"
                  size="sm"
                  icon="trip_origin"
                  onClick={() => mapState.setRouteStartFromHit(selectedHit)}
                >
                  出発地
                </Button>
                <Button
                  variant="filled"
                  size="sm"
                  icon="flag"
                  onClick={() => mapState.setRouteGoalFromHit(selectedHit)}
                >
                  目的地
                </Button>
                <Button
                  variant="tonal"
                  size="sm"
                  icon="info"
                  onClick={() => setEndDrawerOpen(true)}
                >
                  詳細
                </Button>
              </div>
            </div>
          {/if}

          {#if mapState.isLoading && mapState.layers.length === 0}
            <div class="hud-pill hud-meta-text">地図を読み込み中...</div>
          {:else if !mapState.isLoading && mapState.layers.length === 0 && !activePosition}
            <div class="hud-pill hud-meta-text">
              地図データを表示できません。「地図更新」をお試しください。
            </div>
          {/if}
        </div>
      {/snippet}
    </TectStage>

    {#snippet end()}
      <aside
        class="aq-stack aq-gap-3 map-side-scroll"
        aria-label="検索・経路・レイヤー操作"
      >
        <Card title="施設・停留所検索" icon="search">
          <div class="aq-stack aq-gap-3">
            <div bind:this={searchHostEl}>
              <TextInput
                type="search"
                bind:value={mapState.searchQuery}
                ariaLabel="スポット・停留所・路線を検索"
                placeholder="スポット・停留所・路線を検索 (/)"
                onClear={() => mapState.clearSearch()}
              />
            </div>

            {#if categoryItems.length > 0}
              <div
                class="aq-cluster"
                role="group"
                aria-label="カテゴリ絞り込み"
              >
                {#each categoryItems as cat (cat.category)}
                  <Chip
                    label={cat.spec.label}
                    icon={cat.spec.icon}
                    selected={cat.selected}
                    onClick={() => mapState.toggleCategory(cat.category)}
                  />
                {/each}
              </div>
            {/if}

            {#if mapState.hasActiveSearch}
              <div class="aq-cluster search-summary-row">
                <span class="aq-muted mono-data search-count">
                  検索結果: {searchResultRows.length} 件
                </span>
                <Button
                  variant="text"
                  size="sm"
                  icon="clear"
                  onClick={() => mapState.clearSearch()}
                >
                  クリア
                </Button>
              </div>

              {#if searchResultRows.length === 0}
                <p class="aq-muted empty-note">
                  条件に一致する地点が見つかりませんでした。
                </p>
              {:else}
                <ul class="result-list">
                  {#each searchResultRows as row (row.key)}
                    <li>
                      <button
                        type="button"
                        class="result-btn"
                        onclick={() => {
                          mapState.selectSearchResult(row.item);
                          setEndDrawerOpen(false);
                        }}
                      >
                        <Icon name="place" size="1.1rem" />
                        <span class="result-text">
                          <span class="aq-truncate result-name">{row.name}</span
                          >
                          <span class="aq-muted aq-truncate result-layer">
                            {row.item.layerName}
                          </span>
                        </span>
                        {#if row.distText}
                          <span class="aq-muted mono-data result-dist">
                            {row.distText}
                          </span>
                        {/if}
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
            {/if}
          </div>
        </Card>

        {#if selectedHit}
          <Card
            variant="filled"
            title={selectedFeatureTitle}
            icon={selectedFeatureSpec.icon}
          >
            {#snippet headerActions()}
              <Button
                icon="close"
                size="sm"
                ariaLabel="詳細を閉じる"
                onClick={() => {
                  mapState.selectedHit = null;
                }}
              />
            {/snippet}

            <div class="aq-stack aq-gap-3">
              <div class="aq-cluster">
                <Badge value={selectedFeatureSpec.label} tone="secondary" />
                {#if Array.isArray(selectedHit.feature.properties.tags)}
                  {#each selectedHit.feature.properties.tags as tag (tag)}
                    <Chip label={String(tag)} />
                  {/each}
                {/if}
              </div>

              {#if typeof selectedHit.feature.properties.description === "string" && selectedHit.feature.properties.description.trim()}
                <p class="feature-desc">
                  {selectedHit.feature.properties.description}
                </p>
              {/if}

              {#if selectedFeatureEntries.length > 0}
                <dl class="feature-props">
                  {#each selectedFeatureEntries as row (row.key)}
                    <div class="feature-prop-row">
                      <dt class="aq-muted">{row.label}</dt>
                      <dd>{row.value}</dd>
                    </div>
                  {/each}
                </dl>
              {/if}

              <div class="aq-cluster">
                <Button
                  variant="outlined"
                  size="sm"
                  icon="trip_origin"
                  onClick={() => mapState.setRouteStartFromHit(selectedHit)}
                >
                  出発地に指定
                </Button>
                <Button
                  variant="filled"
                  size="sm"
                  icon="flag"
                  onClick={() => mapState.setRouteGoalFromHit(selectedHit)}
                >
                  目的地に指定
                </Button>
              </div>
            </div>
          </Card>
        {/if}

        <Card title="経路探索" icon="route">
          <div class="aq-stack aq-gap-3">
            <SegmentedButton
              value={mapState.travelMode}
              options={TRAVEL_MODE_ITEMS}
              ariaLabel="移動手段"
              size="sm"
              onChange={handleTravelModeChange}
            />

            <Select
              bind:value={mapState.routeStartId}
              options={routeEndpointOptions}
              searchable={routeEndpointOptions.length > 8}
              searchPlaceholder="出発地を絞り込み..."
              placeholder="出発地を選択"
              label="出発地"
              full
              onChange={() => mapState.syncRouteEndpoints()}
            />

            <Select
              bind:value={mapState.routeGoalId}
              options={routeEndpointOptions}
              searchable={routeEndpointOptions.length > 8}
              searchPlaceholder="目的地を絞り込み..."
              placeholder="目的地を選択"
              label="目的地"
              full
              onChange={() => mapState.syncRouteEndpoints()}
            />

            <div class="aq-cluster">
              <Button
                variant="filled"
                size="sm"
                icon="directions"
                disabled={!canFindRoute}
                onClick={() =>
                  mapState.findRoute(
                    mapState.routeStartId,
                    mapState.routeGoalId,
                  )}
              >
                経路を検索
              </Button>
              {#if mapState.routePlan}
                <Button
                  variant="outlined"
                  size="sm"
                  icon="clear"
                  onClick={() => mapState.clearRoute()}
                >
                  クリア
                </Button>
              {/if}
            </div>

            {#if activeRoutePlan}
              <div class="aq-cluster">
                <Badge
                  value={formatDistanceM(activeRoutePlan.totalDistanceM)}
                  tone="primary"
                />
                {#if activeRoutePlan.estimatedDurationSec !== undefined}
                  <Badge
                    value={formatDurationSec(
                      activeRoutePlan.estimatedDurationSec,
                    )}
                    tone="secondary"
                  />
                {/if}
              </div>

              {#if activeRoutePlan.legs && activeRoutePlan.legs.length > 1}
                <div class="aq-cluster">
                  {#each activeRoutePlan.legs as leg, idx (idx)}
                    <Chip
                      icon={resolveTravelModeIcon(leg.mode)}
                      label={leg.mode === "transit"
                        ? (leg.lineName ?? "路線")
                        : formatDistanceM(leg.distanceM)}
                    />
                  {/each}
                </div>
              {/if}

              {#if activeRoutePlan.steps.length > 0}
                <ul class="step-list">
                  {#each activeRoutePlan.steps as step (step.index)}
                    <li>
                      <button
                        type="button"
                        class="step-btn"
                        onclick={() => {
                          mapState.focusStep(step);
                          setEndDrawerOpen(false);
                        }}
                      >
                        <Icon
                          name={MANEUVER_ICONS[step.maneuver]}
                          size="1.1rem"
                        />
                        <span class="step-body">
                          {#if step.transitLineName}
                            <Badge
                              value={step.transitLineName}
                              tone="tertiary"
                            />
                          {/if}
                          <span>{step.instruction}</span>
                        </span>
                      </button>
                    </li>
                  {/each}
                </ul>
              {/if}
            {:else if routeEndpointOptions.length === 0}
              <Callout tone="info">
                地図上の施設をクリックして「出発地に指定」「目的地に指定」を選ぶと経路を検索できます。
              </Callout>
            {/if}
          </div>
        </Card>

        {#if mapState.layers.length > 0}
          <Accordion
            title={`詳細レイヤー表示 (${mapState.layers.length})`}
            icon="layers"
          >
            <div class="aq-stack aq-gap-2">
              {#if mapState.layers.length > 5}
                <TextInput
                  type="search"
                  bind:value={mapState.layerSearchQuery}
                  ariaLabel="レイヤー名で絞り込み"
                  placeholder="レイヤー名で絞り込み..."
                />
              {/if}

              <div class="layer-list">
                {#each filteredLayers as layer (layer.entry.id)}
                  <div class="layer-row">
                    <Checkbox
                      checked={layer.visible}
                      label={layer.entry.name}
                      onChange={(checked) =>
                        mapState.toggleLayer(layer.entry.id, checked)}
                    />
                    <Badge
                      value={layer.collection.features.length}
                      tone="neutral"
                    />
                  </div>
                {/each}
              </div>
            </div>
          </Accordion>
        {/if}
      </aside>
    {/snippet}
  </TectLayout>
</div>

<style>
  .empty-note {
    margin: 0;
    font-size: 0.82rem;
  }

  .feature-desc {
    margin: 0;
    font-size: 0.84rem;
    line-height: 1.5;
  }

  .feature-prop-row {
    display: flex;
    justify-content: space-between;
    gap: var(--aq-space-2);
    padding-block: 0.2rem;
    font-size: 0.8rem;
    border-block-end: 1px solid var(--outline-variant);
  }

  .feature-prop-row dd {
    margin: 0;
    font-weight: 500;
    text-align: end;
  }

  .feature-props {
    margin: 0;
  }

  .hud-alert {
    display: inline-flex;
    align-items: center;
    gap: var(--aq-space-2);
    max-inline-size: min(26rem, 100%);
    padding: 0.35rem 0.7rem;
    font-size: 0.8rem;
    background-color: color-mix(
      in srgb,
      var(--surface-container) 92%,
      transparent
    );
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-md);
    box-shadow: var(--aq-shadow-1);
    backdrop-filter: blur(8px);
  }

  .hud-alert.is-error {
    color: var(--on-error-container);
    background-color: var(--error-container);
    border-color: var(--error);
  }

  .hud-meta-text {
    font-size: 0.78rem;
  }

  .hud-pill {
    align-items: center;
    padding: 0.3rem 0.55rem;
    background-color: color-mix(
      in srgb,
      var(--surface-container) 90%,
      transparent
    );
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-md);
    box-shadow: var(--aq-shadow-1);
    backdrop-filter: blur(8px);
  }

  .hud-status-stack {
    align-items: flex-start;
  }

  .hud-selected-card {
    align-items: stretch;
    max-inline-size: min(24rem, 100%);
    padding: 0.5rem 0.65rem;
  }

  .hud-selected-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--aq-space-2);
    min-inline-size: 0;
  }

  .hud-selected-title {
    font-size: 0.86rem;
  }

  .hud-selected-title-wrap {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .layer-list {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    max-block-size: 16rem;
    overflow: auto;
  }

  .layer-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--aq-space-2);
  }

  .map-side-scroll {
    block-size: 100%;
    padding: var(--aq-space-3);
    overflow-y: auto;
  }

  .map-workspace {
    inline-size: 100%;
    block-size: 100%;
    min-block-size: 0;
  }

  .result-btn {
    display: flex;
    align-items: center;
    gap: var(--aq-space-2);
    inline-size: 100%;
    padding: 0.45rem 0.6rem;
    font: inherit;
    text-align: start;
    color: var(--on-surface);
    background: transparent;
    border: 0;
    border-block-end: 1px solid var(--outline-variant);
    cursor: pointer;
  }

  .result-btn:hover {
    background-color: var(--surface-container-high);
  }

  .result-dist {
    flex-shrink: 0;
    font-size: 0.76rem;
  }

  .result-layer {
    font-size: 0.75rem;
  }

  .result-list {
    max-block-size: 14rem;
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-sm);
  }

  .result-name {
    font-size: 0.84rem;
    font-weight: 600;
  }

  .result-text {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-inline-size: 0;
  }

  .search-count {
    font-size: 0.78rem;
  }

  .search-summary-row {
    justify-content: space-between;
    align-items: center;
  }

  .step-body {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.35rem;
    min-inline-size: 0;
    font-size: 0.82rem;
  }

  .step-btn {
    display: flex;
    align-items: center;
    gap: var(--aq-space-2);
    inline-size: 100%;
    padding: 0.45rem 0.6rem;
    font: inherit;
    text-align: start;
    color: var(--on-surface);
    background: transparent;
    border: 0;
    border-block-end: 1px solid var(--outline-variant);
    cursor: pointer;
  }

  .step-btn:hover {
    background-color: var(--surface-container-high);
  }

  .step-list {
    max-block-size: 14rem;
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-sm);
  }
</style>
