<!-- ローカルループバック OSC Read-Only 受信設定カード -->
<script lang="ts">
  import type { OscBindMode, OscConfig, OscRelayRole } from "../core/types.ts";

  let {
    oscConfig = $bindable(),
    isOscListening = false,
    oscBoundPort = null,
    oscRelayRole = "stopped",
    oscRelayRoleLabel = "停止中",
    isTogglingOsc = false,
    hasPose = false,
    oscStatusLabel = "OSC 停止中",
    lastPoseTimeLabel = "未受信",
    poseXLabel = "--",
    poseYLabel = "--",
    poseZLabel = "--",
    poseRxLabel = "--",
    poseRyLabel = "--",
    poseRzLabel = "--",
    embedded = false,
    ontoggleosc,
    onapplyoscconfig,
  }: {
    oscConfig: OscConfig;
    isOscListening: boolean;
    oscBoundPort?: number | null;
    oscRelayRole?: OscRelayRole;
    oscRelayRoleLabel?: string;
    isTogglingOsc: boolean;
    hasPose: boolean;
    oscStatusLabel: string;
    lastPoseTimeLabel: string;
    poseXLabel: string;
    poseYLabel: string;
    poseZLabel: string;
    poseRxLabel: string;
    poseRyLabel: string;
    poseRzLabel: string;
    embedded?: boolean;
    ontoggleosc: (enabled: boolean) => void;
    onapplyoscconfig: () => void;
  } = $props();

  const effectiveMode = $derived<OscBindMode>(
    oscConfig.mode === "manual" ? "manual" : "auto",
  );

  function handleSelectMode(mode: OscBindMode): void {
    oscConfig.mode = mode;
    onapplyoscconfig();
  }
</script>

<article class={embedded ? "osc-embedded" : "border round padding"}>
  <div class="row wrap card-header">
    <h4 class="max no-margin section-heading">
      <i>my_location</i>
      <span>OSC 受信設定（Read-Only）</span>
    </h4>
    <span
      class={[
        "chip small",
        oscRelayRole === "conflict" && "error-container",
        oscRelayRole !== "conflict" && isOscListening && hasPose && "primary",
        oscRelayRole !== "conflict" && isOscListening && !hasPose && "fill",
        oscRelayRole !== "conflict" && !isOscListening && "border",
      ]}
    >
      {oscStatusLabel}
    </span>
    <label class="switch">
      <input
        id="osc-listening-toggle"
        type="checkbox"
        aria-label="OSC受信のON/OFF"
        checked={isOscListening}
        disabled={isTogglingOsc}
        onchange={(e) => ontoggleosc(e.currentTarget.checked)}
      />
      <span></span>
    </label>
  </div>

  <p class="small-text muted no-margin top-xs">
    ループバック限定（<code>127.0.0.1</code> / <code>::1</code>）で
    <code>/usercamera/Pose</code> を受信専用（Read-Only）で取得します。受信座標はメモリ上のみに保持され、PDF・JSON・Discord
    テキストには記載されません。
  </p>

  <div class="pose-grid top-sm">
    <div class="pose-cell fill round">
      <span class="small-text muted">X</span>
      <span class="pose-value bold">{poseXLabel}</span>
    </div>
    <div class="pose-cell fill round">
      <span class="small-text muted">Y</span>
      <span class="pose-value bold">{poseYLabel}</span>
    </div>
    <div class="pose-cell fill round">
      <span class="small-text muted">Z</span>
      <span class="pose-value bold">{poseZLabel}</span>
    </div>
    <div class="pose-cell fill round">
      <span class="small-text muted">RX</span>
      <span class="pose-value">{poseRxLabel}</span>
    </div>
    <div class="pose-cell fill round">
      <span class="small-text muted">RY</span>
      <span class="pose-value">{poseRyLabel}</span>
    </div>
    <div class="pose-cell fill round">
      <span class="small-text muted">RZ</span>
      <span class="pose-value">{poseRzLabel}</span>
    </div>
  </div>

  <div class="row wrap small-text muted top-xs meta-row">
    <span>
      受信先:
      <code>
        {isOscListening && oscBoundPort
          ? `${oscConfig.host}:${oscBoundPort}`
          : effectiveMode === "auto"
            ? `${oscConfig.host}:自動 (OSCQuery)`
            : `${oscConfig.host}:${oscConfig.recvPort}`}
      </code>
    </span>
    <span
      class={[
        "chip tiny",
        oscRelayRole === "conflict" && "error-container",
        oscRelayRole === "oscquery" && "primary",
        oscRelayRole === "follower" && "fill",
        (oscRelayRole === "leader" || oscRelayRole === "stopped") && "border",
      ]}
    >
      方式: {oscRelayRoleLabel}
    </span>
    <span class="max"></span>
    <span>最終受信: <code>{lastPoseTimeLabel}</code></span>
  </div>

  <details class="top-sm">
    <summary class="small-text bold settings-summary">OSC 接続設定</summary>
    <div class="mode-section top-xs">
      <div class="mode-row" role="group" aria-label="OSC ポート割当方式">
        <button
          type="button"
          class={["small max", effectiveMode === "auto" ? "primary" : "border"]}
          aria-pressed={effectiveMode === "auto"}
          disabled={isTogglingOsc}
          onclick={() => handleSelectMode("auto")}
        >
          <span>自動（空きポート）</span>
        </button>
        <button
          type="button"
          class={[
            "small max",
            effectiveMode === "manual" ? "primary" : "border",
          ]}
          aria-pressed={effectiveMode === "manual"}
          disabled={isTogglingOsc}
          onclick={() => handleSelectMode("manual")}
        >
          <span>固定ポート共有</span>
        </button>
      </div>
      <p class="small-text muted no-margin">
        {effectiveMode === "auto"
          ? "OSCQuery により空きポートを自動割当し、9001 番ポートの競合を回避します。"
          : "指定した固定ポートで待ち受け、対応アプリ間で座標を共有中継します。"}
      </p>
    </div>

    <form
      class="config-grid top-xs"
      onsubmit={(e) => {
        e.preventDefault();
        onapplyoscconfig();
      }}
    >
      <div class="field label border small no-margin">
        <input
          id="osc-host-input"
          type="text"
          bind:value={oscConfig.host}
          disabled={isTogglingOsc}
        />
        <label for="osc-host-input">ホスト（127.0.0.1 / ::1）</label>
      </div>

      <div class="field label border small no-margin">
        <input
          id="osc-recv-port-input"
          class="mono-data"
          type="number"
          min="1"
          max="65535"
          bind:value={oscConfig.recvPort}
          disabled={isTogglingOsc}
        />
        <label for="osc-recv-port-input">
          {effectiveMode === "auto" ? "フォールバックポート" : "受信ポート"}
        </label>
      </div>

      <button type="submit" class="border" disabled={isTogglingOsc}>
        <i>check</i>
        <span>適用</span>
      </button>
    </form>
  </details>
</article>

<style>
  .card-header {
    align-items: center;
    gap: 0.5rem;
  }

  .config-grid {
    align-items: center;
    display: grid;
    gap: 0.65rem;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) auto;
  }

  .meta-row {
    align-items: center;
    gap: 0.4rem 0.65rem;
  }

  .mode-row {
    display: flex;
    gap: 0.45rem;
  }

  .mode-row button {
    margin: 0;
  }

  .mode-section {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .muted {
    opacity: 0.78;
  }

  .osc-embedded {
    background: transparent;
    box-shadow: none;
    margin: 0;
    padding: 0;
  }

  .pose-cell {
    align-items: center;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    min-width: 0;
    padding: 0.45rem 0.55rem;
  }

  .pose-grid {
    display: grid;
    gap: 0.45rem;
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }

  .pose-value {
    font-family: var(--font-mono);
    font-feature-settings:
      "calt" 1,
      "tnum" 1;
    font-size: 0.92rem;
    font-variant-numeric: tabular-nums;
    max-inline-size: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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

  @media (max-width: 760px) {
    .pose-grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }

  @media (max-width: 640px) {
    .config-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
