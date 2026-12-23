<!-- セッション非依存の報告書作成タブ（汎用公文書 PDF・Discord Markdown コピー・調査中モード） -->
<script lang="ts">
  import FieldDropdown from "../components/FieldDropdown.svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import { ReportService } from "../core/report.ts";
  import type {
    CreateReportResult,
    ReportTemplateSettings,
    VrchatPhotoItem,
  } from "../core/types.ts";

  let {
    isInitializing = false,
    isCreatingReport = false,
    isBusy = false,
    isLoadingPhotos = false,
    isLoadingPhotoPreview = false,
    surveyMode = false,
    surveyModeLabel = "待機中 (OFF)",
    isMonitoring = false,
    cachedPhotoCount = 0,
    watchDir = "",
    vrchatPhotos = [],
    selectedPhotoPath = null,
    selectedPhoto = null,
    selectedPhotoPreviewUrl = "",
    lastReportResult = null,
    template,
    reportDocumentNumber = $bindable(""),
    reportDate = $bindable(""),
    reportTitle = $bindable(""),
    reportReporter = $bindable(""),
    reportArea = $bindable(""),
    reportSummary = $bindable(""),
    copyPhotoLocally = $bindable(false),
    canCreateReport = false,
    discordMarkdownPreview = "",
    discordCharCount = 0,
    discordMaxChars = 2000,
    errorMessage = "",
    onselectphoto,
    onrefreshphotos,
    oncreatereport,
    oncopydiscord,
    ontogglesurveymode,
    onopenpath,
    onopenpdf,
    onclearerror,
    onopensettings,
  }: {
    isInitializing?: boolean;
    isCreatingReport?: boolean;
    isBusy?: boolean;
    isLoadingPhotos?: boolean;
    isLoadingPhotoPreview?: boolean;
    surveyMode: boolean;
    surveyModeLabel: string;
    isMonitoring: boolean;
    cachedPhotoCount: number;
    watchDir: string;
    vrchatPhotos: VrchatPhotoItem[];
    selectedPhotoPath: string | null;
    selectedPhoto: VrchatPhotoItem | null;
    selectedPhotoPreviewUrl: string;
    lastReportResult: CreateReportResult | null;
    template: ReportTemplateSettings;
    reportDocumentNumber: string;
    reportDate: string;
    reportTitle: string;
    reportReporter: string;
    reportArea: string;
    reportSummary: string;
    copyPhotoLocally: boolean;
    canCreateReport: boolean;
    discordMarkdownPreview: string;
    discordCharCount: number;
    discordMaxChars: number;
    errorMessage: string;
    onselectphoto: (photoPath: string | null) => void;
    onrefreshphotos: () => void;
    oncreatereport: () => void;
    oncopydiscord: () => void;
    ontogglesurveymode: (enabled: boolean) => void;
    onopenpath: (path: string) => void;
    onopenpdf: (path: string) => void;
    onclearerror: () => void;
    onopensettings: () => void;
  } = $props();

  const photoDropdownOptions = $derived.by(() => {
    const base: { value: string; label: string }[] = [
      { value: "", label: "（添付写真なし）" },
    ];
    for (const item of vrchatPhotos) {
      const poseTag = item.poseCached ? " [座標済]" : "";
      base.push({
        value: item.path,
        label: `${item.relativePath}${poseTag}`,
      });
    }
    return base;
  });

  function handleDropdownChange(nextPath: string): void {
    onselectphoto(nextPath ? nextPath : null);
  }
</script>

<section class="report-container">
  {#if isInitializing}
    <article class="border round large-padding center-align">
      <progress class="circle large"></progress>
      <h1 class="top-margin loading-heading">ワークスペースを読み込み中...</h1>
    </article>
  {:else}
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

    <article class="border round padding">
      <div class="row wrap header-row">
        <h1 class="max no-margin section-heading">
          <i>description</i>
          <span>現地調査 報告書作成</span>
        </h1>
        <button
          type="button"
          class="chip small border org-chip"
          title="設定タブで組織名・宛先・表題・受付印ラベルを編集"
          onclick={onopensettings}
        >
          <i>style</i>
          <span class="truncate">
            {template.organizationName
              ? `${template.organizationName} / ${template.documentTitle}`
              : template.documentTitle}
          </span>
        </button>
        <span class="chip small border">座標非記載</span>
      </div>

      <div class="small-space"></div>

      <form
        class="report-form"
        onsubmit={(e) => {
          e.preventDefault();
          if (canCreateReport) {
            oncreatereport();
          }
        }}
      >
        <div class="meta-grid-2">
          <div class="field label border small no-margin">
            <input
              id="report-doc-number-input"
              type="text"
              bind:value={reportDocumentNumber}
              disabled={isCreatingReport}
            />
            <label for="report-doc-number-input">文書番号（任意）</label>
          </div>

          <div class="field label border small no-margin">
            <input
              id="report-date-input"
              type="date"
              bind:value={reportDate}
              disabled={isCreatingReport}
            />
            <label for="report-date-input">報告日</label>
          </div>
        </div>

        <div class="meta-grid">
          <div class="field label border small no-margin">
            <input
              id="report-title-input"
              type="text"
              required
              bind:value={reportTitle}
              disabled={isCreatingReport}
            />
            <label for="report-title-input">調査件名（必須）</label>
          </div>

          <div class="field label border small no-margin">
            <input
              id="report-reporter-input"
              type="text"
              bind:value={reportReporter}
              disabled={isCreatingReport}
            />
            <label for="report-reporter-input">報告者名</label>
          </div>

          <div class="field label border small no-margin">
            <input
              id="report-area-input"
              type="text"
              bind:value={reportArea}
              disabled={isCreatingReport}
            />
            <label for="report-area-input">対象地区・区分</label>
          </div>
        </div>

        <div class="field textarea label border small no-margin">
          <textarea
            id="report-summary-input"
            rows="5"
            bind:value={reportSummary}
            disabled={isCreatingReport}></textarea>
          <label for="report-summary-input">調査報告内容・所見</label>
        </div>

        {#if IS_TAURI}
          <div class="photo-picker fill round small-padding">
            <div class="row wrap header-row">
              <div class="max">
                <div class="small-text bold">
                  添付現場写真（VRChat フォルダ Read-Only 参照）
                </div>
                <div class="small-text muted truncate" title={watchDir}>
                  参照先: <code>{watchDir || "未設定"}</code>
                </div>
              </div>
              <button
                type="button"
                class="border small"
                disabled={isLoadingPhotos || isCreatingReport}
                onclick={onrefreshphotos}
              >
                <i>{isLoadingPhotos ? "hourglass_top" : "refresh"}</i>
                <span>{isLoadingPhotos ? "走査中..." : "写真一覧を更新"}</span>
              </button>
            </div>

            <div class="small-space"></div>

            <FieldDropdown
              value={selectedPhotoPath ?? ""}
              options={photoDropdownOptions}
              label="PDF に掲載する写真（フラット / 年月サブフォルダ両対応）"
              ariaLabel="PDF に掲載する現場写真を選択"
              disabled={isCreatingReport}
              full
              onchange={handleDropdownChange}
            />

            {#if selectedPhotoPath}
              <div class="photo-preview-box">
                {#if isLoadingPhotoPreview}
                  <div class="preview-placeholder small-text muted">
                    プレビューを読み込み中...
                  </div>
                {:else if selectedPhotoPreviewUrl}
                  <img
                    src={selectedPhotoPreviewUrl}
                    alt="選択中の現場写真プレビュー"
                    class="preview-img round"
                  />
                {:else}
                  <div class="preview-placeholder small-text muted">
                    プレビューを読み込めませんでした
                  </div>
                {/if}

                {#if selectedPhoto}
                  <div class="preview-meta small-text">
                    <div
                      class="bold truncate"
                      title={selectedPhoto.relativePath}
                    >
                      {selectedPhoto.relativePath}
                    </div>
                    <div class="muted">
                      サイズ: <span class="mono-data"
                        >{ReportService.formatBytes(
                          selectedPhoto.sizeBytes,
                        )}</span
                      >
                      / 更新:
                      <span class="mono-data"
                        >{ReportService.formatTimestamp(
                          selectedPhoto.modifiedAt,
                        )}</span
                      >
                    </div>
                    <div class="row wrap compact-row top-xs">
                      {#if selectedPhoto.poseCached}
                        <span class="chip tiny primary">
                          <i>my_location</i>
                          <span>撮影時座標キャッシュ済（非記載）</span>
                        </span>
                      {:else}
                        <span class="chip tiny border">座標: 未取得</span>
                      {/if}
                    </div>
                  </div>
                {/if}
              </div>

              <label class="checkbox top-xs">
                <input
                  id="copy-photo-locally-checkbox"
                  type="checkbox"
                  bind:checked={copyPhotoLocally}
                  disabled={isCreatingReport}
                />
                <span class="small-text">
                  控えフォルダへメタデータ除去済み写真コピーを保存する（元ファイル完全非破壊）
                </span>
              </label>
            {/if}
          </div>
        {:else}
          <div class="fill round small-padding small-text muted">
            ブラウザ表示では Discord 貼り付け用 Markdown
            テキストの作成・コピーおよびテンプレート編集が利用できます。PDF
            保存・VRChat 写真参照はデスクトップアプリ版をご利用ください。
          </div>
        {/if}

        <div class="row wrap action-row">
          {#if IS_TAURI}
            <button type="submit" class="primary" disabled={!canCreateReport}>
              <i>{isCreatingReport ? "hourglass_top" : "picture_as_pdf"}</i>
              <span>
                {isCreatingReport
                  ? "PDF 生成中..."
                  : "報告書作成（オフライン PDF 保存）"}
              </span>
            </button>
          {/if}

          <button type="button" class="border" onclick={oncopydiscord}>
            <i>content_copy</i>
            <span>Discord 用テキストをコピー</span>
          </button>

          <span class="chip small border mono-data">
            {discordCharCount} / {discordMaxChars} 文字
          </span>
        </div>
      </form>

      <details class="discord-preview fill round small-padding">
        <summary class="small-text bold preview-summary">
          Discord 貼り付け用 Markdown プレビュー（座標非記載）
        </summary>
        <pre class="discord-pre small-text">{discordMarkdownPreview}</pre>
      </details>

      {#if lastReportResult}
        <div class="result-box fill round small-padding small-text">
          <div class="row wrap compact-row">
            <i class="primary-text tiny">check_circle</i>
            <strong
              >公文書 PDF 作成完了（<span class="mono-data"
                >{lastReportResult.pageCount}</span
              > ページ）</strong
            >
            <span class="muted mono-data">
              {lastReportResult.record.documentNumber || "-"}
            </span>
          </div>
          <div class="muted truncate" title={lastReportResult.record.pdfPath}>
            PDF: <code>{lastReportResult.record.pdfPath}</code>
          </div>
          <div class="row wrap action-row top-xs">
            <button
              type="button"
              class="border small"
              onclick={() => onopenpdf(lastReportResult.record.pdfPath)}
            >
              <i>picture_as_pdf</i>
              <span>PDF を開く</span>
            </button>
            <button
              type="button"
              class="border small"
              onclick={() => onopenpath(lastReportResult.record.rootDir)}
            >
              <i>folder_open</i>
              <span>保存フォルダを開く</span>
            </button>
          </div>
        </div>
      {/if}
    </article>

    {#if IS_TAURI}
      <article class="border round padding">
        <div class="status-grid">
          <div class="monitor-block">
            <div class="row compact-row">
              <h2 class="max no-margin section-heading">
                <i>sensors</i>
                <span>調査中モード</span>
              </h2>
              <span class={["chip small", surveyMode ? "primary" : "border"]}>
                {surveyModeLabel}
              </span>
              <label class="switch">
                <input
                  id="survey-mode-toggle"
                  type="checkbox"
                  aria-label="調査中モードのON/OFF"
                  checked={surveyMode}
                  disabled={isBusy}
                  onchange={(e) => ontogglesurveymode(e.currentTarget.checked)}
                />
                <span></span>
              </label>
            </div>
            <p class="small-text muted no-margin top-xs">
              ON にすると VRChat 写真フォルダ監視と OSC
              現在地受信を有効にします。セッション開始なしでいつでも報告書を作成できます。
            </p>
            <p class="small-text muted no-margin">
              写真監視: <strong>{isMonitoring ? "稼働中" : "停止中"}</strong>
            </p>
          </div>

          <div class="count-card fill round padding center-align">
            <span class="small-text muted">撮影座標キャッシュ</span>
            <div class="count-value bold">
              <span class="mono-data">{cachedPhotoCount}</span>
              <span class="small-text count-unit">枚</span>
            </div>
          </div>
        </div>
      </article>
    {/if}
  {/if}
</section>

<style>
  .action-row {
    align-items: center;
    gap: 0.5rem;
  }

  .compact-row {
    align-items: center;
    gap: 0.4rem;
  }

  .count-card {
    align-items: center;
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-inline-size: 9rem;
  }

  .count-unit {
    margin-left: 0.25rem;
  }

  .count-value {
    align-items: baseline;
    display: inline-flex;
    font-size: 2rem;
    font-variant-numeric: tabular-nums;
    line-height: 1.2;
    margin-top: 0.2rem;
  }

  .discord-pre {
    margin: 0.55rem 0 0;
    max-block-size: 14rem;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .discord-preview {
    margin-top: 0.75rem;
  }

  .error-banner {
    margin: 0;
  }

  .header-row {
    align-items: center;
    gap: 0.5rem;
  }

  .header-row > .max {
    min-width: 0;
  }

  .loading-heading {
    font-size: 1.05rem;
    font-weight: 600;
    line-height: 1.35;
  }

  .meta-grid {
    display: grid;
    gap: 0.65rem;
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .meta-grid-2 {
    display: grid;
    gap: 0.65rem;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .monitor-block {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
  }

  .muted {
    opacity: 0.78;
  }

  .org-chip {
    max-inline-size: 100%;
    min-width: 0;
  }

  .photo-picker {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
  }

  .photo-preview-box {
    align-items: flex-start;
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    margin-top: 0.55rem;
  }

  .preview-img {
    border: 1px solid var(--outline-variant, rgba(128, 128, 128, 0.3));
    max-height: 11rem;
    max-width: 100%;
    object-fit: contain;
  }

  .preview-meta {
    display: flex;
    flex: 1 1 14rem;
    flex-direction: column;
    gap: 0.25rem;
    min-width: 0;
  }

  .preview-placeholder {
    padding: 0.5rem 0;
  }

  .preview-summary {
    cursor: pointer;
    user-select: none;
  }

  .report-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 72rem;
    padding-bottom: 2rem;
  }

  .report-form {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
  }

  .result-box {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    margin-top: 0.75rem;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    font-size: 1.05rem;
    font-weight: 600;
    gap: 0.4rem;
    line-height: 1.35;
    min-width: 0;
  }

  .status-grid {
    display: grid;
    gap: 1rem;
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .top-xs {
    margin-top: 0.35rem;
  }

  .truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 720px) {
    .meta-grid,
    .meta-grid-2,
    .status-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
