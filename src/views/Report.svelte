<!-- セッション非依存の報告書作成タブ（汎用公文書 PDF・Discord Markdown コピー・調査中モード） -->
<script lang="ts">
  import type { SelectOption } from "aquarim";
  import {
    Accordion,
    Badge,
    Button,
    Callout,
    Card,
    Checkbox,
    Chip,
    ControlField,
    IconButton,
    Progress,
    Select,
    Switch,
    TextArea,
    TextInput,
  } from "aquarim/svelte";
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

  const templateSummaryLabel = $derived(
    template.organizationName
      ? `${template.organizationName} / ${template.documentTitle}`
      : template.documentTitle,
  );

  const photoSelectOptions = $derived.by<readonly SelectOption<string>[]>(
    () => {
      const options: SelectOption<string>[] = [
        { value: "", label: "（添付写真なし）" },
      ];
      for (const item of vrchatPhotos) {
        options.push({
          value: item.path,
          label: item.relativePath,
          badge: item.poseCached ? "座標済" : undefined,
        });
      }
      return options;
    },
  );

  function handlePhotoSelectChange(nextValue: string | number): void {
    const str = String(nextValue);
    onselectphoto(str ? str : null);
  }
</script>

<section class="aq-stack aq-gap-4 report-page" aria-label="現地調査 報告書作成">
  {#if isInitializing}
    <Card variant="filled">
      <div class="loading-box">
        <Progress variant="ring" ariaLabel="ワークスペース読み込み中" />
        <h1 class="loading-heading">ワークスペースを読み込み中...</h1>
      </div>
    </Card>
  {:else}
    {#if errorMessage}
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

    <Card
      as="article"
      headingLevel={2}
      title="現地調査 報告書作成"
      icon="description"
    >
      {#snippet headerActions()}
        <div class="aq-cluster header-chips">
          <Chip
            icon="style"
            label={templateSummaryLabel}
            onclick={onopensettings}
          />
          <Badge value="座標非記載" tone="neutral" />
        </div>
      {/snippet}

      <div class="aq-stack aq-gap-4">
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <form
          class="aq-stack aq-gap-3"
          onkeydown={(e) => {
            if (
              e.key === "Enter" &&
              e.target instanceof Element &&
              e.target.closest("[popover]")
            ) {
              e.preventDefault();
            }
          }}
          onsubmit={(e) => {
            e.preventDefault();
            if (canCreateReport) {
              oncreatereport();
            }
          }}
        >
          <div class="meta-grid-2">
            <TextInput
              bind:value={reportDocumentNumber}
              label="文書番号（任意）"
              disabled={isCreatingReport}
            />

            <ControlField label="報告日" htmlFor="report-date-input">
              <input
                id="report-date-input"
                class="native-date-input"
                type="date"
                bind:value={reportDate}
                disabled={isCreatingReport}
              />
            </ControlField>
          </div>

          <div class="meta-grid-3">
            <TextInput
              bind:value={reportTitle}
              label="調査件名"
              required
              disabled={isCreatingReport}
            />

            <TextInput
              bind:value={reportReporter}
              label="報告者名"
              disabled={isCreatingReport}
            />

            <TextInput
              bind:value={reportArea}
              label="対象地区・区分"
              disabled={isCreatingReport}
            />
          </div>

          <TextArea
            bind:value={reportSummary}
            label="調査報告内容・所見"
            rows={5}
            disabled={isCreatingReport}
          />

          {#if IS_TAURI}
            <Card variant="filled">
              <div class="aq-stack aq-gap-3">
                <div class="photo-header-row">
                  <div class="photo-header-meta">
                    <strong class="photo-title">
                      添付現場写真（VRChat フォルダ Read-Only 参照）
                    </strong>
                    <p class="aq-muted aq-truncate photo-dir" title={watchDir}>
                      参照先: <code>{watchDir || "未設定"}</code>
                    </p>
                  </div>
                  <Button
                    variant="outlined"
                    size="sm"
                    icon="refresh"
                    loading={isLoadingPhotos}
                    disabled={isLoadingPhotos || isCreatingReport}
                    onclick={onrefreshphotos}
                  >
                    {isLoadingPhotos ? "走査中..." : "写真一覧を更新"}
                  </Button>
                </div>

                <Select
                  value={selectedPhotoPath ?? ""}
                  options={photoSelectOptions}
                  searchable={vrchatPhotos.length > 6}
                  searchPlaceholder="ファイル名で絞り込み..."
                  full
                  label="PDF に掲載する写真（フラット / 年月サブフォルダ両対応）"
                  ariaLabel="PDF に掲載する現場写真を選択"
                  disabled={isCreatingReport}
                  onchange={handlePhotoSelectChange}
                />

                {#if selectedPhotoPath}
                  <div class="photo-preview-box">
                    {#if isLoadingPhotoPreview}
                      <div class="aq-muted preview-placeholder">
                        プレビューを読み込み中...
                      </div>
                    {:else if selectedPhotoPreviewUrl}
                      <img
                        src={selectedPhotoPreviewUrl}
                        alt="選択中の現場写真プレビュー"
                        class="preview-img"
                      />
                    {:else}
                      <div class="aq-muted preview-placeholder">
                        プレビューを読み込めませんでした
                      </div>
                    {/if}

                    {#if selectedPhoto}
                      <div class="preview-meta">
                        <strong
                          class="aq-truncate"
                          title={selectedPhoto.relativePath}
                        >
                          {selectedPhoto.relativePath}
                        </strong>
                        <span class="aq-muted preview-sub">
                          サイズ:
                          <span class="mono-data">
                            {ReportService.formatBytes(selectedPhoto.sizeBytes)}
                          </span>
                          / 更新:
                          <span class="mono-data">
                            {ReportService.formatTimestamp(
                              selectedPhoto.modifiedAt,
                            )}
                          </span>
                        </span>
                        <div class="aq-cluster">
                          {#if selectedPhoto.poseCached}
                            <Badge
                              value="撮影時座標キャッシュ済（非記載）"
                              tone="primary"
                            />
                          {:else}
                            <Badge value="座標: 未取得" tone="neutral" />
                          {/if}
                        </div>
                      </div>
                    {/if}
                  </div>

                  <Checkbox
                    bind:checked={copyPhotoLocally}
                    disabled={isCreatingReport}
                    label="控えフォルダへメタデータ除去済み写真コピーを保存する（元ファイル完全非破壊）"
                  />
                {/if}
              </div>
            </Card>
          {:else}
            <Callout tone="info" title="ブラウザプレビュー表示">
              ブラウザ表示では Discord 貼り付け用 Markdown
              テキストの作成・コピーおよびテンプレート編集が利用できます。PDF
              保存・VRChat 写真参照はデスクトップアプリ版をご利用ください。
            </Callout>
          {/if}

          <div class="aq-cluster submit-row">
            {#if IS_TAURI}
              <Button
                type="submit"
                variant="filled"
                icon="picture_as_pdf"
                loading={isCreatingReport}
                disabled={!canCreateReport}
              >
                {isCreatingReport
                  ? "PDF 生成中..."
                  : "報告書作成（オフライン PDF 保存）"}
              </Button>
            {/if}

            <Button
              variant="outlined"
              icon="content_copy"
              onclick={oncopydiscord}
            >
              Discord 用テキストをコピー
            </Button>

            <Badge
              value={`${discordCharCount} / ${discordMaxChars} 文字`}
              tone={discordCharCount > discordMaxChars ? "error" : "neutral"}
            />
          </div>
        </form>

        <Accordion
          title="Discord 貼り付け用 Markdown プレビュー（座標非記載）"
          icon="article"
        >
          <pre class="discord-pre">{discordMarkdownPreview}</pre>
        </Accordion>

        {#if lastReportResult}
          <Callout
            tone="success"
            title={`公文書 PDF 作成完了（${lastReportResult.pageCount} ページ）`}
          >
            <div class="aq-stack aq-gap-2">
              <div class="aq-truncate" title={lastReportResult.record.pdfPath}>
                PDF: <code>{lastReportResult.record.pdfPath}</code>
              </div>
              <div class="aq-cluster">
                <Button
                  variant="outlined"
                  size="sm"
                  icon="picture_as_pdf"
                  onclick={() => onopenpdf(lastReportResult.record.pdfPath)}
                >
                  PDF を開く
                </Button>
                <Button
                  variant="outlined"
                  size="sm"
                  icon="folder_open"
                  onclick={() => onopenpath(lastReportResult.record.rootDir)}
                >
                  保存フォルダを開く
                </Button>
              </div>
            </div>
          </Callout>
        {/if}
      </div>
    </Card>

    {#if IS_TAURI}
      <Card as="article" headingLevel={2} title="調査中モード" icon="sensors">
        {#snippet headerActions()}
          <Badge
            value={surveyModeLabel}
            tone={surveyMode ? "primary" : "neutral"}
          />
        {/snippet}

        <div class="survey-status-grid">
          <div class="aq-stack aq-gap-2">
            <Switch
              checked={surveyMode}
              disabled={isBusy}
              label="VRChat 写真フォルダ監視と OSC 現在地受信を有効化"
              description={`セッション開始なしでいつでも報告書を作成できます（写真監視: ${isMonitoring ? "稼働中" : "停止中"}）`}
              onchange={(checked) => ontogglesurveymode(checked)}
            />
          </div>

          <div class="count-card">
            <span class="aq-muted count-caption">撮影座標キャッシュ</span>
            <div class="count-value">
              <span class="mono-data">{cachedPhotoCount}</span>
              <span class="count-unit">枚</span>
            </div>
          </div>
        </div>
      </Card>
    {/if}
  {/if}
</section>

<style>
  .count-caption {
    font-size: 0.78rem;
  }

  .count-card {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    min-inline-size: 9.5rem;
    padding: var(--aq-space-3) var(--aq-space-4);
    background-color: var(--surface-container-low);
    border-radius: var(--aq-radius-md);
  }

  .count-unit {
    margin-inline-start: 0.25rem;
    font-size: 0.85rem;
    font-weight: 500;
  }

  .count-value {
    display: inline-flex;
    align-items: baseline;
    margin-block-start: 0.15rem;
    font-size: 1.85rem;
    font-weight: 700;
    line-height: 1.2;
  }

  .discord-pre {
    max-block-size: 14rem;
    margin: 0;
    padding: var(--aq-space-3);
    overflow: auto;
    font-size: 0.82rem;
    white-space: pre-wrap;
    word-break: break-word;
    background-color: var(--surface-container-low);
    border-radius: var(--aq-radius-sm);
  }

  .header-chips {
    align-items: center;
  }

  .loading-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--aq-space-3);
    padding-block: var(--aq-space-6);
    text-align: center;
  }

  .loading-heading {
    margin: 0;
    font-size: 1.05rem;
    font-weight: 600;
  }

  .meta-grid-2 {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--aq-space-3);
  }

  .meta-grid-3 {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--aq-space-3);
  }

  .native-date-input {
    inline-size: 100%;
    min-block-size: 2.5rem;
    padding-inline: var(--aq-space-3);
    font: inherit;
    color: var(--on-surface);
    background-color: var(--surface);
    border: 1px solid var(--outline);
    border-radius: var(--aq-radius-sm);
  }

  .photo-dir {
    margin: 0.15rem 0 0;
    font-size: 0.8rem;
  }

  .photo-header-meta {
    flex: 1 1 14rem;
    min-inline-size: 0;
  }

  .photo-header-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--aq-space-2);
  }

  .photo-preview-box {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--aq-space-3);
  }

  .photo-title {
    font-size: 0.88rem;
  }

  .preview-img {
    max-inline-size: 100%;
    max-block-size: 11rem;
    object-fit: contain;
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-sm);
  }

  .preview-meta {
    display: flex;
    flex: 1 1 14rem;
    flex-direction: column;
    gap: var(--aq-space-1);
    min-inline-size: 0;
    font-size: 0.84rem;
  }

  .preview-placeholder {
    padding-block: var(--aq-space-2);
    font-size: 0.85rem;
  }

  .preview-sub {
    font-size: 0.8rem;
  }

  .report-page {
    padding-block-end: var(--aq-space-6);
  }

  .submit-row {
    align-items: center;
  }

  .survey-status-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--aq-space-4);
  }

  @media (max-width: 720px) {
    .meta-grid-2,
    .meta-grid-3,
    .survey-status-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
