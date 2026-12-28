<!-- `@ankred/toolkit-machirun/svelte` 統合地図タブ画面（複数背景切替・境界制限・検索・Heading-Up・経路探索） -->
<script lang="ts">
  import {
    MapCanvas,
    MapFeatureSheet,
    MapLayerPanel,
    MapRoutePanel,
  } from "@ankred/toolkit-machirun/svelte";
  import { KEYSHORTCUT_SEARCH } from "../core/keyboard.ts";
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

  let {
    mapState,
    latestPose = null,
    isOscListening = false,
    surveyMode = false,
    errorMessage = "",
    ontogglesurveymode,
    onclearerror,
  }: {
    mapState: MapState;
    latestPose: Pose | null;
    isOscListening: boolean;
    surveyMode: boolean;
    errorMessage?: string;
    ontogglesurveymode: (enabled: boolean) => void;
    onclearerror?: () => void;
  } = $props();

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

  let searchInputEl = $state<HTMLInputElement | null>(null);

  /**
   * 地図タブ内の検索入力欄へフォーカスを移動する（`/` ショートカット連携用）
   *
   * @returns 検索欄が存在しフォーカスを移動できた場合は `true`
   */
  export function focusSearch(): boolean {
    if (!searchInputEl) return false;
    searchInputEl.focus();
    searchInputEl.select();
    return true;
  }
</script>

<section class="map-container" aria-label="インタラクティブ地図">
  {#if errorMessage}
    <article class="border round padding error-container error-banner">
      <div class="row">
        <i>error</i>
        <span class="max small-text">{errorMessage}</span>
        {#if onclearerror}
          <button
            type="button"
            class="circle transparent small"
            aria-label="エラーを閉じる"
            onclick={onclearerror}
          >
            <i>close</i>
          </button>
        {/if}
      </div>
    </article>
  {/if}

  <article class="border round padding map-toolbar-card">
    <div class="row wrap toolbar-row">
      <h1 class="max no-margin section-heading">
        <i>map</i>
        <span>インタラクティブ地図</span>
      </h1>

      <button
        type="button"
        class="primary small no-margin"
        disabled={mapState.isLoading}
        onclick={() => void mapState.loadCloudMap({ bustCache: true })}
      >
        <i>{mapState.isLoading ? "sync" : "refresh"}</i>
        <span>{mapState.isLoading ? "読み込み中..." : "最新の地図に更新"}</span>
      </button>

      {#if IS_TAURI}
        <button
          type="button"
          class={surveyMode
            ? "secondary small no-margin"
            : "border small no-margin"}
          onclick={() => ontogglesurveymode(!surveyMode)}
        >
          <i>{surveyMode ? "sensors" : "sensors_off"}</i>
          <span>{surveyMode ? "調査中 ON" : "調査中 OFF"}</span>
        </button>

        <button
          type="button"
          class="border small no-margin"
          disabled={!activePosition && !latestPose}
          onclick={() => mapState.centerOnPose(latestPose)}
        >
          <i>my_location</i>
          <span>現在地へ</span>
        </button>

        <button
          type="button"
          class={mapState.orientationMode === "heading-up"
            ? "secondary small no-margin"
            : "border small no-margin"}
          aria-pressed={mapState.orientationMode === "heading-up"}
          onclick={() => mapState.toggleOrientationMode()}
        >
          <i>explore</i>
          <span
            >{mapState.orientationMode === "heading-up"
              ? "進行方向上向き"
              : "北上向き"}</span
          >
        </button>

        <label class="checkbox follow-check">
          <input type="checkbox" bind:checked={mapState.followPosition} />
          <span class="small-text">現在地追従</span>
        </label>
      {/if}
    </div>

    {#if IS_TAURI || mapState.lastLoadedAt}
      <div class="row wrap small-text muted status-meta">
        {#if IS_TAURI}
          <span class="row wrap status-position-meta mono-data">
            {#if activePosition}
              <span>現在地を表示中</span>
              {#if headingDeg !== null}
                <span>
                  方位: {headingLabel} ({headingDeg.toFixed(0)}°)
                  {activePosition.headingCalibrated ? "・自動補正済" : ""}
                </span>
              {/if}
              <span>速度: {speedLabel}</span>
            {:else if isOscListening}
              <span>VRChat 連携待機中</span>
            {:else}
              <span
                >VRChat 連携停止中（「調査中 ON」で現在地を表示できます）</span
              >
            {/if}
          </span>
        {/if}
        {#if mapState.lastLoadedAt}
          <span class="mono-data">最終更新: {mapState.lastLoadedAt}</span>
        {/if}
      </div>
    {/if}

    {#if mapState.errorMessage}
      <p class="status-box error-container round small-text no-margin">
        {mapState.errorMessage}
      </p>
    {:else if mapState.noticeMessage}
      <p class="status-box fill round small-text no-margin">
        {mapState.noticeMessage}
      </p>
    {/if}
  </article>

  <div class="map-layout">
    <section
      class="canvas-card border round surface-container-low"
      aria-label="地図キャンバス"
    >
      <MapCanvas
        layers={mapState.layers}
        background={mapState.background}
        basemaps={mapState.basemaps}
        bind:activeBasemapId={mapState.activeBasemapId}
        onBasemapChange={(id) => mapState.setActiveBasemap(id)}
        showBasemapSwitcher={true}
        maxBounds={mapState.maxBounds}
        coordinateTransform={mapState.coordinateTransform}
        bind:center={mapState.center}
        bind:zoom={mapState.zoom}
        bind:bearingDeg={mapState.bearingDeg}
        bind:orientationMode={mapState.orientationMode}
        bind:followPosition={mapState.followPosition}
        selectedFeature={mapState.selectedHit?.feature ?? null}
        highlightedFeatures={mapState.highlightedFeatures}
        allowHiddenPoiSelect={true}
        showNavigationControls={true}
        routePlan={mapState.routePlan}
        position={activePosition}
        onSelectFeature={(hit) => {
          mapState.selectedHit = hit;
        }}
      />
      {#if mapState.isLoading && mapState.layers.length === 0}
        <p class="canvas-empty small-text muted no-margin">
          地図を読み込み中...
        </p>
      {:else if !mapState.isLoading && mapState.layers.length === 0 && !activePosition}
        <p class="canvas-empty small-text muted no-margin">
          地図データを表示できません。「最新の地図に更新」をお試しください。
        </p>
      {/if}
    </section>

    <aside class="side-panels" aria-label="検索・経路・レイヤー操作">
      <article class="border round padding search-card">
        <div class="field prefix suffix border small no-margin">
          <i>search</i>
          <input
            bind:this={searchInputEl}
            type="search"
            aria-label="スポット・停留所・路線を検索"
            aria-keyshortcuts={KEYSHORTCUT_SEARCH}
            title="ショートカット: /"
            placeholder="スポット・停留所・路線を検索 (/)"
            bind:value={mapState.searchQuery}
          />
          {#if mapState.hasActiveSearch}
            <button
              type="button"
              class="circle transparent small front clear-search-btn"
              aria-label="検索と絞り込みをクリア"
              onclick={() => mapState.clearSearch()}
            >
              <i>close</i>
            </button>
          {/if}
        </div>

        {#if categoryItems.length > 0}
          <div class="category-chips" role="group" aria-label="カテゴリ">
            {#each categoryItems as cat (cat.category)}
              <button
                type="button"
                class={[
                  "chip tiny no-margin category-chip",
                  cat.selected ? "fill primary" : "border",
                ]}
                aria-pressed={cat.selected}
                onclick={() => mapState.toggleCategory(cat.category)}
              >
                <i
                  class="tiny-icon"
                  style={cat.selected
                    ? undefined
                    : `color: ${cat.spec.defaultColor};`}
                >
                  {cat.spec.icon}
                </i>
                <span>{cat.spec.label}</span>
              </button>
            {/each}
          </div>
        {/if}

        {#if mapState.hasActiveSearch}
          <p class="small-text muted no-margin mono-data">
            検索結果: {searchResultRows.length} 件
          </p>
          {#if searchResultRows.length === 0}
            <p class="small-text muted no-margin">
              条件に一致する地点が見つかりませんでした。
            </p>
          {:else}
            <ul class="border round result-list">
              {#each searchResultRows as row (row.key)}
                <li>
                  <button
                    type="button"
                    class="transparent row result-btn"
                    onclick={() => mapState.selectSearchResult(row.item)}
                  >
                    <i class="small">place</i>
                    <span class="max left-align result-text">
                      <span class="result-name truncate">{row.name}</span>
                      <span class="small-text muted truncate">
                        {row.item.layerName}
                      </span>
                    </span>
                    {#if row.distText}
                      <span class="small-text muted mono-data">
                        {row.distText}
                      </span>
                    {/if}
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        {/if}
      </article>

      {#if mapState.selectedHit}
        <MapFeatureSheet
          hit={mapState.selectedHit}
          showTechnicalMeta={false}
          onClose={() => {
            mapState.selectedHit = null;
          }}
          onSetRouteStart={(hit) => mapState.setRouteStartFromHit(hit)}
          onSetRouteGoal={(hit) => mapState.setRouteGoalFromHit(hit)}
        />
      {/if}

      <MapRoutePanel
        nodes={mapState.routeEndpoints}
        bind:startId={mapState.routeStartId}
        bind:goalId={mapState.routeGoalId}
        bind:travelMode={mapState.travelMode}
        hasCurrentPosition={mapState.hasCurrentPosition}
        currentPositionId={CURRENT_POSITION_ENDPOINT_ID}
        routePlan={mapState.routePlan}
        onFindRoute={(s, g) => mapState.findRoute(s, g)}
        onClearRoute={() => mapState.clearRoute()}
        onSelectStep={(step) => mapState.focusStep(step)}
        onChangeTravelMode={(mode) => mapState.changeTravelMode(mode)}
      />

      {#if mapState.layers.length > 0}
        <details class="border round surface-container-low layer-details">
          <summary class="row small-text bold layer-summary">
            <i class="small">layers</i>
            <span class="max"
              >詳細レイヤー表示 (<span class="mono-data"
                >{mapState.layers.length}</span
              >)</span
            >
            <i class="small">expand_more</i>
          </summary>
          <div class="layer-panel-wrap">
            <MapLayerPanel
              layers={mapState.layers}
              background={mapState.background}
              showAdvancedControls={false}
              bind:searchQuery={mapState.layerSearchQuery}
              onToggleLayer={(id, visible) => mapState.toggleLayer(id, visible)}
            />
          </div>
        </details>
      {/if}
    </aside>
  </div>
</section>

<style>
  .canvas-card {
    position: relative;
    min-width: 0;
    block-size: clamp(22rem, 62dvh, 42rem);
    overflow: hidden;
  }

  .canvas-empty {
    position: absolute;
    inset-block-end: 0.85rem;
    inset-inline-start: 0.85rem;
    max-inline-size: calc(100% - 1.7rem);
    padding: 0.45rem 0.75rem;
    background-color: var(--surface-container, rgba(0, 0, 0, 0.55));
    border-radius: 0.5rem;
    pointer-events: none;
  }

  .category-chip {
    gap: 0.25rem;
    block-size: 1.75rem;
    padding-inline: 0.55rem;
    font-size: 0.75rem;
  }

  .category-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .clear-search-btn {
    position: absolute;
    inset: 0.25rem 0.25rem auto auto;
    z-index: 12;
  }

  .error-banner {
    margin: 0;
  }

  .follow-check {
    margin: 0;
  }

  .layer-details {
    overflow: hidden;
  }

  .layer-panel-wrap {
    max-block-size: 22rem;
    padding: 0 0.5rem 0.5rem;
    overflow: auto;
  }

  .layer-summary {
    align-items: center;
    gap: 0.4rem;
    padding: 0.65rem 0.85rem;
    cursor: pointer;
    user-select: none;
  }

  .map-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    max-inline-size: 72rem;
    margin: 0 auto;
    padding-bottom: 2rem;
  }

  .map-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 21rem;
    gap: 1rem;
    min-width: 0;
  }

  .map-toolbar-card {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }

  .muted {
    opacity: 0.78;
  }

  .result-btn {
    gap: 0.5rem;
    inline-size: 100%;
    min-inline-size: 0;
    block-size: auto;
    margin: 0;
    padding: 0.45rem 0.65rem;
    border-radius: 0;
  }

  .result-list {
    max-block-size: 14rem;
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }

  .result-name {
    font-size: 0.82rem;
    font-weight: 600;
  }

  .result-text {
    display: flex;
    flex-direction: column;
    gap: 0.05rem;
    min-width: 0;
  }

  .search-card {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .section-heading {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    min-width: 0;
    font-size: 1.05rem;
    font-weight: 600;
    line-height: 1.35;
  }

  .side-panels {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    min-width: 0;
  }

  .status-box {
    padding: 0.55rem 0.75rem;
  }

  .status-meta {
    justify-content: space-between;
    gap: 0.35rem 1rem;
  }

  .status-position-meta {
    gap: 0.25rem 0.85rem;
  }

  .tiny-icon {
    font-size: 0.95rem;
  }

  .toolbar-row {
    align-items: center;
    gap: 0.45rem;
  }

  @media (max-width: 900px) {
    .map-layout {
      grid-template-columns: minmax(0, 1fr);
    }

    .canvas-card {
      block-size: 22rem;
    }
  }
</style>
