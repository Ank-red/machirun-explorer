<!-- 作成済み報告書履歴一覧・PDF 閲覧・Discord Markdown コピー画面 -->
<script lang="ts">
  import {
    Badge,
    Button,
    Callout,
    Card,
    ControlRow,
    IconButton,
  } from "aquarim/svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import { ReportService } from "../core/report.ts";
  import type { ReportRecordSummary } from "../core/types.ts";

  let {
    reportsBaseDir = "",
    localReports = [],
    isLoadingReports = false,
    copiedReportId = null,
    errorMessage = "",
    onrefreshreports,
    onopenpath,
    onopenpdf,
    oncopydiscord,
    onclearerror,
  }: {
    reportsBaseDir: string;
    localReports: ReportRecordSummary[];
    isLoadingReports: boolean;
    copiedReportId: string | null;
    errorMessage: string;
    onrefreshreports: () => void;
    onopenpath: (path: string) => void;
    onopenpdf: (path: string) => void;
    oncopydiscord: (report: ReportRecordSummary) => void;
    onclearerror: () => void;
  } = $props();
</script>

<section class="aq-stack aq-gap-4 history-page" aria-label="作成済み報告書履歴">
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

  {#if IS_TAURI}
    <Card variant="outlined">
      <ControlRow
        icon="folder"
        label="報告書控え保存先フォルダ"
        description={reportsBaseDir || "未設定"}
      >
        <Button
          variant="outlined"
          size="sm"
          icon="folder_open"
          disabled={!reportsBaseDir}
          onclick={() => onopenpath(reportsBaseDir)}
        >
          保存先を開く
        </Button>
      </ControlRow>
    </Card>
  {/if}

  <Card as="article" headingLevel={2} title="作成済み報告書一覧" icon="history">
    {#snippet headerActions()}
      {#if IS_TAURI}
        <IconButton
          icon="refresh"
          size="sm"
          variant="outlined"
          ariaLabel="報告書一覧を再読込"
          disabled={isLoadingReports}
          onclick={onrefreshreports}
        />
      {/if}
    {/snippet}

    {#if !IS_TAURI}
      <p class="aq-muted empty-text">
        ローカル保存済みの報告書履歴一覧・PDF
        閲覧はデスクトップアプリ版で利用できます。
      </p>
    {:else if isLoadingReports}
      <p class="aq-muted empty-text">報告書履歴を読み込み中...</p>
    {:else if localReports.length === 0}
      <p class="aq-muted empty-text">
        作成済みの報告書はまだありません。「報告書」タブから PDF
        を作成するとここに表示されます。
      </p>
    {:else}
      <ul class="report-list">
        {#each localReports as report (report.id)}
          <li class="report-row">
            <div class="report-info">
              <div class="aq-cluster title-line">
                <strong class="aq-truncate report-title">
                  {report.title || report.id}
                </strong>
                {#if report.organizationName}
                  <Badge value={report.organizationName} tone="secondary" />
                {/if}
                <Badge
                  value={report.poseStatus === "cached"
                    ? "座標キャッシュあり"
                    : "座標未取得"}
                  tone={report.poseStatus === "cached" ? "primary" : "neutral"}
                />
              </div>

              <div class="aq-muted aq-truncate meta-line">
                {#if report.documentNumber}
                  <span class="mono-data">{report.documentNumber}</span> /
                {/if}
                <span class="mono-data">{report.reportDate}</span>
                {#if report.reporter}
                  <span> / 報告者: {report.reporter}</span>
                {/if}
                {#if report.area}
                  <span> / 区分: {report.area}</span>
                {/if}
              </div>

              <div class="aq-muted aq-truncate meta-line">
                {#if report.sourcePhotoName}
                  写真: <code>{report.sourcePhotoName}</code> /
                {/if}
                <span class="mono-data">
                  {ReportService.formatBytes(report.totalBytes)}
                </span>
              </div>
            </div>

            <div class="aq-cluster row-actions">
              <Button
                variant={copiedReportId === report.id ? "filled" : "outlined"}
                size="sm"
                icon={copiedReportId === report.id ? "check" : "content_copy"}
                onclick={() => oncopydiscord(report)}
              >
                {copiedReportId === report.id ? "コピー済" : "Discord コピー"}
              </Button>

              {#if report.hasPdf}
                <Button
                  variant="outlined"
                  size="sm"
                  icon="picture_as_pdf"
                  onclick={() => onopenpdf(report.pdfPath)}
                >
                  PDF
                </Button>
              {/if}

              <Button
                variant="outlined"
                size="sm"
                icon="folder_open"
                onclick={() => onopenpath(report.rootDir)}
              >
                フォルダ
              </Button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </Card>
</section>

<style>
  .empty-text {
    margin: 0;
    font-size: 0.88rem;
  }

  .history-page {
    padding-block-end: var(--aq-space-6);
  }

  .meta-line {
    font-size: 0.8rem;
  }

  .report-info {
    display: flex;
    flex: 1 1 15rem;
    flex-direction: column;
    gap: 0.2rem;
    min-inline-size: 0;
  }

  .report-list {
    display: flex;
    flex-direction: column;
    gap: var(--aq-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .report-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--aq-space-3);
    padding: var(--aq-space-3) var(--aq-space-4);
    background-color: var(--surface-container-low);
    border: 1px solid var(--outline-variant);
    border-radius: var(--aq-radius-md);
  }

  .report-title {
    font-size: 0.94rem;
  }

  .row-actions {
    align-items: center;
  }

  .title-line {
    align-items: center;
  }
</style>
