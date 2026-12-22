<!-- ソフトウェア情報・自動更新（デスクトップ限定）・内蔵ガイド・ライセンス・変更履歴画面 -->
<script lang="ts">
  import BrandWordmark from "../components/BrandWordmark.svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type { InfoState } from "../states/infoState.svelte.ts";
  import type {
    AvailableUpdateInfo,
    UpdateProgressEvent,
  } from "../core/types.ts";

  let {
    info,
    availableUpdate = $bindable<AvailableUpdateInfo | null>(null),
    availableMajorUpdate = $bindable<AvailableUpdateInfo | null>(null),
    isUpdating = false,
    updateProgress = 0,
    updateProgressEvent = null,
    onupdate,
    onmajorupdate,
  }: {
    info: InfoState;
    availableUpdate?: AvailableUpdateInfo | null;
    availableMajorUpdate?: AvailableUpdateInfo | null;
    isUpdating?: boolean;
    updateProgress?: number;
    updateProgressEvent?: UpdateProgressEvent | null;
    onupdate?: () => void;
    onmajorupdate?: () => void;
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

<section class="info-container">
  <article class="border round info-card">
    <div class="row wrap card-header">
      <div class="title-area max">
        <div class="row compact-row wordmark-row">
          <BrandWordmark height="1.6rem" label={info.title} />
        </div>
        <div class="row wrap badge-row">
          <span class="chip small primary bold">v{info.version}</span>
          <span class="chip small border">{info.license}</span>
          <span class="small-text muted">by {info.authorName}</span>
        </div>
      </div>

      <div class="row wrap link-actions">
        {#if info.repositoryUrl}
          <button
            type="button"
            class="border small action-btn"
            onclick={() => info.openExternalUrl(info.repositoryUrl)}
          >
            <i>code</i>
            <span>GitHub</span>
          </button>
        {/if}
        {#if info.issuesUrl}
          <button
            type="button"
            class="border small action-btn"
            onclick={() => info.openExternalUrl(info.issuesUrl)}
          >
            <i>bug_report</i>
            <span>Issues</span>
          </button>
        {/if}
        {#if info.homepageUrl && info.homepageUrl !== info.repositoryUrl}
          <button
            type="button"
            class="border small action-btn"
            onclick={() => info.openExternalUrl(info.homepageUrl)}
          >
            <i>public</i>
            <span>公式サイト</span>
          </button>
        {/if}
      </div>
    </div>

    {#if info.description}
      <p class="no-margin small-text muted description-text">
        {info.description}
      </p>
    {/if}
  </article>

  {#if IS_TAURI}
    <article class="border round info-card">
      <div class="row wrap card-header">
        <h6 class="max no-margin section-heading">
          <i>system_update</i>
          <span>ソフトウェア更新</span>
        </h6>

        <div class="row wrap channel-controls">
          <div
            class="channel-toggle-group"
            role="group"
            aria-label="更新チャンネル"
          >
            {#each info.channelOptions as opt (opt.value)}
              <button
                type="button"
                class={info.updateChannel === opt.value
                  ? "primary small action-btn"
                  : "border small action-btn"}
                aria-pressed={info.updateChannel === opt.value}
                disabled={info.isCheckingUpdate || isUpdating}
                onclick={() => {
                  if (info.updateChannel !== opt.value) {
                    void info.changeChannel(
                      opt.value,
                      (summary) => {
                        availableUpdate = summary.sameMajor;
                        availableMajorUpdate = summary.majorUpgrade;
                      },
                      isUpdating,
                    );
                  }
                }}
              >
                <span>{opt.label}</span>
              </button>
            {/each}
          </div>

          <button
            type="button"
            class="border small action-btn"
            disabled={info.isCheckingUpdate || isUpdating}
            onclick={() =>
              info.checkUpdate((summary) => {
                availableUpdate = summary.sameMajor;
                availableMajorUpdate = summary.majorUpgrade;
              }, isUpdating)}
          >
            <i>refresh</i>
            <span>{info.isCheckingUpdate ? "確認中..." : "更新を確認"}</span>
          </button>
        </div>
      </div>

      <div class="section-body">
        {#if info.isCheckingUpdate}
          <div class="status-panel fill round row compact-row small-text muted">
            <progress class="circle small"></progress>
            <span>最新リリースを確認しています...</span>
          </div>
        {:else if isUpdating}
          <div class="status-panel fill round download-box">
            <div class="row compact-row">
              <span class="small-text bold max">
                アップデートをダウンロード・適用しています...
              </span>
              <span class="small-text bold tabular">{updateProgress}%</span>
            </div>
            <progress value={updateProgress} max="100"></progress>
            {#if downloadBytesLabel}
              <div class="small-text muted tabular">{downloadBytesLabel}</div>
            {/if}
          </div>
        {:else if availableUpdate}
          <div class="status-panel fill round update-ready">
            <div class="row wrap card-header">
              <div class="max min-zero">
                <div class="bold">
                  新しいバージョン v{availableUpdate.version} が利用可能です
                </div>
                <div class="small-text muted top-margin">
                  現在: v{info.version}
                  {#if availableUpdate.date}
                    / 公開日: {availableUpdate.date}
                  {/if}
                </div>
              </div>
              <button
                type="button"
                class="primary small action-btn"
                disabled={isUpdating}
                onclick={() => onupdate?.()}
              >
                <i>download</i>
                <span>更新して再起動</span>
              </button>
            </div>
          </div>
        {:else if info.updateErrorMessage}
          <div class="status-panel error-container round small-text">
            {info.updateErrorMessage}
          </div>
        {:else if info.updateStatusMessage}
          <div class="status-panel fill round small-text">
            {info.updateStatusMessage}
          </div>
        {:else}
          <div class="status-panel fill round small-text muted">
            「更新を確認」で最新リリースを確認できます。
          </div>
        {/if}

        {#if !info.isCheckingUpdate && !isUpdating && availableMajorUpdate}
          <div class="status-panel round major-panel">
            <div class="row wrap card-header">
              <div class="max min-zero">
                <strong>大型アップデート v{availableMajorUpdate.version}</strong
                >
              </div>
              <button
                type="button"
                class="border small action-btn"
                disabled={availableUpdate !== null || isUpdating}
                onclick={() => onmajorupdate?.()}
              >
                <i>upgrade</i>
                <span>大型更新を適用</span>
              </button>
            </div>
          </div>
        {/if}
      </div>
    </article>
  {/if}

  {#if info.readmeHtml}
    <article class="border round info-card">
      <h6 class="no-margin section-heading">
        <i>menu_book</i>
        <span>使い方・概要ガイド</span>
      </h6>
      <div class="section-body readme-content" {@attach delegateExternalLinks}>
        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
        {@html info.readmeHtml}
      </div>
    </article>
  {/if}

  <article class="border round info-card">
    <h6 class="no-margin section-heading">
      <i>gavel</i>
      <span>ライセンス・サードパーティ帰属表示</span>
    </h6>
    <div class="section-body attribution-list">
      {#each info.licenseAttributions as item (item.name)}
        <div class="attribution-row fill round">
          <div class="max min-zero">
            <div class="row wrap compact-row">
              <strong class="truncate">{item.name}</strong>
              <span class="chip tiny border">{item.license}</span>
            </div>
            <p class="small-text muted no-margin top-margin">
              {item.description}
            </p>
          </div>
          {#if item.url}
            <button
              type="button"
              class="border small action-btn"
              onclick={() => info.openExternalUrl(item.url)}
            >
              <i>open_in_new</i>
              <span>詳細</span>
            </button>
          {/if}
        </div>
      {/each}
    </div>
  </article>

  <article class="border round info-card">
    <h6 class="no-margin section-heading">
      <i>history</i>
      <span>変更履歴</span>
    </h6>
    <div class="section-body">
      {#if info.sections.length === 0}
        <div class="status-panel fill round small-text muted">
          表示対象の変更履歴がありません。
        </div>
      {:else}
        <div class="changelog-list">
          {#each info.sections as sec, idx (`${sec.version}-${idx}`)}
            <details class="release-details fill round" open={idx === 0}>
              <summary class="release-summary">
                <span class="chip small primary bold no-margin"
                  >{sec.version}</span
                >
                {#if sec.date}
                  <span class="small-text muted">{sec.date}</span>
                {/if}
              </summary>
              <div class="release-body">
                {#each sec.categories as cat (cat.key)}
                  <div class="changelog-group">
                    <span class="chip tiny border category-chip"
                      >{cat.label}</span
                    >
                    <ul class="commit-list no-margin">
                      {#each cat.commits as commit, commitIdx (`${commit.hash}-${commitIdx}`)}
                        <li class="commit-item small-text">
                          <span class="max commit-msg">{commit.message}</span>
                          <code class="commit-hash muted">{commit.hash}</code>
                        </li>
                      {/each}
                    </ul>
                  </div>
                {/each}
              </div>
            </details>
          {/each}
        </div>
      {/if}
    </div>
  </article>
</section>

<style>
  .action-btn {
    margin: 0;
  }

  .attribution-list {
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
  }

  .attribution-row {
    align-items: center;
    display: flex;
    flex-wrap: wrap;
    gap: 0.85rem;
    padding: 0.85rem 1rem;
  }

  .badge-row {
    align-items: center;
    gap: 0.45rem;
    margin-top: 0.45rem;
  }

  .card-header {
    align-items: center;
    gap: 0.75rem;
  }

  .category-chip {
    align-self: flex-start;
    margin: 0;
  }

  .changelog-group {
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .changelog-list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .channel-controls {
    align-items: center;
    gap: 0.5rem;
  }

  .channel-toggle-group {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .commit-hash {
    flex-shrink: 0;
    font-size: 0.74rem;
  }

  .commit-item {
    align-items: baseline;
    display: flex;
    gap: 0.75rem;
    justify-content: space-between;
  }

  .commit-list {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    list-style: disc;
    padding-left: 1.35rem;
  }

  .commit-msg {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .compact-row {
    align-items: center;
    gap: 0.45rem;
  }

  .description-text {
    line-height: 1.55;
    margin-top: 0.85rem;
  }

  .download-box,
  .update-ready {
    display: flex;
    flex-direction: column;
    gap: 0.7rem;
  }

  .info-card {
    margin: 0;
    padding: 1.25rem 1.35rem;
  }

  .info-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 68rem;
    padding-bottom: 2rem;
  }

  .link-actions {
    gap: 0.45rem;
  }

  .major-panel {
    border: 1px solid rgba(245, 158, 11, 0.55);
    margin-top: 0.75rem;
  }

  .min-zero {
    min-width: 0;
  }

  .muted {
    opacity: 0.78;
  }

  .readme-content {
    line-height: 1.7;
    overflow-wrap: anywhere;
  }

  .readme-content :global(h1),
  .readme-content :global(h2),
  .readme-content :global(h3) {
    font-weight: 700;
    line-height: 1.35;
    margin: 1.15rem 0 0.5rem;
  }

  .readme-content :global(img) {
    border-radius: 0.5rem;
    display: block;
    height: auto;
    margin: 0.75rem 0;
    max-width: 100%;
  }

  .readme-content :global(pre) {
    overflow-x: auto;
    padding: 0.75rem 0.9rem;
  }

  .release-body {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    padding: 0.2rem 1rem 1rem;
  }

  .release-details {
    overflow: hidden;
  }

  .release-summary {
    align-items: center;
    cursor: pointer;
    display: flex;
    gap: 0.75rem;
    padding: 0.8rem 1rem;
    user-select: none;
  }

  .section-body {
    margin-top: 0.95rem;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    gap: 0.45rem;
    min-width: 0;
  }

  .status-panel {
    line-height: 1.5;
    padding: 0.9rem 1rem;
  }

  .tabular {
    font-variant-numeric: tabular-nums;
  }

  .title-area {
    min-width: 0;
  }

  .top-margin {
    margin-top: 0.3rem;
  }

  .wordmark-row {
    min-block-size: 1.85rem;
  }

  .truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
