<!-- 作成済み報告書履歴一覧・PDF 閲覧・Discord Markdown コピー画面 -->
<script lang="ts">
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

<section class="history-container">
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

  {#if IS_TAURI}
    <article class="border round padding">
      <div class="row wrap folder-bar">
        <div class="max folder-meta">
          <div class="small-text muted">報告書控え保存先フォルダ</div>
          <div class="small-text bold truncate" title={reportsBaseDir}>
            {reportsBaseDir || "未設定"}
          </div>
        </div>
        <button
          type="button"
          class="border small"
          disabled={!reportsBaseDir}
          onclick={() => onopenpath(reportsBaseDir)}
        >
          <i>folder_open</i>
          <span>保存先を開く</span>
        </button>
      </div>
    </article>
  {/if}

  <article class="border round padding">
    <div class="row wrap header-row">
      <h1 class="max no-margin section-heading">
        <i>history</i>
        <span>作成済み報告書一覧</span>
      </h1>
      {#if IS_TAURI}
        <button
          type="button"
          class="circle transparent small"
          aria-label="報告書一覧を再読込"
          disabled={isLoadingReports}
          onclick={onrefreshreports}
        >
          <i>refresh</i>
        </button>
      {/if}
    </div>

    <div class="small-space"></div>

    {#if !IS_TAURI}
      <p class="small-text muted no-margin">
        ローカル保存済みの報告書履歴一覧・PDF
        閲覧はデスクトップアプリ版で利用できます。
      </p>
    {:else if isLoadingReports}
      <p class="small-text muted no-margin">報告書履歴を読み込み中...</p>
    {:else if localReports.length === 0}
      <p class="small-text muted no-margin">
        作成済みの報告書はまだありません。「報告書」タブから PDF
        を作成するとここに表示されます。
      </p>
    {:else}
      <ul class="report-list">
        {#each localReports as report (report.id)}
          <li class="report-row fill round">
            <div class="report-info">
              <div class="row wrap title-line">
                <span class="bold truncate">
                  {report.title || report.id}
                </span>
                {#if report.organizationName}
                  <span
                    class="chip tiny border org-chip"
                    title={report.organizationName}
                  >
                    <span class="truncate">{report.organizationName}</span>
                  </span>
                {/if}
                <span class="chip tiny border">
                  {report.poseStatus === "cached"
                    ? "座標キャッシュあり"
                    : "座標未取得"}
                </span>
              </div>
              <div class="small-text muted truncate">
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
              <div class="small-text muted truncate">
                {#if report.sourcePhotoName}
                  写真: <code>{report.sourcePhotoName}</code> /
                {/if}
                <span class="mono-data"
                  >{ReportService.formatBytes(report.totalBytes)}</span
                >
              </div>
            </div>

            <div class="row wrap row-actions">
              <button
                type="button"
                class={copiedReportId === report.id
                  ? "primary small"
                  : "border small"}
                onclick={() => oncopydiscord(report)}
              >
                <i>{copiedReportId === report.id ? "check" : "content_copy"}</i>
                <span>
                  {copiedReportId === report.id ? "コピー済" : "Discord コピー"}
                </span>
              </button>

              {#if report.hasPdf}
                <button
                  type="button"
                  class="border small"
                  onclick={() => onopenpdf(report.pdfPath)}
                >
                  <i>picture_as_pdf</i>
                  <span>PDF</span>
                </button>
              {/if}

              <button
                type="button"
                class="border small"
                onclick={() => onopenpath(report.rootDir)}
              >
                <i>folder_open</i>
                <span>フォルダ</span>
              </button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </article>
</section>

<style>
  .error-banner {
    margin: 0;
  }

  .folder-bar {
    align-items: center;
    gap: 0.75rem;
  }

  .folder-meta {
    min-width: 0;
  }

  .header-row {
    align-items: center;
    gap: 0.5rem;
  }

  .history-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 72rem;
    padding-bottom: 2rem;
  }

  .muted {
    opacity: 0.78;
  }

  .org-chip {
    max-inline-size: 100%;
    min-width: 0;
  }

  .report-info {
    display: flex;
    flex: 1 1 14rem;
    flex-direction: column;
    gap: 0.2rem;
    min-width: 0;
  }

  .report-list {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .report-row {
    align-items: center;
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    padding: 0.7rem 0.9rem;
  }

  .row-actions {
    gap: 0.45rem;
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

  .title-line {
    gap: 0.4rem;
    min-width: 0;
  }

  .truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
