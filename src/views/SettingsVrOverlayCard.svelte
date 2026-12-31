<!-- 簡略 VR オーバーレイ設定カード（調査モード切替ボタン＋現在地周辺ミニマップ構成） -->
<script lang="ts">
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type { RadioOption, SegmentedItem, ToneRole } from "aquarim";
  import {
    Accordion,
    Badge,
    Button,
    Card,
    Chip,
    NumberInput,
    RadioGroup,
    SegmentedButton,
  } from "aquarim/svelte";
  import type {
    CoexistenceMode,
    MountPreset,
    PanelPlacement,
    Pose,
    VrOverlayConfig,
    VrOverlayStatus,
  } from "../core/types.ts";
  import { VrOverlayService } from "../core/vrOverlay.ts";
  import SettingsVrMinimapPreview from "./SettingsVrMinimapPreview.svelte";

  const MOUNT_PRESET_OPTIONS: readonly RadioOption<MountPreset>[] = [
    {
      value: "leftInnerWrist",
      label: "左手首・内側",
      description: "標準腕時計スタイル",
    },
    {
      value: "leftForearm",
      label: "左前腕・肘寄り",
      description: "他アプリ退避",
    },
    {
      value: "leftBackHand",
      label: "左手・甲側",
      description: "手の甲に配置",
    },
    {
      value: "rightInnerWrist",
      label: "右手首・内側",
      description: "左手で操作",
    },
  ];

  const PLACEMENT_OPTIONS: readonly RadioOption<PanelPlacement>[] = [
    {
      value: "wrist",
      label: "手首",
      description: "腕を顔へ向けた時に表示",
    },
    {
      value: "headLocked",
      label: "視界に固定",
      description: "両手がふさがる時向け",
    },
  ];

  const COEXISTENCE_OPTIONS: readonly SegmentedItem<CoexistenceMode>[] = [
    { value: "exclusiveTab", label: "タブ切替（排他）", icon: "tab" },
    { value: "stackedOffset", label: "肘側並列表示", icon: "view_agenda" },
  ];

  let {
    config = $bindable(),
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
    ontogglerunning: () => void;
    onselectmountpreset: (preset: MountPreset) => void;
    onselectcoexistencemode: (mode: CoexistenceMode) => void;
    onselectplacement: (placement: PanelPlacement) => void;
    onapplyconfig: () => void;
    onresetoffset: () => void;
    onswitchpeer: (appId: string) => void;
    onrefreshpreview: () => void;
  } = $props();

  const statusTone = $derived.by<ToneRole>(() => {
    if (!isRunning) return "neutral";
    return isSteamVrConnected ? "primary" : "secondary";
  });

  const effectiveMountLabel = $derived(
    VrOverlayService.mountPresetLabel(
      status.effectiveMountPreset ?? status.mountPreset,
    ),
  );

  function isMountPreset(val: string): val is MountPreset {
    return (
      val === "leftInnerWrist" ||
      val === "leftForearm" ||
      val === "leftBackHand" ||
      val === "rightInnerWrist"
    );
  }

  function handlePlacementChange(val: string): void {
    const next: PanelPlacement = val === "headLocked" ? "headLocked" : "wrist";
    onselectplacement(next);
  }

  function handleMountPresetChange(val: string): void {
    if (isMountPreset(val)) {
      onselectmountpreset(val);
    }
  }

  function handleCoexistenceChange(val: string): void {
    const next: CoexistenceMode =
      val === "stackedOffset" ? "stackedOffset" : "exclusiveTab";
    onselectcoexistencemode(next);
  }
</script>

<div class="aq-stack aq-gap-4">
  <Card
    headingLevel={3}
    title="簡略 VR オーバーレイ"
    subtitle="VR パネルは「調査中モード ON/OFF 切替ボタン」と「現在地周辺ミニマップ情報」のみの簡潔構成です。"
    icon="vrpano"
  >
    {#snippet headerActions()}
      <div class="aq-cluster header-actions">
        <Badge value={statusBadgeLabel} tone={statusTone} />
        <Button
          variant="filled"
          size="sm"
          tone={isRunning ? "error" : "primary"}
          icon={isRunning ? "stop_circle" : "play_arrow"}
          loading={isBusy}
          disabled={isBusy}
          onclick={ontogglerunning}
        >
          {isRunning ? "オーバーレイ停止" : "オーバーレイ開始"}
        </Button>
      </div>
    {/snippet}

    <div class="overlay-layout">
      <div class="aq-stack aq-gap-3 preview-column">
        <div class="preview-frame">
          {#if previewDataUrl}
            <img
              src={previewDataUrl}
              alt="VR オーバーレイ現在表示プレビュー"
              class="preview-image"
            />
          {:else}
            <div class="aq-muted preview-placeholder">プレビュー待機中</div>
          {/if}
        </div>

        <div class="preview-footer">
          <span
            class="aq-muted aq-truncate backend-label"
            title={status.backendName}
          >
            {status.backendName}
          </span>
          <Button
            variant="outlined"
            size="sm"
            icon="refresh"
            disabled={isRenderingPreview}
            onclick={onrefreshpreview}
          >
            更新
          </Button>
        </div>

        <SettingsVrMinimapPreview
          {latestPose}
          {positionSnapshot}
          {surveyMode}
        />

        {#if status.peers.length >= 2}
          <div class="peers-box">
            <strong class="peers-title">同一手の対応アプリ</strong>
            <div class="aq-cluster">
              {#each status.peers as peer (peer.appId)}
                <Chip
                  label={peer.shortLabel}
                  selected={status.activePeerId === peer.appId}
                  onclick={() => onswitchpeer(peer.appId)}
                />
              {/each}
            </div>
          </div>
        {/if}

        {#if hasExternalConflicts}
          <div class="aq-muted conflict-note">
            実効装着位置: <strong>{effectiveMountLabel}</strong>
          </div>
        {/if}
      </div>

      <div class="aq-stack aq-gap-4 controls-column">
        <RadioGroup
          value={config.placement}
          options={PLACEMENT_OPTIONS}
          variant="card"
          orientation="horizontal"
          label="パネルの置き場所"
          disabled={isBusy}
          onchange={handlePlacementChange}
        />

        {#if config.placement === "wrist"}
          <RadioGroup
            value={config.mountPreset}
            options={MOUNT_PRESET_OPTIONS}
            variant="card"
            label="装着位置プリセット"
            disabled={isBusy}
            onchange={handleMountPresetChange}
          />

          <SegmentedButton
            value={config.coexistenceMode}
            options={COEXISTENCE_OPTIONS}
            label="複数アプリ競合時の表示方式"
            disabled={isBusy}
            onchange={handleCoexistenceChange}
          />
        {/if}

        <Accordion title="詳細設定（サイズ・不透明度）" icon="tune">
          <form
            class="aq-stack aq-gap-3"
            onsubmit={(e) => {
              e.preventDefault();
              onapplyconfig();
            }}
          >
            <div class="tune-grid">
              <NumberInput
                bind:value={config.widthM}
                min={0.08}
                max={0.35}
                step={0.005}
                unit="m"
                label="パネル横幅"
                disabled={isBusy}
                onchange={() => onapplyconfig()}
              />

              <NumberInput
                bind:value={config.alpha}
                min={0.2}
                max={1.0}
                step={0.05}
                label="不透明度 (0.2〜1.0)"
                disabled={isBusy}
                onchange={() => onapplyconfig()}
              />
            </div>

            <div class="aq-cluster">
              <Button
                type="submit"
                variant="filled"
                size="sm"
                icon="check"
                disabled={isBusy}
              >
                反映
              </Button>
              <Button
                variant="outlined"
                size="sm"
                icon="restart_alt"
                disabled={isBusy}
                onclick={onresetoffset}
              >
                微調整リセット
              </Button>
            </div>
          </form>
        </Accordion>
      </div>
    </div>
  </Card>
</div>

<style>
  .backend-label {
    flex: 1 1 auto;
    font-size: 0.78rem;
  }

  .conflict-note {
    font-size: 0.8rem;
  }

  .controls-column {
    min-inline-size: 0;
  }

  .header-actions {
    align-items: center;
  }

  .overlay-layout {
    display: grid;
    grid-template-columns: 15.5rem minmax(0, 1fr);
    gap: var(--aq-space-4);
  }

  .peers-box {
    display: flex;
    flex-direction: column;
    gap: var(--aq-space-2);
    padding: var(--aq-space-2) var(--aq-space-3);
    background-color: var(--surface-container-low);
    border-radius: var(--aq-radius-sm);
  }

  .peers-title {
    font-size: 0.8rem;
  }

  .preview-column {
    min-inline-size: 0;
  }

  .preview-footer {
    display: flex;
    align-items: center;
    gap: var(--aq-space-2);
  }

  .preview-frame {
    display: flex;
    justify-content: center;
    align-items: center;
    aspect-ratio: 4 / 5;
    padding: var(--aq-space-2);
    overflow: hidden;
    background-color: var(--surface-container-low);
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-md);
  }

  .preview-image {
    inline-size: 100%;
    block-size: 100%;
    object-fit: contain;
  }

  .preview-placeholder {
    padding: var(--aq-space-4);
    font-size: 0.84rem;
    text-align: center;
  }

  .tune-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--aq-space-3);
  }

  @media (max-width: 760px) {
    .overlay-layout {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (max-width: 520px) {
    .tune-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
