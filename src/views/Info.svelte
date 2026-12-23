<!-- 使い方ガイド・ソフトウェア情報画面（内蔵 README ガイド＋共通更新・ライセンス・変更履歴） -->
<script lang="ts">
  import { SettingsAboutPanel } from "@ankred/toolkit-ui/svelte";
  import BrandWordmark from "../components/BrandWordmark.svelte";
  import UpdatePanel from "../components/UpdatePanel.svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type { InfoState } from "../states/infoState.svelte.ts";
  import type {
    AvailableUpdateInfo,
    UpdateProgressEvent,
  } from "../core/types.ts";

  const APP_ICON_URL = `${import.meta.env.BASE_URL}icon.svg`;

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

<section class="info-container" {@attach delegateExternalLinks}>
  <article class="border round info-card">
    <div class="row wrap card-header">
      <div class="title-area max">
        <h1 class="no-margin wordmark-row">
          <BrandWordmark height="1.6rem" label={info.title} />
        </h1>
        <div class="row wrap badge-row">
          <span class="chip small primary bold mono-data">v{info.version}</span>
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
  </article>

  {#if info.readmeHtml}
    <article class="border round info-card">
      <h2 class="no-margin section-heading">
        <i>menu_book</i>
        <span>使い方・概要ガイド</span>
      </h2>
      <div class="section-body readme-content">
        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
        {@html info.readmeHtml}
      </div>
    </article>
  {/if}

  <article class="border round info-card">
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
          <h3 class="no-margin subsection-heading">
            <i aria-hidden="true">system_update</i>
            <span>ソフトウェア更新</span>
          </h3>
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
        {/if}
      {/snippet}
    </SettingsAboutPanel>
  </article>
</section>

<style>
  .action-btn {
    margin: 0;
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

  .info-card {
    margin: 0;
    padding: 1.25rem 1.35rem;
  }

  .info-container {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    margin: 0 auto;
    max-inline-size: 72rem;
    padding-bottom: 2rem;
  }

  .link-actions {
    gap: 0.45rem;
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

  .section-body {
    margin-top: 0.95rem;
  }

  .section-heading {
    align-items: center;
    display: inline-flex;
    font-size: 1.05rem;
    font-weight: 600;
    gap: 0.45rem;
    line-height: 1.35;
    min-width: 0;
  }

  .subsection-heading {
    align-items: center;
    display: inline-flex;
    font-size: 0.95rem;
    font-weight: 600;
    gap: 0.4rem;
    line-height: 1.3;
  }

  .title-area {
    min-width: 0;
  }

  .wordmark-row {
    align-items: center;
    display: flex;
    font-size: 1rem;
    line-height: 1;
    min-block-size: 1.85rem;
  }
</style>
