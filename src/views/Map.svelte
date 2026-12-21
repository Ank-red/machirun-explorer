<!-- `@ankred/toolkit-machirun/svelte` 統合地図タブ画面 -->
<script lang="ts">
  import {
    MapCanvas,
    MapFeatureSheet,
    MapLayerPanel,
    MapRoutePanel,
  } from "@ankred/toolkit-machirun/svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type { MapState } from "../states/mapState.svelte.ts";
  import type { Pose } from "../core/types.ts";

  let {
    mapState,
    latestPose = null,
    isOscListening = false,
    surveyMode = false,
    ontogglesurveymode,
  }: {
    mapState: MapState;
    latestPose: Pose | null;
    isOscListening: boolean;
    surveyMode: boolean;
    ontogglesurveymode: (enabled: boolean) => void;
  } = $props();

  const positionSample = $derived(mapState.toPositionSample(latestPose));
</script>

<section class="map-container">
  <article class="border round padding">
    <div class="row wrap toolbar-row">
      <h6 class="max no-margin section-heading">
        <i>map</i>
        <span>インタラクティブ地図</span>
      </h6>

      <button
        type="button"
        class="primary small"
        disabled={mapState.isLoading}
        onclick={() => void mapState.loadCloudMap()}
      >
        <i>{mapState.isLoading ? "sync" : "refresh"}</i>
        <span>{mapState.isLoading ? "読み込み中..." : "最新の地図に更新"}</span>
      </button>

      {#if IS_TAURI}
        <button
          type="button"
          class={surveyMode ? "secondary small" : "border small"}
          onclick={() => ontogglesurveymode(!surveyMode)}
        >
          <i>{surveyMode ? "sensors" : "sensors_off"}</i>
          <span>{surveyMode ? "調査中 ON" : "調査中 OFF"}</span>
        </button>

        <button
          type="button"
          class="border small"
          disabled={!latestPose}
          onclick={() => mapState.centerOnPose(latestPose)}
        >
          <i>my_location</i>
          <span>現在地へ</span>
        </button>

        <label class="checkbox follow-check">
          <input type="checkbox" bind:checked={mapState.followOscPosition} />
          <span class="small-text">現在地追従</span>
        </label>
      {/if}
    </div>

    {#if IS_TAURI || mapState.lastLoadedAt}
      <div class="row wrap small-text muted top-xs status-meta">
        {#if IS_TAURI}
          <span>
            {#if latestPose}
              現在地を表示中
            {:else if isOscListening}
              VRChat 連携待機中
            {:else}
              VRChat 連携停止中（「調査中 ON」で現在地を表示できます）
            {/if}
          </span>
        {/if}
        {#if mapState.lastLoadedAt}
          <span>最終更新: {mapState.lastLoadedAt}</span>
        {/if}
      </div>
    {/if}

    {#if mapState.errorMessage}
      <div class="status-box error-container round small-text top-xs">
        {mapState.errorMessage}
      </div>
    {:else if mapState.noticeMessage}
      <div class="status-box fill round small-text top-xs">
        {mapState.noticeMessage}
      </div>
    {/if}
  </article>

  <div class="map-layout">
    <div class="canvas-card border round surface-container-low">
      <MapCanvas
        layers={mapState.layers}
        background={mapState.background}
        coordinateTransform={mapState.coordinateTransform}
        bind:center={mapState.center}
        bind:zoom={mapState.zoom}
        selectedFeature={mapState.selectedHit?.feature ?? null}
        routePlan={mapState.routePlan}
        position={positionSample}
        onSelectFeature={(hit) => {
          mapState.selectedHit = hit;
        }}
      />
      {#if mapState.isLoading && mapState.layers.length === 0}
        <div class="canvas-empty small-text muted">地図を読み込み中...</div>
      {:else if !mapState.isLoading && mapState.layers.length === 0 && !positionSample}
        <div class="canvas-empty small-text muted">
          地図データを表示できません。「最新の地図に更新」をお試しください。
        </div>
      {/if}
    </div>

    <aside class="side-panels">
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

      <MapLayerPanel
        layers={mapState.layers}
        background={mapState.background}
        showAdvancedControls={false}
        bind:searchQuery={mapState.searchQuery}
        onToggleLayer={(id, visible) => mapState.toggleLayer(id, visible)}
      />

      <MapRoutePanel
        nodes={mapState.routeEndpoints}
        bind:startId={mapState.routeStartId}
        bind:goalId={mapState.routeGoalId}
        routePlan={mapState.routePlan}
        onFindRoute={(s, g) => mapState.findRoute(s, g)}
        onClearRoute={() => mapState.clearRoute()}
        onSelectStep={(step) => mapState.focusStep(step)}
      />
    </aside>
  </div>
</section>

<style>
  .canvas-card {
    block-size: 30rem;
    min-width: 0;
    overflow: hidden;
    position: relative;
  }

  .canvas-empty {
    background-color: var(--surface-container, rgba(0, 0, 0, 0.55));
    border-radius: 0.5rem;
    inset-block-end: 0.85rem;
    inset-inline-start: 0.85rem;
    max-inline-size: calc(100% - 1.7rem);
    padding: 0.45rem 0.75rem;
    pointer-events: none;
    position: absolute;
  }

  .follow-check {
    margin: 0;
  }

  .map-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 68rem;
    padding-bottom: 2rem;
  }

  .map-layout {
    display: grid;
    gap: 1rem;
    grid-template-columns: minmax(0, 1fr) 20rem;
    min-width: 0;
  }

  .muted {
    opacity: 0.78;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    gap: 0.4rem;
    min-width: 0;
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
    gap: 0.35rem 1rem;
    justify-content: space-between;
  }

  .toolbar-row {
    align-items: center;
    gap: 0.45rem;
  }

  .top-xs {
    margin-top: 0.45rem;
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
