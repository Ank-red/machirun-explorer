<!-- ローカルループバック OSC Read-Only 受信設定カード -->
<script lang="ts">
  import type { SegmentedItem, ToneRole } from "aquarim";
  import {
    Accordion,
    Badge,
    Button,
    Card,
    NumberInput,
    SegmentedButton,
    Switch,
    TextInput,
  } from "aquarim/svelte";
  import type { OscBindMode, OscConfig, OscRelayRole } from "../core/types.ts";

  const OSC_MODE_OPTIONS: readonly SegmentedItem<OscBindMode>[] = [
    { value: "auto", label: "自動（空きポート）" },
    { value: "manual", label: "固定ポート共有" },
  ];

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
    ontoggleosc: (enabled: boolean) => void;
    onapplyoscconfig: () => void;
  } = $props();

  const effectiveMode = $derived<OscBindMode>(
    oscConfig.mode === "manual" ? "manual" : "auto",
  );

  const statusTone = $derived.by<ToneRole>(() => {
    if (oscRelayRole === "conflict") return "error";
    if (!isOscListening) return "neutral";
    return hasPose ? "primary" : "secondary";
  });

  const relayTone = $derived.by<ToneRole>(() => {
    if (oscRelayRole === "conflict") return "error";
    if (oscRelayRole === "oscquery") return "primary";
    if (oscRelayRole === "follower") return "secondary";
    return "neutral";
  });

  const endpointText = $derived.by(() => {
    if (isOscListening && oscBoundPort) {
      return `${oscConfig.host}:${oscBoundPort}`;
    }
    if (effectiveMode === "auto") {
      return `${oscConfig.host}:自動 (OSCQuery)`;
    }
    return `${oscConfig.host}:${oscConfig.recvPort}`;
  });

  const poseCells = $derived([
    { label: "X", value: poseXLabel, primary: true },
    { label: "Y", value: poseYLabel, primary: true },
    { label: "Z", value: poseZLabel, primary: true },
    { label: "RX", value: poseRxLabel, primary: false },
    { label: "RY", value: poseRyLabel, primary: false },
    { label: "RZ", value: poseRzLabel, primary: false },
  ]);

  function handleSelectMode(value: string): void {
    oscConfig.mode = value === "manual" ? "manual" : "auto";
    onapplyoscconfig();
  }
</script>

<div class="aq-stack aq-gap-4">
  <Card
    headingLevel={3}
    title="OSC 受信設定（Read-Only）"
    subtitle="ループバック限定（127.0.0.1 / ::1）で /usercamera/Pose を受信専用で取得します。受信座標はメモリ上のみに保持され、PDF・JSON・Discord テキストには記載されません。"
    icon="my_location"
  >
    {#snippet headerActions()}
      <Badge value={oscStatusLabel} tone={statusTone} />
    {/snippet}

    <div class="aq-stack aq-gap-3">
      <Switch
        checked={isOscListening}
        disabled={isTogglingOsc}
        label="OSC 受信を有効にする"
        onchange={(checked) => ontoggleosc(checked)}
      />

      <div class="pose-grid">
        {#each poseCells as cell (cell.label)}
          <div class="pose-cell">
            <span class="aq-muted pose-label">{cell.label}</span>
            <span class={cell.primary ? "pose-value is-bold" : "pose-value"}>
              {cell.value}
            </span>
          </div>
        {/each}
      </div>

      <div class="aq-cluster meta-row">
        <span class="aq-muted meta-text">
          受信先: <code>{endpointText}</code>
        </span>
        <Badge value={`方式: ${oscRelayRoleLabel}`} tone={relayTone} />
        <span class="aq-muted meta-text">
          最終受信: <code>{lastPoseTimeLabel}</code>
        </span>
      </div>
    </div>
  </Card>

  <Accordion title="OSC 接続設定" icon="tune">
    <div class="aq-stack aq-gap-3">
      <SegmentedButton
        value={effectiveMode}
        options={OSC_MODE_OPTIONS}
        label="ポート割当方式"
        description={effectiveMode === "auto"
          ? "OSCQuery により空きポートを自動割当し、9001 番ポートの競合を回避します。"
          : "指定した固定ポートで待ち受け、対応アプリ間で座標を共有中継します。"}
        disabled={isTogglingOsc}
        onchange={handleSelectMode}
      />

      <form
        class="config-grid"
        onsubmit={(e) => {
          e.preventDefault();
          onapplyoscconfig();
        }}
      >
        <TextInput
          bind:value={oscConfig.host}
          label="ホスト（127.0.0.1 / ::1）"
          disabled={isTogglingOsc}
        />

        <NumberInput
          bind:value={oscConfig.recvPort}
          min={1}
          max={65535}
          step={1}
          label={effectiveMode === "auto"
            ? "フォールバックポート"
            : "受信ポート"}
          disabled={isTogglingOsc}
        />

        <Button
          type="submit"
          variant="outlined"
          icon="check"
          disabled={isTogglingOsc}
        >
          適用
        </Button>
      </form>
    </div>
  </Accordion>
</div>

<style>
  .config-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr) auto;
    align-items: end;
    gap: var(--aq-space-3);
  }

  .meta-row {
    justify-content: space-between;
    align-items: center;
  }

  .meta-text {
    font-size: 0.8rem;
  }

  .pose-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.15rem;
    min-inline-size: 0;
    padding: var(--aq-space-2);
    background-color: var(--surface-container-low);
    border-radius: var(--aq-radius-sm);
  }

  .pose-grid {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--aq-space-2);
  }

  .pose-label {
    font-size: 0.75rem;
  }

  .pose-value {
    max-inline-size: 100%;
    overflow: hidden;
    font-family: var(--aq-font-mono);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pose-value.is-bold {
    font-weight: 700;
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
