<!-- Machirun Explorer アプリケーションシェル（タイトルバー・独立スクロール領域・4タブ＋設定ダイアログ） -->
<script lang="ts">
  import { onMount } from "svelte";
  import BarHeader from "./components/BarHeader.svelte";
  import BarTitle from "./components/BarTitle.svelte";
  import {
    resolveEscapeTarget,
    resolveGlobalShortcut,
  } from "./core/keyboard.ts";
  import { IS_TAURI } from "./core/platform.ts";
  import { HistoryState } from "./states/historyState.svelte.ts";
  import { InfoState } from "./states/infoState.svelte.ts";
  import { MapState } from "./states/mapState.svelte.ts";
  import { ReportState } from "./states/reportState.svelte.ts";
  import { UpdateState } from "./states/updateState.svelte.ts";
  import { VrOverlayState } from "./states/vrOverlayState.svelte.ts";
  import { WindowState } from "./states/windowState.svelte.ts";
  import History from "./views/History.svelte";
  import Info from "./views/Info.svelte";
  import MapView from "./views/Map.svelte";
  import Report from "./views/Report.svelte";
  import Settings from "./views/Settings.svelte";
  import type { AppMode, SettingsCategoryId } from "./core/types.ts";

  const win = new WindowState();
  const report = new ReportState();
  const mapState = new MapState();
  const info = new InfoState();
  const updater = new UpdateState({
    onNotice: (msg) => report.showNotice(msg),
  });
  const history = new HistoryState({
    getReportsBaseDir: () => report.reportsBaseDir,
    onNotice: (msg) => report.showNotice(msg),
    onError: (msg) => {
      report.errorMessage = msg;
    },
  });
  const vrOverlay = new VrOverlayState({
    onNotice: (msg) => report.showNotice(msg),
    onError: (msg) => {
      report.errorMessage = msg;
      report.showNotice(msg);
    },
    onSurveyRefresh: () => {
      void report.refreshSurveyStatus();
    },
  });

  let settingsOpen = $state<boolean>(false);
  let settingsCategoryId = $state<string>("template");
  let mapViewRef = $state<{ focusSearch: () => boolean } | null>(null);
  let historyInitialized = false;

  $effect(() => {
    if (IS_TAURI && !report.isInitializing && !historyInitialized) {
      historyInitialized = true;
      void history.refreshReports();
    }
  });

  $effect(() => {
    mapState.pushPose(report.latestPose, report.lastPoseReceivedAt);
  });

  $effect(() => {
    const snap = mapState.positionSnapshot;
    void snap?.yawDeg;
    void snap?.headingCalibrated;
    void snap?.speedMps;
    vrOverlay.updatePositionSnapshot(
      snap,
      settingsOpen && settingsCategoryId === "vr",
    );
  });

  $effect(() => {
    if (!IS_TAURI || !settingsOpen || settingsCategoryId !== "vr") return;
    void report.surveyMode;
    void report.isMonitoring;
    void report.isOscListening;
    void report.latestPose?.x;
    void report.latestPose?.z;
    void report.latestPose?.ry;
    void mapState.positionSnapshot?.yawDeg;
    void mapState.positionSnapshot?.headingCalibrated;
    if (!report.isInitializing) {
      vrOverlay.schedulePreviewRefresh();
    }
  });

  onMount(() => {
    const cleanupWin = win.mount();
    const cleanupReport = report.mount();
    const cleanupVrOverlay = vrOverlay.mount();
    void mapState.loadCloudMap();
    if (IS_TAURI) {
      updater.checkOnStartup();
    }
    return () => {
      cleanupWin();
      cleanupReport();
      cleanupVrOverlay();
      history.dispose();
    };
  });

  function handleModeChange(mode: AppMode): void {
    settingsOpen = false;
    if (!report.handleChangeMode(mode)) return;
    if (mode === "history") {
      void history.refreshReports();
    } else if (mode === "report") {
      void report.refreshPhotos();
    }
  }

  function handleOpenSettings(categoryId?: SettingsCategoryId): void {
    report.clearError();
    if (categoryId) {
      settingsCategoryId = categoryId;
    }
    settingsOpen = true;
  }

  function handleCheckUpdates(): void {
    handleOpenSettings("about");
    void info.checkUpdate((summary) => {
      updater.availableUpdate = summary.sameMajor;
      updater.availableMajorUpdate = summary.majorUpgrade;
    }, updater.isUpdating);
  }

  async function handleCreateReport(): Promise<void> {
    const created = await report.handleCreateReport();
    if (created) {
      void history.refreshReports();
    }
  }

  function handleSaveFolderSettings(): void {
    report.handleSaveSettings();
    void history.refreshReports();
    void report.refreshPhotos();
  }

  function handleWindowKeyDown(event: KeyboardEvent): void {
    const action = resolveGlobalShortcut({
      key: event.key,
      ctrlKey: event.ctrlKey,
      metaKey: event.metaKey,
      altKey: event.altKey,
      shiftKey: event.shiftKey,
      isComposing: event.isComposing,
      defaultPrevented: event.defaultPrevented,
      target: event.target instanceof Element ? event.target : null,
    });
    if (!action) return;

    if (action.kind === "toggle-settings") {
      event.preventDefault();
      if (settingsOpen) {
        settingsOpen = false;
      } else {
        handleOpenSettings();
      }
      return;
    }

    if (action.kind === "focus-search") {
      if (settingsOpen || report.currentMode !== "map") return;
      if (mapViewRef?.focusSearch()) {
        event.preventDefault();
      }
      return;
    }

    const dismissTarget = resolveEscapeTarget({
      settingsOpen,
      hasSelectedMapFeature:
        report.currentMode === "map" && mapState.selectedHit !== null,
    });
    if (dismissTarget === "settings") {
      event.preventDefault();
      settingsOpen = false;
    } else if (dismissTarget === "map-feature") {
      event.preventDefault();
      mapState.selectedHit = null;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<div class="ank-app-shell">
  <BarTitle
    title={info.title}
    version={info.version}
    currentMode={report.currentMode}
    {settingsOpen}
    surveyMode={report.surveyMode}
    isVrOverlayRunning={vrOverlay.isRunning}
    isMaximized={win.isMaximized}
    colorMode={win.colorMode}
    hasAvailableUpdate={updater.availableUpdate !== null}
    availableVersion={updater.availableUpdate?.version ?? null}
    windowAdapter={win.windowAdapter}
    ontogglemaximize={() => win.toggleMaximize()}
    onchangemode={handleModeChange}
    onopensettings={handleOpenSettings}
    ontogglecolormode={() => win.toggleColorMode()}
    onreload={() => win.reloadPage()}
    ontogglesurveymode={() => report.handleToggleSurveyMode()}
    ontogglevroverlay={() => vrOverlay.handleToggleRunning()}
    oncheckupdates={handleCheckUpdates}
    onopenrepository={() => info.openExternalUrl(info.repositoryUrl)}
    onopenissues={() => info.openExternalUrl(info.issuesUrl)}
  />

  <div class="ank-app-scroll">
    <BarHeader
      currentMode={report.currentMode}
      {settingsOpen}
      surveyMode={report.surveyMode}
      surveyModeLabel={report.surveyModeLabel}
      isOscListening={report.isOscListening}
      oscRelayRole={report.oscRelayRole}
      hasPose={report.hasPose}
      oscStatusLabel={report.oscStatusLabel}
      hasAvailableUpdate={updater.availableUpdate !== null}
      availableVersion={updater.availableUpdate?.version ?? null}
      onchangemode={handleModeChange}
      onopensettings={handleOpenSettings}
    />

    <main class="responsive page-main">
      {#if report.currentMode === "report"}
        <Report
          isInitializing={report.isInitializing}
          isCreatingReport={report.isCreatingReport}
          isBusy={report.isBusy}
          isLoadingPhotos={report.isLoadingPhotos}
          isLoadingPhotoPreview={report.isLoadingPhotoPreview}
          surveyMode={report.surveyMode}
          surveyModeLabel={report.surveyModeLabel}
          isMonitoring={report.isMonitoring}
          cachedPhotoCount={report.cachedPhotoCount}
          watchDir={report.watchDir}
          vrchatPhotos={report.vrchatPhotos}
          selectedPhotoPath={report.selectedPhotoPath}
          selectedPhoto={report.selectedPhoto}
          selectedPhotoPreviewUrl={report.selectedPhotoPreviewUrl}
          lastReportResult={report.lastReportResult}
          template={report.template}
          bind:reportDocumentNumber={report.reportDocumentNumber}
          bind:reportDate={report.reportDate}
          bind:reportTitle={report.reportTitle}
          bind:reportReporter={report.reportReporter}
          bind:reportArea={report.reportArea}
          bind:reportSummary={report.reportSummary}
          bind:copyPhotoLocally={report.copyPhotoLocally}
          canCreateReport={report.canCreateReport}
          discordMarkdownPreview={report.discordMarkdownPreview}
          discordCharCount={report.discordCharCount}
          discordMaxChars={report.discordMaxChars}
          errorMessage={report.errorMessage}
          onselectphoto={(path) => report.selectPhoto(path)}
          onrefreshphotos={() => report.refreshPhotos()}
          oncreatereport={handleCreateReport}
          oncopydiscord={() => report.handleCopyDiscordDraft()}
          ontogglesurveymode={(enabled) =>
            report.handleToggleSurveyMode(enabled)}
          onopenpath={(path) => report.handleOpenDirectory(path)}
          onopenpdf={(path) => report.handleOpenReportPdf(path)}
          onclearerror={() => report.clearError()}
          onopensettings={() => handleOpenSettings("template")}
        />
      {:else if report.currentMode === "map"}
        <MapView
          bind:this={mapViewRef}
          {mapState}
          latestPose={report.latestPose}
          isOscListening={report.isOscListening}
          surveyMode={report.surveyMode}
          errorMessage={report.errorMessage}
          ontogglesurveymode={(enabled) =>
            report.handleToggleSurveyMode(enabled)}
          onclearerror={() => report.clearError()}
        />
      {:else if report.currentMode === "history"}
        <History
          reportsBaseDir={report.reportsBaseDir}
          localReports={history.reports}
          isLoadingReports={history.isLoading}
          copiedReportId={history.copiedReportId}
          errorMessage={report.errorMessage}
          onrefreshreports={() => history.refreshReports()}
          onopenpath={(path) => report.handleOpenDirectory(path)}
          onopenpdf={(path) => report.handleOpenReportPdf(path)}
          oncopydiscord={(item) => history.copyReportForDiscord(item)}
          onclearerror={() => report.clearError()}
        />
      {:else}
        <Info
          {info}
          bind:availableUpdate={updater.availableUpdate}
          bind:availableMajorUpdate={updater.availableMajorUpdate}
          isUpdating={updater.isUpdating}
          updateProgress={updater.updateProgress}
          updateProgressEvent={updater.updateProgressEvent}
          onupdate={() => updater.applySameMajorUpdate()}
          onmajorupdate={() => updater.applyMajorUpdate()}
        />
      {/if}
    </main>
  </div>

  <Settings
    bind:open={settingsOpen}
    bind:activeCategoryId={settingsCategoryId}
    {info}
    bind:availableUpdate={updater.availableUpdate}
    bind:availableMajorUpdate={updater.availableMajorUpdate}
    isUpdating={updater.isUpdating}
    updateProgress={updater.updateProgress}
    updateProgressEvent={updater.updateProgressEvent}
    isBusy={report.isBusy}
    isMonitoring={report.isMonitoring}
    bind:template={report.template}
    bind:reportsBaseDir={report.reportsBaseDir}
    bind:watchDir={report.watchDir}
    bind:oscConfig={report.oscConfig}
    bind:vrOverlayConfig={vrOverlay.config}
    bind:vrOpenvrDllPathInput={vrOverlay.openvrDllPathInput}
    bind:vrDiagnosticsLogPathInput={vrOverlay.diagnosticsLogPathInput}
    vrOverlayStatus={vrOverlay.status}
    vrPreviewDataUrl={vrOverlay.previewDataUrl}
    isVrOverlayBusy={vrOverlay.isBusy}
    isVrRenderingPreview={vrOverlay.isRenderingPreview}
    isVrOverlayRunning={vrOverlay.isRunning}
    isSteamVrConnected={vrOverlay.isSteamVrConnected}
    vrStatusBadgeLabel={vrOverlay.statusBadgeLabel}
    hasVrExternalConflicts={vrOverlay.hasExternalConflicts}
    isOscListening={report.isOscListening}
    oscRelayRole={report.oscRelayRole}
    oscRelayRoleLabel={report.oscRelayRoleLabel}
    isTogglingOsc={report.isTogglingOsc}
    hasPose={report.hasPose}
    latestPose={report.latestPose}
    positionSnapshot={vrOverlay.positionSnapshot}
    surveyMode={report.surveyMode}
    oscStatusLabel={report.oscStatusLabel}
    lastPoseTimeLabel={report.lastPoseTimeLabel}
    poseXLabel={report.poseXLabel}
    poseYLabel={report.poseYLabel}
    poseZLabel={report.poseZLabel}
    poseRxLabel={report.poseRxLabel}
    poseRyLabel={report.poseRyLabel}
    poseRzLabel={report.poseRzLabel}
    errorMessage={report.errorMessage}
    onsavetemplate={() => report.handleSaveTemplate()}
    onresettemplate={() => report.handleResetTemplate()}
    onsavesettings={handleSaveFolderSettings}
    onopendir={(path) => report.handleOpenDirectory(path)}
    ontoggleosc={(enabled) => report.handleToggleOsc(enabled)}
    onapplyoscconfig={() => report.handleApplyOscConfig()}
    ontogglevroverlay={() => vrOverlay.handleToggleRunning()}
    onselectvrmountpreset={(preset) =>
      vrOverlay.handleSelectMountPreset(preset)}
    onselectvrcoexistencemode={(mode) =>
      vrOverlay.handleSelectCoexistenceMode(mode)}
    onselectvrplacement={(placement) =>
      vrOverlay.handleSelectPlacement(placement)}
    onapplyvroverlayconfig={() => vrOverlay.handleApplyConfig()}
    onresetvroffset={() => vrOverlay.handleResetOffset()}
    onswitchvrpeer={(appId) => vrOverlay.handleSwitchPeer(appId)}
    onrefreshvrpreview={() => vrOverlay.handleRefreshPreview()}
    onupdate={() => updater.applySameMajorUpdate()}
    onmajorupdate={() => updater.applyMajorUpdate()}
    onclearerror={() => report.clearError()}
  />

  {#if report.noticeMessage}
    <div class="snackbar active" role="status" aria-live="polite">
      <i>info</i>
      <div class="max">{report.noticeMessage}</div>
    </div>
  {/if}
</div>

<style>
  .page-main {
    max-width: 100%;
    padding-top: 0.75rem;
  }
</style>
