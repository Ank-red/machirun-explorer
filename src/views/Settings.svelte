<!-- 共通設定ダイアログ（テンプレート・フォルダ・OSC 受信・VR オーバーレイ・ソフトウェア情報） -->
<script lang="ts">
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type { SettingsCategoryItem } from "aquarim";
  import {
    AboutPanel,
    Accordion,
    Button,
    Callout,
    Card,
    IconButton,
    SettingsDialog,
    TextInput,
    UpdatePanel,
  } from "aquarim/svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type {
    AvailableUpdateInfo,
    CoexistenceMode,
    MountPreset,
    OscConfig,
    OscRelayRole,
    PanelPlacement,
    Pose,
    ReportTemplateSettings,
    UpdateChannel,
    UpdateProgressEvent,
    VrOverlayConfig,
    VrOverlayStatus,
  } from "../core/types.ts";
  import type { InfoState } from "../states/infoState.svelte.ts";
  import SettingsOscCard from "./SettingsOscCard.svelte";
  import SettingsVrOverlayCard from "./SettingsVrOverlayCard.svelte";

  const APP_ICON_URL = `${import.meta.env.BASE_URL}icon.svg`;

  const SETTINGS_CATEGORIES: readonly SettingsCategoryItem[] = IS_TAURI
    ? [
        {
          id: "template",
          label: "報告書テンプレート・フォルダ",
          icon: "article",
          description: "公文書 PDF 様式と保存・監視先フォルダ",
        },
        {
          id: "osc",
          label: "OSC 受信",
          icon: "my_location",
          description: "VRChat 座標の読取専用受信",
        },
        {
          id: "vr",
          label: "VR オーバーレイ",
          icon: "vrpano",
          description: "SteamVR パネル表示と装着位置",
        },
        {
          id: "about",
          label: "ソフトウェア情報",
          icon: "info",
          description: "更新確認・ライセンス・更新履歴・ガイド",
        },
      ]
    : [
        {
          id: "template",
          label: "報告書テンプレート",
          icon: "article",
          description: "公文書 PDF 様式と出力表記",
        },
        {
          id: "about",
          label: "ソフトウェア情報",
          icon: "info",
          description: "ライセンス・更新履歴・ガイド",
        },
      ];

  let {
    open = $bindable(false),
    activeCategoryId = $bindable("template"),
    info,
    availableUpdate = $bindable<AvailableUpdateInfo | null>(null),
    availableMajorUpdate = $bindable<AvailableUpdateInfo | null>(null),
    isUpdating = false,
    updateProgress = 0,
    updateProgressEvent = null,
    isBusy = false,
    isMonitoring = false,
    template = $bindable(),
    reportsBaseDir = $bindable(""),
    watchDir = $bindable(""),
    oscConfig = $bindable(),
    vrOverlayConfig = $bindable(),
    vrOverlayStatus,
    vrPreviewDataUrl = "",
    isVrOverlayBusy = false,
    isVrRenderingPreview = false,
    isVrOverlayRunning = false,
    isSteamVrConnected = false,
    vrStatusBadgeLabel = "停止中",
    hasVrExternalConflicts = false,
    isOscListening = false,
    oscBoundPort = null,
    oscRelayRole = "stopped",
    oscRelayRoleLabel = "停止中",
    isTogglingOsc = false,
    hasPose = false,
    latestPose = null,
    positionSnapshot = null,
    surveyMode = false,
    oscStatusLabel = "OSC 停止中",
    lastPoseTimeLabel = "未受信",
    poseXLabel = "--",
    poseYLabel = "--",
    poseZLabel = "--",
    poseRxLabel = "--",
    poseRyLabel = "--",
    poseRzLabel = "--",
    errorMessage = "",
    onsavetemplate,
    onresettemplate,
    onsavesettings,
    onopendir,
    ontoggleosc,
    onapplyoscconfig,
    ontogglevroverlay,
    onselectvrmountpreset,
    onselectvrcoexistencemode,
    onselectvrplacement,
    onapplyvroverlayconfig,
    onresetvroffset,
    onswitchvrpeer,
    onrefreshvrpreview,
    onupdate,
    onmajorupdate,
    onclearerror,
  }: {
    open?: boolean;
    activeCategoryId?: string;
    info: InfoState;
    availableUpdate?: AvailableUpdateInfo | null;
    availableMajorUpdate?: AvailableUpdateInfo | null;
    isUpdating?: boolean;
    updateProgress?: number;
    updateProgressEvent?: UpdateProgressEvent | null;
    isBusy?: boolean;
    isMonitoring: boolean;
    template: ReportTemplateSettings;
    reportsBaseDir: string;
    watchDir: string;
    oscConfig: OscConfig;
    vrOverlayConfig: VrOverlayConfig;
    vrOverlayStatus: VrOverlayStatus;
    vrPreviewDataUrl: string;
    isVrOverlayBusy: boolean;
    isVrRenderingPreview: boolean;
    isVrOverlayRunning: boolean;
    isSteamVrConnected: boolean;
    vrStatusBadgeLabel: string;
    hasVrExternalConflicts: boolean;
    isOscListening: boolean;
    oscBoundPort?: number | null;
    oscRelayRole?: OscRelayRole;
    oscRelayRoleLabel?: string;
    isTogglingOsc: boolean;
    hasPose: boolean;
    latestPose: Pose | null;
    positionSnapshot?: PositionSnapshot | null;
    surveyMode: boolean;
    oscStatusLabel: string;
    lastPoseTimeLabel: string;
    poseXLabel: string;
    poseYLabel: string;
    poseZLabel: string;
    poseRxLabel: string;
    poseRyLabel: string;
    poseRzLabel: string;
    errorMessage: string;
    onsavetemplate: (silent?: boolean) => void;
    onresettemplate: () => void;
    onsavesettings: () => void;
    onopendir: (path: string) => void;
    ontoggleosc: (enabled: boolean) => void;
    onapplyoscconfig: () => void;
    ontogglevroverlay: () => void;
    onselectvrmountpreset: (preset: MountPreset) => void;
    onselectvrcoexistencemode: (mode: CoexistenceMode) => void;
    onselectvrplacement: (placement: PanelPlacement) => void;
    onapplyvroverlayconfig: () => void;
    onresetvroffset: () => void;
    onswitchvrpeer: (appId: string) => void;
    onrefreshvrpreview: () => void;
    onupdate?: () => void;
    onmajorupdate?: () => void;
    onclearerror: () => void;
  } = $props();

  const downloadBytesLabel = $derived(
    info.formatDownloadBytes(updateProgressEvent),
  );

  function delegateExternalLinks(node: HTMLElement): () => void {
    const handleClick = (event: MouseEvent): void => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      const anchor = target.closest("a[href]");
      if (!(anchor instanceof HTMLAnchorElement)) return;
      const href = anchor.getAttribute("href")?.trim() ?? "";
      if (/^https?:\/\//i.test(href)) {
        event.preventDefault();
        void info.openExternalUrl(href);
      }
    };
    node.addEventListener("click", handleClick);
    return () => {
      node.removeEventListener("click", handleClick);
    };
  }
</script>

<SettingsDialog
  bind:open
  bind:activeCategoryId
  categories={SETTINGS_CATEGORIES}
  title="設定"
  dismissible={!isUpdating}
>
  {#snippet panel(category)}
    {#if errorMessage && category.id !== "about"}
      <Callout tone="error" title="エラー">
        {#snippet actions()}
          <IconButton
            icon="close"
            size="sm"
            ariaLabel="エラーを閉じる"
            onclick={onclearerror}
          />
        {/snippet}
        {errorMessage}
      </Callout>
    {/if}

    {#if category.id === "template"}
      <div class="aq-stack aq-gap-4">
        <Card
          headingLevel={3}
          title="公文書 PDF テンプレート"
          subtitle="組織名・宛先名・文書表題・受付印ラベルを設定し、PDF 生成と Discord テキスト出力に反映します"
          icon="article"
        >
          {#snippet headerActions()}
            <Button
              variant="outlined"
              size="sm"
              icon="restart_alt"
              onclick={onresettemplate}
            >
              既定に戻す
            </Button>
          {/snippet}

          <form
            class="aq-stack aq-gap-3"
            onsubmit={(e) => {
              e.preventDefault();
              onsavetemplate(false);
            }}
          >
            <div class="template-grid">
              <TextInput
                bind:value={template.organizationName}
                maxlength={64}
                label="組織名（任意）"
                onchange={() => onsavetemplate(true)}
              />

              <TextInput
                bind:value={template.recipientTitle}
                maxlength={64}
                label="宛先名・役職（任意）"
                onchange={() => onsavetemplate(true)}
              />

              <TextInput
                bind:value={template.documentTitle}
                maxlength={40}
                label="文書表題（既定: 現地調査報告書）"
                onchange={() => onsavetemplate(true)}
              />

              <TextInput
                bind:value={template.footerName}
                maxlength={48}
                label="フッター表記（既定: Machirun Explorer）"
                onchange={() => onsavetemplate(true)}
              />

              <TextInput
                bind:value={template.stampTop}
                maxlength={6}
                label="受付印ラベル・上段（空欄可）"
                onchange={() => onsavetemplate(true)}
              />

              <TextInput
                bind:value={template.stampBottom}
                maxlength={6}
                label="受付印ラベル・下段（上下空欄で非表示）"
                onchange={() => onsavetemplate(true)}
              />
            </div>

            <div class="aq-cluster">
              <Button type="submit" variant="filled" size="sm" icon="save">
                テンプレートを保存
              </Button>
            </div>
          </form>
        </Card>

        {#if IS_TAURI}
          <Card headingLevel={3} title="フォルダ設定" icon="folder">
            <div class="aq-stack aq-gap-3">
              <div class="path-row">
                <div class="path-input-grow">
                  <TextInput
                    bind:value={reportsBaseDir}
                    label="報告書控え保存先フォルダ"
                    disabled={isBusy}
                    onchange={onsavesettings}
                  />
                </div>
                <Button
                  variant="outlined"
                  size="sm"
                  icon="folder_open"
                  disabled={!reportsBaseDir}
                  onclick={() => onopendir(reportsBaseDir)}
                >
                  開く
                </Button>
              </div>

              <div class="path-row">
                <div class="path-input-grow">
                  <TextInput
                    bind:value={watchDir}
                    label="VRChat スクリーンショット監視フォルダ"
                    disabled={isMonitoring || isBusy}
                    onchange={onsavesettings}
                  />
                </div>
                <Button
                  variant="outlined"
                  size="sm"
                  icon="folder_open"
                  disabled={!watchDir}
                  onclick={() => onopendir(watchDir)}
                >
                  開く
                </Button>
              </div>
            </div>
          </Card>
        {/if}
      </div>
    {:else if category.id === "osc" && IS_TAURI}
      <SettingsOscCard
        bind:oscConfig
        {isOscListening}
        {oscBoundPort}
        {oscRelayRole}
        {oscRelayRoleLabel}
        {isTogglingOsc}
        {hasPose}
        {oscStatusLabel}
        {lastPoseTimeLabel}
        {poseXLabel}
        {poseYLabel}
        {poseZLabel}
        {poseRxLabel}
        {poseRyLabel}
        {poseRzLabel}
        {ontoggleosc}
        {onapplyoscconfig}
      />
    {:else if category.id === "vr" && IS_TAURI}
      <SettingsVrOverlayCard
        bind:config={vrOverlayConfig}
        status={vrOverlayStatus}
        previewDataUrl={vrPreviewDataUrl}
        {latestPose}
        {positionSnapshot}
        {surveyMode}
        isBusy={isVrOverlayBusy}
        isRenderingPreview={isVrRenderingPreview}
        isRunning={isVrOverlayRunning}
        {isSteamVrConnected}
        statusBadgeLabel={vrStatusBadgeLabel}
        hasExternalConflicts={hasVrExternalConflicts}
        ontogglerunning={ontogglevroverlay}
        onselectmountpreset={onselectvrmountpreset}
        onselectcoexistencemode={onselectvrcoexistencemode}
        onselectplacement={onselectvrplacement}
        onapplyconfig={onapplyvroverlayconfig}
        onresetoffset={onresetvroffset}
        onswitchpeer={onswitchvrpeer}
        onrefreshpreview={onrefreshvrpreview}
      />
    {:else if category.id === "about"}
      <div class="aq-stack aq-gap-4" {@attach delegateExternalLinks}>
        <AboutPanel
          appName={info.title}
          version={info.version}
          description={info.description}
          license={info.license}
          licenseUrl="https://www.gnu.org/licenses/gpl-3.0.html"
          author={info.authorName}
          authorUrl={info.authorUrl}
          repositoryUrl={info.repositoryUrl}
          repositoryLabel="GitHub リポジトリ"
          iconSrc={APP_ICON_URL}
          iconAlt={info.title}
          licenses={info.aboutLicenses}
          releases={info.aboutReleases}
        >
          {#snippet extraSection()}
            <div class="aq-cluster">
              {#if info.issuesUrl}
                <Button
                  variant="outlined"
                  size="sm"
                  icon="bug_report"
                  onclick={() => void info.openExternalUrl(info.issuesUrl)}
                >
                  不具合報告・要望 (Issues)
                </Button>
              {/if}
              {#if info.homepageUrl && info.homepageUrl !== info.repositoryUrl}
                <Button
                  variant="outlined"
                  size="sm"
                  icon="public"
                  onclick={() => void info.openExternalUrl(info.homepageUrl)}
                >
                  配布案内ページ
                </Button>
              {/if}
            </div>

            <UpdatePanel
              currentVersion={info.version}
              channel={info.updateChannel}
              channels={info.channelOptions}
              isSupported={IS_TAURI}
              isChecking={info.isCheckingUpdate}
              {isUpdating}
              progressPercent={updateProgress}
              progressDetail={downloadBytesLabel || undefined}
              {availableUpdate}
              {availableMajorUpdate}
              errorMessage={info.updateErrorMessage || undefined}
              statusMessage={info.updateStatusMessage || undefined}
              unsupportedMessage="自動アップデートはデスクトップアプリ版で利用できます。"
              onChannelChange={(next) => {
                const ch: UpdateChannel =
                  next === "pre-release" ? "pre-release" : "stable";
                if (info.updateChannel !== ch) {
                  void info.changeChannel(
                    ch,
                    (summary) => {
                      availableUpdate = summary.sameMajor;
                      availableMajorUpdate = summary.majorUpgrade;
                    },
                    isUpdating,
                  );
                }
              }}
              onCheck={() =>
                void info.checkUpdate((summary) => {
                  availableUpdate = summary.sameMajor;
                  availableMajorUpdate = summary.majorUpgrade;
                }, isUpdating)}
              onInstall={(scope) => {
                if (scope === "major") {
                  onmajorupdate?.();
                } else {
                  onupdate?.();
                }
              }}
            />
          {/snippet}
        </AboutPanel>

        {#if info.readmeHtml}
          <Accordion title="使い方・概要ガイド" icon="menu_book">
            <div class="readme-content">
              {@html info.readmeHtml}
            </div>
          </Accordion>
        {/if}
      </div>
    {/if}
  {/snippet}
</SettingsDialog>

<style>
  .path-input-grow {
    flex: 1 1 14rem;
    min-inline-size: 0;
  }

  .path-row {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--aq-space-2);
  }

  .readme-content {
    line-height: 1.65;
    overflow-wrap: anywhere;
  }

  .readme-content :global(h1),
  .readme-content :global(h2),
  .readme-content :global(h3),
  .readme-content :global(h4) {
    margin: 1rem 0 0.45rem;
    font-weight: 700;
    line-height: 1.35;
  }

  .readme-content :global(h1) {
    margin-block-start: 0;
    font-size: 1.15rem;
  }

  .readme-content :global(h2) {
    padding-block-end: 0.2rem;
    font-size: 1rem;
    border-block-end: 1px solid var(--outline-variant);
  }

  .readme-content :global(img) {
    display: block;
    max-inline-size: 100%;
    block-size: auto;
    margin-block: 0.65rem;
    border-radius: var(--aq-radius-sm);
  }

  .readme-content :global(pre) {
    padding: 0.75rem 0.9rem;
    overflow-x: auto;
    background-color: var(--surface-container-high);
    border-radius: var(--aq-radius-sm);
  }

  .readme-content :global(table) {
    display: block;
    max-inline-size: 100%;
    margin-block: 0.65rem;
    overflow-x: auto;
    border-collapse: collapse;
  }

  .readme-content :global(th),
  .readme-content :global(td) {
    padding: 0.35rem 0.6rem;
    text-align: start;
    border: 1px solid var(--outline-variant);
  }

  .template-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--aq-space-3);
  }

  @media (max-width: 640px) {
    .template-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
