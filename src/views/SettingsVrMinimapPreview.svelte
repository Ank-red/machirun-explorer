<!-- 現在地周辺ミニマップ 2D プレビュー（VR オーバーレイ設定欄補助表示） -->
<script lang="ts">
  import { compassLabelFromYaw, formatSpeedLabel } from "../core/mapData.ts";
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type { Pose } from "../core/types.ts";

  let {
    latestPose = null,
    positionSnapshot = null,
    surveyMode = false,
  }: {
    latestPose: Pose | null;
    positionSnapshot?: PositionSnapshot | null;
    surveyMode: boolean;
  } = $props();

  const hasPosition = $derived(
    positionSnapshot !== null || latestPose !== null,
  );
  const posX = $derived(positionSnapshot?.x ?? latestPose?.x ?? 0);
  const posZ = $derived(positionSnapshot?.z ?? latestPose?.z ?? 0);
  const headingDeg = $derived.by(() => {
    const raw = positionSnapshot?.yawDeg ?? latestPose?.ry;
    if (raw === undefined || !Number.isFinite(raw)) return 0;
    return ((raw % 360) + 360) % 360;
  });
  const cardinal = $derived(
    hasPosition ? compassLabelFromYaw(headingDeg) : "--",
  );
  const isCalibrated = $derived(positionSnapshot?.headingCalibrated ?? false);
  const speedLabel = $derived(formatSpeedLabel(positionSnapshot?.speedMps));
</script>

<div class="minimap-card fill round small-padding">
  <div class="row compact-row small-text">
    <strong class="max">現在地周辺ミニマップ</strong>
    {#if isCalibrated}
      <span class="chip tiny secondary">自動補正済</span>
    {/if}
    <span class={["chip tiny", surveyMode ? "primary" : "border"]}>
      {surveyMode ? "調査中" : "待機"}
    </span>
  </div>

  <svg
    viewBox="0 0 180 120"
    class="minimap-svg round"
    role="img"
    aria-label="現在地周辺ミニマップ"
  >
    <rect x="0" y="0" width="180" height="120" fill="#0f172a" />
    <g stroke="#334155" stroke-width="1">
      <line x1="0" y1="30" x2="180" y2="30" />
      <line x1="0" y1="60" x2="180" y2="60" />
      <line x1="0" y1="90" x2="180" y2="90" />
      <line x1="45" y1="0" x2="45" y2="120" />
      <line x1="90" y1="0" x2="90" y2="120" />
      <line x1="135" y1="0" x2="135" y2="120" />
    </g>
    <circle
      cx="90"
      cy="60"
      r="40"
      fill="none"
      stroke="#1e3a5f"
      stroke-width="1.5"
      stroke-dasharray="4 4"
    />
    <text x="90" y="14" text-anchor="middle" fill="#94a3b8" font-size="10"
      >N</text
    >

    {#if hasPosition}
      <g transform={`translate(90 60) rotate(${headingDeg})`}>
        <polygon points="0,-16 9,10 0,5 -9,10" fill="#38bdf8" />
        <circle cx="0" cy="0" r="3.5" fill="#ffffff" />
      </g>
    {:else}
      <text x="90" y="64" text-anchor="middle" fill="#94a3b8" font-size="11">
        現在地未受信
      </text>
    {/if}
  </svg>

  <div class="small-text muted tabular metrics-row">
    {#if hasPosition}
      <span>
        X:{posX.toFixed(1)} / Z:{posZ.toFixed(1)} ({cardinal}
        {headingDeg.toFixed(0)}°)
      </span>
      <span>速度: {speedLabel}</span>
    {:else}
      <span>OSC 受信で方位・位置・速度を表示</span>
    {/if}
  </div>
</div>

<style>
  .compact-row {
    align-items: center;
    gap: 0.35rem;
  }

  .metrics-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem 0.65rem;
    justify-content: space-between;
  }

  .minimap-card {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .minimap-svg {
    display: block;
    inline-size: 100%;
    max-block-size: 8.5rem;
  }

  .muted {
    opacity: 0.78;
  }

  .tabular {
    font-family: var(--font-mono);
    font-feature-settings:
      "calt" 1,
      "tnum" 1;
    font-variant-numeric: tabular-nums;
  }
</style>
