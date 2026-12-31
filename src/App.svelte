<!-- Machirun Explorer アプリケーションシェル（タイトルバー・レスポンシブナビ・3タブ＋設定ダイアログ） -->
<script lang="ts">
  import type { AppNavItem } from "aquarim";
  import {
    AppNav,
    runViewTransition,
    TectScroll,
    TectShell,
    ToastRegion,
  } from "aquarim/svelte";
  import { onMount } from "svelte";
  import BarTitle from "./components/BarTitle.svelte";
  import {
    resolveEscapeTarget,
    resolveGlobalShortcut,
  } from "./core/keyboard.ts";
  import { IS_TAURI } from "./core/platform.ts";
  import type { AppMode, SettingsCategoryId } from "./core/types.ts";
  import { HistoryState } from "./states/historyState.svelte.ts";
  import { InfoState } from "./states/infoState.svelte.ts";
  import { MapState } from "./states/mapState.svelte.ts";
  import { ReportState } from "./states/reportState.svelte.ts";
  import { UpdateState } from "./states/updateState.svelte.ts";
  import { VrOverlayState } from "./states/vrOverlayState.svelte.ts";
  import { WindowState } from "./states/windowState.svelte.ts";
  import History from "./views/History.svelte";
  import MapView from "./views/Map.svelte";
  import Report from "./views/Report.svelte";
  import Settings from "./views/Settings.svelte";

  const NAV_ITEMS: readonly AppNavItem<AppMode>[] = [
    { id: "report", label: "報告書", icon: "description" },
    { id: "map", label: "地図", icon: "map" },
    { id: "history", label: "履歴", icon: "history" },
  ];

  const win = new WindowState();
  const report = new ReportState();
  const mapState = new MapState();
  const info = new InfoState();
  const updater = new UpdateState({
    onNotice: (msg, tone) => report.showNotice(msg, tone),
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
      report.showNotice(msg, "error");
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

  function normalizeAppMode(mode: string): AppMode {
    if (mode === "map" || mode === "history" || mode === "report") {
      return mode;
    }
    return "report";
  }

  onMount(() => {
    report.currentMode = normalizeAppMode(report.currentMode);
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
    if (settingsOpen && updater.isUpdating) return;
    settingsOpen = false;
    const nextMode = normalizeAppMode(mode);
    if (report.currentMode === nextMode) return;
    runViewTransition(() => {
      if (!report.handleChangeMode(nextMode)) return;
      if (nextMode === "history") {
        void history.refreshReports();
      } else if (nextMode === "report") {
        void report.refreshPhotos();
      }
    });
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
      keyCode: event.keyCode,
      defaultPrevented: event.defaultPrevented,
      target: event.target instanceof Element ? event.target : null,
    });
    if (!action) return;

    if (action.kind === "toggle-settings") {
      event.preventDefault();
      if (settingsOpen) {
        if (!updater.isUpdating) {
          settingsOpen = false;
        }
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
      settingsDismissible: !updater.isUpdating,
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

<TectShell navMode="rail" skipToId="explorer-main-workspace">
  {#snippet titlebar()}
    <BarTitle
      title={info.title}
      version={info.version}
      currentMode={report.currentMode}
      {settingsOpen}
      surveyMode={report.surveyMode}
      surveyModeLabel={report.surveyModeLabel}
      isOscListening={report.isOscListening}
      oscRelayRole={report.oscRelayRole}
      hasPose={report.hasPose}
      oscStatusLabel={report.oscStatusLabel}
      isVrOverlayRunning={vrOverlay.isRunning}
      isMaximized={win.isMaximized}
      themeMode={win.themeMode}
      colorMode={win.colorMode}
      hasAvailableUpdate={updater.availableUpdate !== null}
      availableVersion={updater.availableUpdate?.version ?? null}
      windowAdapter={win.windowAdapter}
      ontogglemaximize={() => win.toggleMaximize()}
      onchangemode={handleModeChange}
      onopensettings={handleOpenSettings}
      ontogglecolormode={() => win.toggleColorMode()}
      onflipcolormode={() => win.flipColorMode()}
      onreload={() => win.reloadPage()}
      ontogglesurveymode={() => void report.handleToggleSurveyMode()}
      ontoggleosc={() => void report.handleToggleOsc(!report.isOscListening)}
      ontogglevroverlay={() => void vrOverlay.handleToggleRunning()}
      oncheckupdates={handleCheckUpdates}
      onopenrepository={() => void info.openExternalUrl(info.repositoryUrl)}
      onopenissues={() => void info.openExternalUrl(info.issuesUrl)}
    />
  {/snippet}

  {#snippet nav()}
    <AppNav
      items={NAV_ITEMS}
      activeId={report.currentMode}
      ariaLabel="画面切り替え"
      onSelect={(id) => handleModeChange(id as AppMode)}
    />
  {/snippet}

  {#if report.currentMode === "map"}
    <MapView
      bind:this={mapViewRef}
      id="explorer-main-workspace"
      {mapState}
      latestPose={report.latestPose}
      isOscListening={report.isOscListening}
      surveyMode={report.surveyMode}
      errorMessage={report.errorMessage}
      ontogglesurveymode={(enabled) =>
        void report.handleToggleSurveyMode(enabled)}
      onclearerror={() => report.clearError()}
    />
  {:else}
    <TectScroll id="explorer-main-workspace" as="main" maxWidth="wide">
      {#if report.currentMode === "history"}
        <History
          reportsBaseDir={report.reportsBaseDir}
          localReports={history.reports}
          isLoadingReports={history.isLoading}
          copiedReportId={history.copiedReportId}
          errorMessage={report.errorMessage}
          onrefreshreports={() => void history.refreshReports()}
          onopenpath={(path) => void report.handleOpenDirectory(path)}
          onopenpdf={(path) => void report.handleOpenReportPdf(path)}
          oncopydiscord={(item) => void history.copyReportForDiscord(item)}
          onclearerror={() => report.clearError()}
        />
      {:else}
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
          onselectphoto={(path) => void report.selectPhoto(path)}
          onrefreshphotos={() => void report.refreshPhotos()}
          oncreatereport={() => void handleCreateReport()}
          oncopydiscord={() => void report.handleCopyDiscordDraft()}
          ontogglesurveymode={(enabled) =>
            void report.handleToggleSurveyMode(enabled)}
          onopenpath={(path) => void report.handleOpenDirectory(path)}
          onopenpdf={(path) => void report.handleOpenReportPdf(path)}
          onclearerror={() => report.clearError()}
          onopensettings={() => handleOpenSettings("template")}
        />
      {/if}
    </TectScroll>
  {/if}
</TectShell>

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
  vrOverlayStatus={vrOverlay.status}
  vrPreviewDataUrl={vrOverlay.previewDataUrl}
  isVrOverlayBusy={vrOverlay.isBusy}
  isVrRenderingPreview={vrOverlay.isRenderingPreview}
  isVrOverlayRunning={vrOverlay.isRunning}
  isSteamVrConnected={vrOverlay.isSteamVrConnected}
  vrStatusBadgeLabel={vrOverlay.statusBadgeLabel}
  hasVrExternalConflicts={vrOverlay.hasExternalConflicts}
  isOscListening={report.isOscListening}
  oscBoundPort={report.oscBoundPort}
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
  onsavetemplate={(silent) => report.handleSaveTemplate({ silent })}
  onresettemplate={() => report.handleResetTemplate()}
  onsavesettings={handleSaveFolderSettings}
  onopendir={(path) => void report.handleOpenDirectory(path)}
  ontoggleosc={(enabled) => void report.handleToggleOsc(enabled)}
  onapplyoscconfig={() => void report.handleApplyOscConfig()}
  ontogglevroverlay={() => void vrOverlay.handleToggleRunning()}
  onselectvrmountpreset={(preset) =>
    void vrOverlay.handleSelectMountPreset(preset)}
  onselectvrcoexistencemode={(mode) =>
    void vrOverlay.handleSelectCoexistenceMode(mode)}
  onselectvrplacement={(placement) =>
    void vrOverlay.handleSelectPlacement(placement)}
  onapplyvroverlayconfig={() => void vrOverlay.handleApplyConfig()}
  onresetvroffset={() => void vrOverlay.handleResetOffset()}
  onswitchvrpeer={(appId) => void vrOverlay.handleSwitchPeer(appId)}
  onrefreshvrpreview={() => void vrOverlay.handleRefreshPreview()}
  onupdate={() => void updater.applySameMajorUpdate()}
  onmajorupdate={() => void updater.applyMajorUpdate()}
  onclearerror={() => report.clearError()}
/>

<ToastRegion store={report.toasts} />
