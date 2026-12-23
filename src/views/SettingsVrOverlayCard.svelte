<!-- 簡略 VR オーバーレイ設定カード（調査モード切替ボタン＋現在地周辺ミニマップ構成） -->
<script lang="ts">
  import { VrOverlayService } from "../core/vrOverlay.ts";
  import SettingsVrMinimapPreview from "./SettingsVrMinimapPreview.svelte";
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type {
    CoexistenceMode,
    MountPreset,
    PanelPlacement,
    Pose,
    VrOverlayConfig,
    VrOverlayStatus,
  } from "../core/types.ts";

  const MOUNT_PRESET_OPTIONS: {
    id: MountPreset;
    label: string;
    hint: string;
  }[] = [
    { id: "leftInnerWrist", label: "左手首・内側", hint: "標準腕時計スタイル" },
    { id: "leftForearm", label: "左前腕・肘寄り", hint: "他アプリ退避" },
    { id: "leftBackHand", label: "左手・甲側", hint: "手の甲に配置" },
    { id: "rightInnerWrist", label: "右手首・内側", hint: "左手で操作" },
  ];

  const PLACEMENT_OPTIONS: {
    id: PanelPlacement;
    label: string;
    hint: string;
  }[] = [
    { id: "wrist", label: "手首", hint: "腕を顔へ向けた時に表示" },
    { id: "headLocked", label: "視界に固定", hint: "両手がふさがる時向け" },
  ];

  const COEXISTENCE_OPTIONS: {
    id: CoexistenceMode;
    label: string;
    icon: string;
  }[] = [
    { id: "exclusiveTab", label: "タブ切替（排他）", icon: "tab" },
    { id: "stackedOffset", label: "肘側並列表示", icon: "view_agenda" },
  ];

  let {
    config = $bindable(),
    openvrDllPathInput = $bindable(""),
    diagnosticsLogPathInput = $bindable(""),
    status,
    previewDataUrl = "",
    latestPose = null,
    positionSnapshot = null,
    surveyMode = false,
    isBusy = false,
    isRenderingPreview = false,
    isRunning = false,
    isSteamVrConnected = false,
    statusBadgeLabel = "停止中",
    hasExternalConflicts = false,
    embedded = false,
    ontogglerunning,
    onselectmountpreset,
    onselectcoexistencemode,
    onselectplacement,
    onapplyconfig,
    onresetoffset,
    onswitchpeer,
    onrefreshpreview,
  }: {
    config: VrOverlayConfig;
    openvrDllPathInput: string;
    diagnosticsLogPathInput: string;
    status: VrOverlayStatus;
    previewDataUrl: string;
    latestPose: Pose | null;
    positionSnapshot?: PositionSnapshot | null;
    surveyMode: boolean;
    isBusy: boolean;
    isRenderingPreview: boolean;
    isRunning: boolean;
    isSteamVrConnected: boolean;
    statusBadgeLabel: string;
    hasExternalConflicts: boolean;
    embedded?: boolean;
    ontogglerunning: () => void;
    onselectmountpreset: (preset: MountPreset) => void;
    onselectcoexistencemode: (mode: CoexistenceMode) => void;
    onselectplacement: (placement: PanelPlacement) => void;
    onapplyconfig: () => void;
    onresetoffset: () => void;
    onswitchpeer: (appId: string) => void;
    onrefreshpreview: () => void;
  } = $props();

  const effectiveMountLabel = $derived(
    VrOverlayService.mountPresetLabel(
      status.effectiveMountPreset ?? status.mountPreset,
    ),
  );
</script>

<article class={embedded ? "vr-embedded" : "border round padding"}>
  <div class="row wrap card-header">
    <h4 class="max no-margin section-heading">
      <i>vrpano</i>
      <span>簡略 VR オーバーレイ</span>
    </h4>

    <span
      class={[
        "chip small",
        isRunning && isSteamVrConnected && "primary",
        isRunning && !isSteamVrConnected && "secondary",
        !isRunning && "border",
      ]}
    >
      {statusBadgeLabel}
    </span>

    <button
      type="button"
      class={["small", !isRunning ? "primary" : "error"]}
      disabled={isBusy}
      onclick={ontogglerunning}
    >
      <i>{isRunning ? "stop_circle" : "play_arrow"}</i>
      <span>{isRunning ? "オーバーレイ停止" : "オーバーレイ開始"}</span>
    </button>
  </div>

  <p class="small-text muted no-margin top-xs">
    VR パネルは「① 調査中モード ON/OFF 切替ボタン」と「②
    現在地周辺ミニマップ情報」のみの簡潔構成です。
  </p>

  <div class="overlay-layout top-sm">
    <div class="preview-column">
      <div class="preview-frame fill round">
        {#if previewDataUrl}
          <img
            src={previewDataUrl}
            alt="VR オーバーレイ現在表示プレビュー"
            class="preview-image"
          />
        {:else}
          <div class="preview-placeholder small-text muted">
            プレビュー待機中
          </div>
        {/if}
      </div>

      <div class="row preview-footer">
        <span class="small-text muted max truncate" title={status.backendName}>
          {status.backendName}
        </span>
        <button
          type="button"
          class="border small"
          disabled={isRenderingPreview}
          onclick={onrefreshpreview}
        >
          <i>refresh</i>
          <span>更新</span>
        </button>
      </div>

      <SettingsVrMinimapPreview {latestPose} {positionSnapshot} {surveyMode} />

      {#if status.peers.length >= 2}
        <div class="peers-box fill round small-padding">
          <div class="small-text bold">同一手の対応アプリ</div>
          <div class="row wrap peer-chips">
            {#each status.peers as peer (peer.appId)}
              <button
                type="button"
                class={[
                  "chip small",
                  status.activePeerId === peer.appId ? "primary" : "border",
                ]}
                onclick={() => onswitchpeer(peer.appId)}
              >
                {peer.shortLabel}
              </button>
            {/each}
          </div>
        </div>
      {/if}

      {#if hasExternalConflicts}
        <div class="small-text muted">
          実効装着位置: <strong>{effectiveMountLabel}</strong>
        </div>
      {/if}
    </div>

    <div class="controls-column">
      <div class="control-group">
        <div class="small-text bold">パネルの置き場所</div>
        <div class="preset-grid">
          {#each PLACEMENT_OPTIONS as opt (opt.id)}
            <button
              type="button"
              class={[
                "preset-btn round",
                config.placement === opt.id ? "primary" : "border",
              ]}
              disabled={isBusy}
              onclick={() => onselectplacement(opt.id)}
            >
              <span class="bold preset-title">{opt.label}</span>
              <span class="preset-hint">{opt.hint}</span>
            </button>
          {/each}
        </div>
      </div>

      {#if config.placement === "wrist"}
        <div class="control-group">
          <div class="small-text bold">装着位置プリセット</div>
          <div class="preset-grid">
            {#each MOUNT_PRESET_OPTIONS as opt (opt.id)}
              <button
                type="button"
                class={[
                  "preset-btn round",
                  config.mountPreset === opt.id ? "primary" : "border",
                ]}
                disabled={isBusy}
                onclick={() => onselectmountpreset(opt.id)}
              >
                <span class="bold preset-title">{opt.label}</span>
                <span class="preset-hint">{opt.hint}</span>
              </button>
            {/each}
          </div>
        </div>

        <div class="control-group">
          <div class="small-text bold">複数アプリ競合時の表示方式</div>
          <div class="row wrap mode-row">
            {#each COEXISTENCE_OPTIONS as opt (opt.id)}
              <button
                type="button"
                class={[
                  "small max",
                  config.coexistenceMode === opt.id ? "primary" : "border",
                ]}
                disabled={isBusy}
                onclick={() => onselectcoexistencemode(opt.id)}
              >
                <i>{opt.icon}</i>
                <span>{opt.label}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      <details>
        <summary class="small-text bold settings-summary">
          詳細設定（サイズ・ライブラリパス・ログ）
        </summary>
        <form
          class="top-xs"
          onsubmit={(e) => {
            e.preventDefault();
            onapplyconfig();
          }}
        >
          <div class="tune-grid">
            <div class="field label border small no-margin">
              <input
                id="vr-width-input"
                class="mono-data"
                type="number"
                min="0.08"
                max="0.35"
                step="0.005"
                bind:value={config.widthM}
                disabled={isBusy}
                onchange={onapplyconfig}
              />
              <label for="vr-width-input">パネル横幅 (m)</label>
            </div>
            <div class="field label border small no-margin">
              <input
                id="vr-alpha-input"
                class="mono-data"
                type="number"
                min="0.2"
                max="1.0"
                step="0.05"
                bind:value={config.alpha}
                disabled={isBusy}
                onchange={onapplyconfig}
              />
              <label for="vr-alpha-input">不透明度 (0.2〜1.0)</label>
            </div>
          </div>

          <div class="field label border small no-margin top-xs">
            <input
              id="vr-dll-path-input"
              type="text"
              bind:value={openvrDllPathInput}
              disabled={isBusy}
              onchange={onapplyconfig}
            />
            <label for="vr-dll-path-input">
              OpenVR ライブラリパス（空欄時は自動検出）
            </label>
          </div>

          <div class="field label border small no-margin top-xs">
            <input
              id="vr-diagnostics-log-input"
              type="text"
              bind:value={diagnosticsLogPathInput}
              disabled={isBusy}
              onchange={onapplyconfig}
            />
            <label for="vr-diagnostics-log-input">
              診断ログ出力先パス（任意）
            </label>
          </div>

          <div class="row wrap top-xs">
            <button type="submit" class="primary small" disabled={isBusy}>
              <i>check</i>
              <span>反映</span>
            </button>
            <button
              type="button"
              class="border small"
              disabled={isBusy}
              onclick={onresetoffset}
            >
              <i>restart_alt</i>
              <span>微調整リセット</span>
            </button>
          </div>
        </form>
      </details>
    </div>
  </div>
</article>

<style>
  .card-header {
    align-items: center;
    gap: 0.5rem;
  }

  .control-group {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .controls-column {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    min-width: 0;
  }

  .mode-row {
    gap: 0.5rem;
  }

  .mode-row button {
    flex: 1 1 9.5rem;
  }

  .muted {
    opacity: 0.78;
  }

  .overlay-layout {
    display: grid;
    gap: 1rem;
    grid-template-columns: 15rem minmax(0, 1fr);
  }

  .peer-chips {
    gap: 0.4rem;
    margin-top: 0.35rem;
  }

  .peers-box {
    display: flex;
    flex-direction: column;
  }

  .preset-btn {
    align-items: flex-start;
    block-size: auto;
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    min-block-size: 3rem;
    padding: 0.45rem 0.65rem;
    text-align: left;
  }

  .preset-grid {
    display: grid;
    gap: 0.5rem;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .preset-hint {
    font-size: 0.72rem;
    line-height: 1.2;
    opacity: 0.82;
  }

  .preset-title {
    font-size: 0.85rem;
    line-height: 1.2;
  }

  .preview-column {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    min-width: 0;
  }

  .preview-footer {
    align-items: center;
    gap: 0.4rem;
  }

  .preview-frame {
    align-items: center;
    aspect-ratio: 4 / 5;
    display: flex;
    justify-content: center;
    overflow: hidden;
    padding: 0.35rem;
  }

  .preview-image {
    block-size: 100%;
    inline-size: 100%;
    object-fit: contain;
  }

  .preview-placeholder {
    padding: 1rem;
    text-align: center;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    font-size: 0.98rem;
    font-weight: 600;
    gap: 0.4rem;
    line-height: 1.35;
    min-width: 0;
  }

  .settings-summary {
    cursor: pointer;
    user-select: none;
  }

  .top-sm {
    margin-top: 0.75rem;
  }

  .top-xs {
    margin-top: 0.45rem;
  }

  .truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .vr-embedded {
    background: transparent;
    box-shadow: none;
    margin: 0;
    padding: 0;
  }

  .tune-grid {
    display: grid;
    gap: 0.6rem;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  @media (max-width: 760px) {
    .overlay-layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (max-width: 520px) {
    .preset-grid,
    .tune-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
