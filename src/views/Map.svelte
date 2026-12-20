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

  let fileInputEl = $state<HTMLInputElement | null>(null);
  const positionSample = $derived(mapState.toPositionSample(latestPose));

  function handleFileChange(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    void mapState.loadLocalGeoJsonFiles(input.files);
    input.value = "";
  }
</script>

<section class="map-container">
  <article class="border round padding">
    <div class="row wrap toolbar-row">
      <h6 class="max no-margin section-heading">
        <i>map</i>
        <span>インタラクティブ地図</span>
      </h6>

      <input
        bind:this={fileInputEl}
        type="file"
        accept=".geojson,.json,application/geo+json,application/json"
        multiple
        class="sr-file-input"
        onchange={handleFileChange}
      />

      <button
        type="button"
        class="primary small"
        onclick={() => fileInputEl?.click()}
      >
        <i>upload_file</i>
        <span>GeoJSON を読込</span>
      </button>

      {#if mapState.layers.length > 0}
        <button
          type="button"
          class="border small"
          onclick={() => mapState.clearLayers()}
        >
          <i>layers_clear</i>
          <span>クリア</span>
        </button>
      {/if}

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
          <span class="small-text">OSC 追従</span>
        </label>
      {/if}
    </div>

    {#if IS_TAURI}
      <div class="small-text muted top-xs">
        {#if latestPose}
          OSC 現在地受信中: X {latestPose.x.toFixed(1)} / Z {latestPose.z.toFixed(
            1,
          )}
        {:else if isOscListening}
          OSC 受信待機中（VRChat 側から `/usercamera/Pose`
          が送信されるとピンを表示します）
        {:else}
          OSC 停止中（「調査中 ON」で現在地ピンを受信できます）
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
      {#if mapState.layers.length === 0 && !positionSample}
        <div class="canvas-empty small-text muted">
          「GeoJSON を読込」からローカル地図データを追加してください。
        </div>
      {/if}
    </div>

    <aside class="side-panels">
      {#if mapState.selectedHit}
        <MapFeatureSheet
          hit={mapState.selectedHit}
          onClose={() => {
            mapState.selectedHit = null;
          }}
        />
      {/if}

      <MapLayerPanel
        layers={mapState.layers}
        background={mapState.background}
        bind:searchQuery={mapState.searchQuery}
        onToggleLayer={(id, visible) => mapState.toggleLayer(id, visible)}
        onBackgroundChange={(next) => mapState.updateBackground(next)}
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

  .sr-file-input {
    display: none;
  }

  .status-box {
    padding: 0.55rem 0.75rem;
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
