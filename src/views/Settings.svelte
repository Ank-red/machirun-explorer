<!-- 共通設定ダイアログ（テンプレート・フォルダ・OSC 受信・VR オーバーレイ・ソフトウェア情報） -->
<script lang="ts">
  import {
    SettingsAboutPanel,
    SettingsDialog,
  } from "@ankred/toolkit-ui/svelte";
  import UpdatePanel from "../components/UpdatePanel.svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import SettingsOscCard from "./SettingsOscCard.svelte";
  import SettingsVrOverlayCard from "./SettingsVrOverlayCard.svelte";
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type { SettingsCategoryItem } from "@ankred/toolkit-ui/types";
  import type { InfoState } from "../states/infoState.svelte.ts";
  import type {
    AvailableUpdateInfo,
    CoexistenceMode,
    MountPreset,
    OscConfig,
    OscRelayRole,
    PanelPlacement,
    Pose,
    ReportTemplateSettings,
    UpdateProgressEvent,
    VrOverlayConfig,
    VrOverlayStatus,
  } from "../core/types.ts";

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
    vrOpenvrDllPathInput = $bindable(""),
    vrDiagnosticsLogPathInput = $bindable(""),
    vrOverlayStatus,
    vrPreviewDataUrl = "",
    isVrOverlayBusy = false,
    isVrRenderingPreview = false,
    isVrOverlayRunning = false,
    isSteamVrConnected = false,
    vrStatusBadgeLabel = "停止中",
    hasVrExternalConflicts = false,
    isOscListening = false,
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
    vrOpenvrDllPathInput: string;
    vrDiagnosticsLogPathInput: string;
    vrOverlayStatus: VrOverlayStatus;
    vrPreviewDataUrl: string;
    isVrOverlayBusy: boolean;
    isVrRenderingPreview: boolean;
    isVrOverlayRunning: boolean;
    isSteamVrConnected: boolean;
    vrStatusBadgeLabel: string;
    hasVrExternalConflicts: boolean;
    isOscListening: boolean;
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
    onsavetemplate: () => void;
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
>
  {#snippet panel(category)}
    {#if errorMessage && category.id !== "about"}
      <div class="error-container round row error-banner">
        <i>error</i>
        <span class="max small-text">{errorMessage}</span>
        <button
          type="button"
          class="circle transparent small"
          aria-label="エラーを閉じる"
          onclick={onclearerror}
        >
          <i>close</i>
        </button>
      </div>
    {/if}

    {#if category.id === "template"}
      <section class="panel-stack" aria-label="公文書 PDF テンプレート設定">
        <div class="row wrap section-toolbar">
          <p class="small-text muted max no-margin">
            任意の組織名・宛先名・文書表題・受付印ラベルを設定できます。設定は保存され、PDF
            生成と Discord テキスト出力に反映されます。
          </p>
          <button type="button" class="border small" onclick={onresettemplate}>
            <i>restart_alt</i>
            <span>既定に戻す</span>
          </button>
        </div>

        <form
          class="template-form"
          onsubmit={(e) => {
            e.preventDefault();
            onsavetemplate();
          }}
        >
          <div class="template-grid">
            <div class="field label border small no-margin">
              <input
                id="tpl-org-name"
                type="text"
                maxlength="64"
                bind:value={template.organizationName}
                onchange={onsavetemplate}
              />
              <label for="tpl-org-name">組織名（任意）</label>
            </div>

            <div class="field label border small no-margin">
              <input
                id="tpl-recipient"
                type="text"
                maxlength="64"
                bind:value={template.recipientTitle}
                onchange={onsavetemplate}
              />
              <label for="tpl-recipient">宛先名・役職（任意）</label>
            </div>

            <div class="field label border small no-margin">
              <input
                id="tpl-doc-title"
                type="text"
                maxlength="40"
                bind:value={template.documentTitle}
                onchange={onsavetemplate}
              />
              <label for="tpl-doc-title">文書表題（既定: 現地調査報告書）</label
              >
            </div>

            <div class="field label border small no-margin">
              <input
                id="tpl-footer-name"
                type="text"
                maxlength="48"
                bind:value={template.footerName}
                onchange={onsavetemplate}
              />
              <label for="tpl-footer-name"
                >フッター表記（既定: Machirun Explorer）</label
              >
            </div>

            <div class="field label border small no-margin">
              <input
                id="tpl-stamp-top"
                type="text"
                maxlength="6"
                bind:value={template.stampTop}
                onchange={onsavetemplate}
              />
              <label for="tpl-stamp-top">受付印ラベル・上段（空欄可）</label>
            </div>

            <div class="field label border small no-margin">
              <input
                id="tpl-stamp-bottom"
                type="text"
                maxlength="6"
                bind:value={template.stampBottom}
                onchange={onsavetemplate}
              />
              <label for="tpl-stamp-bottom"
                >受付印ラベル・下段（上下空欄で非表示）</label
              >
            </div>
          </div>

          <div class="row wrap">
            <button type="submit" class="primary small">
              <i>save</i>
              <span>テンプレートを保存</span>
            </button>
          </div>
        </form>
      </section>

      {#if IS_TAURI}
        <section class="panel-stack folder-section" aria-label="フォルダ設定">
          <h4 class="subsection-heading">
            <i aria-hidden="true">folder</i>
            <span>フォルダ設定</span>
          </h4>

          <div class="row wrap path-row">
            <div class="field label border small max no-margin">
              <input
                id="reports-base-dir-input"
                type="text"
                bind:value={reportsBaseDir}
                disabled={isBusy}
                onchange={onsavesettings}
              />
              <label for="reports-base-dir-input"
                >報告書控え保存先フォルダ</label
              >
            </div>
            <button
              type="button"
              class="border small"
              disabled={!reportsBaseDir}
              onclick={() => onopendir(reportsBaseDir)}
            >
              <i>folder_open</i>
              <span>開く</span>
            </button>
          </div>

          <div class="row wrap path-row">
            <div class="field label border small max no-margin">
              <input
                id="watch-dir-input"
                type="text"
                bind:value={watchDir}
                disabled={isMonitoring || isBusy}
                onchange={onsavesettings}
              />
              <label for="watch-dir-input"
                >VRChat スクリーンショット監視フォルダ</label
              >
            </div>
            <button
              type="button"
              class="border small"
              disabled={!watchDir}
              onclick={() => onopendir(watchDir)}
            >
              <i>folder_open</i>
              <span>開く</span>
            </button>
          </div>
        </section>
      {/if}
    {:else if category.id === "osc" && IS_TAURI}
      <SettingsOscCard
        embedded={true}
        bind:oscConfig
        {isOscListening}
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
        embedded={true}
        bind:config={vrOverlayConfig}
        bind:openvrDllPathInput={vrOpenvrDllPathInput}
        bind:diagnosticsLogPathInput={vrDiagnosticsLogPathInput}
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
      <div class="about-wrapper" {@attach delegateExternalLinks}>
        <SettingsAboutPanel
          appName={info.title}
          version={info.version}
          description={info.description}
          license={info.license}
          licenseUrl="https://www.gnu.org/licenses/gpl-3.0.html"
          author={info.authorName}
          authorUrl={info.authorUrl}
          repositoryUrl={info.repositoryUrl}
          repositoryLabel="GitHub"
          iconSrc={APP_ICON_URL}
          iconAlt={info.title}
          licenses={info.aboutLicenses}
          changelog={info.aboutReleases}
        >
          {#snippet updateSection()}
            {#if IS_TAURI}
              <h4 class="subsection-heading">
                <i aria-hidden="true">system_update</i>
                <span>ソフトウェア更新</span>
              </h4>
              <UpdatePanel
                {info}
                bind:availableUpdate
                bind:availableMajorUpdate
                {isUpdating}
                {updateProgress}
                {updateProgressEvent}
                {onupdate}
                {onmajorupdate}
              />
            {:else}
              <p class="small-text muted no-margin">
                自動アップデートはデスクトップアプリ版で利用できます。
              </p>
            {/if}
          {/snippet}
        </SettingsAboutPanel>

        {#if info.readmeHtml}
          <details class="readme-details border round">
            <summary class="readme-summary small-text bold">
              <i>menu_book</i>
              <span>使い方・概要ガイド</span>
            </summary>
            <div class="readme-content">
              <!-- eslint-disable-next-line svelte/no-at-html-tags -->
              {@html info.readmeHtml}
            </div>
          </details>
        {/if}
      </div>
    {/if}
  {/snippet}
</SettingsDialog>

<style>
  .about-wrapper {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    min-width: 0;
  }

  .readme-details {
    min-width: 0;
    overflow-x: auto;
  }

  .readme-summary {
    align-items: center;
    cursor: pointer;
    display: inline-flex;
    gap: 0.5rem;
    padding: 0.75rem 1rem;
    user-select: none;
  }

  .readme-content {
    line-height: 1.65;
    overflow-wrap: anywhere;
    overflow-x: auto;
    padding: 0.25rem 1rem 1rem;
  }

  .readme-content :global(h1),
  .readme-content :global(h2),
  .readme-content :global(h3),
  .readme-content :global(h4) {
    font-weight: 700;
    line-height: 1.35;
    margin: 1rem 0 0.45rem;
  }

  .readme-content :global(h1) {
    font-size: 1.15rem;
    margin-top: 0;
  }

  .readme-content :global(h2) {
    border-bottom: 1px solid var(--outline-variant);
    font-size: 1rem;
    padding-bottom: 0.2rem;
  }

  .readme-content :global(img) {
    border-radius: 0.5rem;
    display: block;
    height: auto;
    margin: 0.65rem 0;
    max-width: 100%;
  }

  .readme-content :global(pre) {
    overflow-x: auto;
    padding: 0.75rem 0.9rem;
  }

  .readme-content :global(table) {
    border-collapse: collapse;
    display: block;
    margin: 0.65rem 0;
    max-width: 100%;
    overflow-x: auto;
  }

  .readme-content :global(th),
  .readme-content :global(td) {
    border: 1px solid var(--outline-variant);
    padding: 0.35rem 0.6rem;
    text-align: left;
  }

  .error-banner {
    align-items: center;
    gap: 0.5rem;
    padding: 0.65rem 0.85rem;
  }

  .folder-section {
    border-block-start: 1px solid var(--outline-variant);
    padding-block-start: 1rem;
  }

  .muted {
    opacity: 0.78;
  }

  .panel-stack {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    min-width: 0;
  }

  .path-row {
    align-items: center;
    gap: 0.5rem;
  }

  .section-toolbar {
    align-items: flex-start;
    gap: 0.65rem;
  }

  .subsection-heading {
    align-items: center;
    display: inline-flex;
    font-size: 0.95rem;
    font-weight: 600;
    gap: 0.4rem;
    line-height: 1.3;
    margin: 0;
  }

  .template-form {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .template-grid {
    display: grid;
    gap: 0.65rem;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  @media (max-width: 640px) {
    .template-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
