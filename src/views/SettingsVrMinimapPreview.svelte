<!-- 現在地周辺ミニマップ 2D プレビュー（VR オーバーレイ設定欄補助表示） -->
<script lang="ts">
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import { Badge } from "aquarim/svelte";
  import { compassLabelFromYaw, formatSpeedLabel } from "../core/mapData.ts";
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

<div class="minimap-card">
  <div class="header-row">
    <strong class="title-text">現在地周辺ミニマップ</strong>
    <div class="aq-cluster">
      {#if isCalibrated}
        <Badge value="自動補正済" tone="secondary" />
      {/if}
      <Badge
        value={surveyMode ? "調査中" : "待機"}
        tone={surveyMode ? "primary" : "neutral"}
      />
    </div>
  </div>

  <svg
    viewBox="0 0 180 120"
    class="minimap-svg"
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
    <text x="90" y="14" text-anchor="middle" fill="#94a3b8" font-size="10">
      N
    </text>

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

  <div class="aq-muted mono-data metrics-row">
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
  .header-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--aq-space-2);
  }

  .metrics-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.2rem 0.65rem;
    font-size: 0.76rem;
  }

  .minimap-card {
    display: flex;
    flex-direction: column;
    gap: var(--aq-space-2);
    padding: var(--aq-space-2) var(--aq-space-3);
    background-color: var(--surface-container-low);
    border-radius: var(--aq-radius-sm);
  }

  .minimap-svg {
    display: block;
    inline-size: 100%;
    max-block-size: 8.5rem;
    border-radius: var(--aq-radius-xs);
  }

  .title-text {
    font-size: 0.8rem;
  }
</style>
