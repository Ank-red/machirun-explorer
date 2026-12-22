<!-- 設定タブ画面（汎用公文書 PDF テンプレート・フォルダ・OSC・簡略 VR オーバーレイ） -->
<script lang="ts">
  import { IS_TAURI } from "../core/platform.ts";
  import SettingsOscCard from "./SettingsOscCard.svelte";
  import SettingsVrOverlayCard from "./SettingsVrOverlayCard.svelte";
  import type { PositionSnapshot } from "@ankred/toolkit-machirun";
  import type {
    CoexistenceMode,
    MountPreset,
    OscConfig,
    OscRelayRole,
    PanelPlacement,
    Pose,
    ReportTemplateSettings,
    VrOverlayConfig,
    VrOverlayStatus,
  } from "../core/types.ts";

  let {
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
    onclearerror,
  }: {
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
    onclearerror: () => void;
  } = $props();
</script>

<section class="settings-container">
  {#if errorMessage}
    <article class="border round padding error-container error-banner">
      <div class="row">
        <i>error</i>
        <div class="max small-text">{errorMessage}</div>
        <button
          type="button"
          class="circle transparent small"
          aria-label="エラーを閉じる"
          onclick={onclearerror}
        >
          <i>close</i>
        </button>
      </div>
    </article>
  {/if}

  <!-- 1. 汎用公文書 PDF テンプレート設定カード（Web / デスクトップ共通） -->
  <article class="border round padding">
    <div class="row wrap card-header">
      <h6 class="max no-margin section-heading">
        <i>article</i>
        <span>公文書 PDF テンプレート設定</span>
      </h6>
      <button type="button" class="border small" onclick={onresettemplate}>
        <i>restart_alt</i>
        <span>既定に戻す</span>
      </button>
    </div>

    <p class="small-text muted no-margin top-xs">
      任意の組織名・宛先名・文書表題・受付印ラベルを設定できます。設定はブラウザ／アプリに保存され、PDF
      生成と Discord テキスト出力に反映されます。
    </p>

    <form
      class="template-form top-sm"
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
          <label for="tpl-doc-title">文書表題（既定: 現地調査報告書）</label>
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
  </article>

  {#if IS_TAURI}
    <!-- 2. フォルダ設定カード -->
    <article class="border round padding">
      <div class="row">
        <h6 class="max no-margin section-heading">
          <i>folder</i>
          <span>フォルダ設定</span>
        </h6>
      </div>

      <div class="small-space"></div>

      <div class="row wrap path-row">
        <div class="field label border small max no-margin">
          <input
            id="reports-base-dir-input"
            type="text"
            bind:value={reportsBaseDir}
            disabled={isBusy}
            onchange={onsavesettings}
          />
          <label for="reports-base-dir-input">報告書控え保存先フォルダ</label>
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

      <div class="small-space"></div>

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
    </article>

    <!-- 3. OSC Read-Only 受信設定カード -->
    <SettingsOscCard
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

    <!-- 4. 簡略 VR オーバーレイ設定カード -->
    <SettingsVrOverlayCard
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
  {/if}
</section>

<style>
  .card-header {
    align-items: center;
    gap: 0.5rem;
  }

  .error-banner {
    margin: 0;
  }

  .muted {
    opacity: 0.78;
  }

  .path-row {
    align-items: center;
    gap: 0.5rem;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    gap: 0.4rem;
    min-width: 0;
  }

  .settings-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 68rem;
    padding-bottom: 2rem;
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

  .top-sm {
    margin-top: 0.75rem;
  }

  .top-xs {
    margin-top: 0.35rem;
  }

  @media (max-width: 640px) {
    .template-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
