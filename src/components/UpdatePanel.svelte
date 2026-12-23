<!-- アップデートチャンネル切替・確認・進捗・適用パネル（情報画面・設定ダイアログ共用） -->
<script lang="ts">
  import type { InfoState } from "../states/infoState.svelte.ts";
  import type {
    AvailableUpdateInfo,
    UpdateProgressEvent,
  } from "../core/types.ts";

  let {
    info,
    availableUpdate = $bindable<AvailableUpdateInfo | null>(null),
    availableMajorUpdate = $bindable<AvailableUpdateInfo | null>(null),
    isUpdating = false,
    updateProgress = 0,
    updateProgressEvent = null,
    onupdate,
    onmajorupdate,
  }: {
    info: InfoState;
    availableUpdate?: AvailableUpdateInfo | null;
    availableMajorUpdate?: AvailableUpdateInfo | null;
    isUpdating?: boolean;
    updateProgress?: number;
    updateProgressEvent?: UpdateProgressEvent | null;
    onupdate?: () => void;
    onmajorupdate?: () => void;
  } = $props();

  const downloadBytesLabel = $derived(
    info.formatDownloadBytes(updateProgressEvent),
  );
</script>

<div class="update-panel">
  <div class="row wrap update-toolbar">
    <div class="channel-toggle-group" role="group" aria-label="更新チャンネル">
      {#each info.channelOptions as opt (opt.value)}
        <button
          type="button"
          class={info.updateChannel === opt.value
            ? "primary small action-btn"
            : "border small action-btn"}
          aria-pressed={info.updateChannel === opt.value}
          disabled={info.isCheckingUpdate || isUpdating}
          onclick={() => {
            if (info.updateChannel !== opt.value) {
              void info.changeChannel(
                opt.value,
                (summary) => {
                  availableUpdate = summary.sameMajor;
                  availableMajorUpdate = summary.majorUpgrade;
                },
                isUpdating,
              );
            }
          }}
        >
          <span>{opt.label}</span>
        </button>
      {/each}
    </div>

    <button
      type="button"
      class="border small action-btn"
      disabled={info.isCheckingUpdate || isUpdating}
      onclick={() =>
        info.checkUpdate((summary) => {
          availableUpdate = summary.sameMajor;
          availableMajorUpdate = summary.majorUpgrade;
        }, isUpdating)}
    >
      <i>refresh</i>
      <span>{info.isCheckingUpdate ? "確認中..." : "更新を確認"}</span>
    </button>
  </div>

  {#if info.isCheckingUpdate}
    <div class="status-panel fill round row compact-row small-text muted">
      <progress class="circle small"></progress>
      <span>最新リリースを確認しています...</span>
    </div>
  {:else if isUpdating}
    <div class="status-panel fill round download-box">
      <div class="row compact-row">
        <span class="small-text bold max">
          アップデートをダウンロード・適用しています...
        </span>
        <span class="small-text bold mono-data">{updateProgress}%</span>
      </div>
      <progress value={updateProgress} max="100"></progress>
      {#if downloadBytesLabel}
        <div class="small-text muted mono-data">{downloadBytesLabel}</div>
      {/if}
    </div>
  {:else if availableUpdate}
    <div class="status-panel fill round update-ready">
      <div class="row wrap update-toolbar">
        <div class="max min-zero">
          <div class="bold">
            新しいバージョン
            <span class="mono-data">v{availableUpdate.version}</span>
            が利用可能です
          </div>
          <div class="small-text muted top-margin">
            現在: <span class="mono-data">v{info.version}</span>
            {#if availableUpdate.date}
              / 公開日: <span class="mono-data">{availableUpdate.date}</span>
            {/if}
          </div>
        </div>
        <button
          type="button"
          class="primary small action-btn"
          disabled={isUpdating}
          onclick={() => onupdate?.()}
        >
          <i>download</i>
          <span>更新して再起動</span>
        </button>
      </div>
    </div>
  {:else if info.updateErrorMessage}
    <div class="status-panel error-container round small-text">
      {info.updateErrorMessage}
    </div>
  {:else if info.updateStatusMessage}
    <div class="status-panel fill round small-text">
      {info.updateStatusMessage}
    </div>
  {:else}
    <div class="status-panel fill round small-text muted">
      「更新を確認」で最新リリースを確認できます。
    </div>
  {/if}

  {#if !info.isCheckingUpdate && !isUpdating && availableMajorUpdate}
    <div class="status-panel round major-panel">
      <div class="row wrap update-toolbar">
        <div class="max min-zero">
          <strong>
            大型アップデート
            <span class="mono-data">v{availableMajorUpdate.version}</span>
          </strong>
        </div>
        <button
          type="button"
          class="border small action-btn"
          disabled={availableUpdate !== null || isUpdating}
          onclick={() => onmajorupdate?.()}
        >
          <i>upgrade</i>
          <span>大型更新を適用</span>
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .action-btn {
    margin: 0;
  }

  .channel-toggle-group {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .compact-row {
    align-items: center;
    gap: 0.45rem;
  }

  .download-box,
  .update-ready {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
  }

  .major-panel {
    border: 1px solid rgba(245, 158, 11, 0.55);
  }

  .min-zero {
    min-width: 0;
  }

  .muted {
    opacity: 0.78;
  }

  .status-panel {
    line-height: 1.5;
    padding: 0.85rem 1rem;
  }

  .top-margin {
    margin-top: 0.3rem;
  }

  .update-panel {
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
  }

  .update-toolbar {
    align-items: center;
    gap: 0.5rem;
    justify-content: space-between;
  }
</style>
