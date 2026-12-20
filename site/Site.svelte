<script lang="ts">
  import { onMount } from "svelte";
  import {
    formatAssetSize,
    formatReleaseDate,
  } from "../src/core/siteReleases.ts";
  import { SiteReleaseState } from "../src/states/siteReleaseState.svelte.ts";

  const site = new SiteReleaseState();

  onMount(() => {
    site.mount();
  });
</script>

<div class="site-shell">
  <header class="site-header surface-container">
    <div class="site-header-inner">
      <div class="brand-group">
        <img
          src="./icon.svg"
          alt="Machirun Explorer アイコン"
          class="brand-icon"
          width="32"
          height="32"
        />
        <div class="brand-titles">
          <span class="bold brand-name">{site.appTitle}</span>
          <span class="chip tiny border no-margin">v{site.appVersion}</span>
        </div>
      </div>

      <div class="header-actions">
        <a
          class="button border small action-btn"
          href={site.passengerPortalUrl}
          target="_blank"
          rel="noopener noreferrer"
        >
          <i>map</i>
          <span>Machirun ポータル</span>
        </a>
        <button
          type="button"
          class="border circle small action-btn"
          aria-label={site.colorMode === "dark"
            ? "ライトテーマへ切り替え"
            : "ダークテーマへ切り替え"}
          onclick={() => site.toggleColorMode()}
        >
          <i>{site.colorMode === "dark" ? "light_mode" : "dark_mode"}</i>
        </button>
      </div>
    </div>
  </header>

  <main class="site-main">
    <article class="border round hero-card surface-container-low">
      <div class="hero-content">
        <div class="hero-badges">
          <span class="chip small primary bold no-margin">
            <i>desktop_windows</i>
            <span>Windows / Linux 対応</span>
          </span>
          <span class="chip small border no-margin">
            <i>description</i>
            <span>汎用公文書 PDF</span>
          </span>
          <span class="chip small border no-margin">
            <i>map</i>
            <span>地図・経路探索</span>
          </span>
          <span class="chip small border no-margin">{site.appLicense}</span>
        </div>

        <h1 class="hero-title no-margin">{site.appTitle}</h1>
        <p class="hero-description no-margin">{site.appDescription}</p>

        <div class="hero-links">
          <a
            class="button primary action-btn"
            href={site.releasesPageUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            <i>download</i>
            <span>GitHub Releases を開く</span>
          </a>
          <a
            class="button border action-btn"
            href={site.repositoryUrl}
            target="_blank"
            rel="noopener noreferrer"
          >
            <i>code</i>
            <span>ソースコード (GitHub)</span>
          </a>
        </div>
      </div>
    </article>

    <div class="section-tabs" role="tablist" aria-label="コンテンツ切替">
      <button
        id="tab-download"
        type="button"
        role="tab"
        aria-selected={site.activeSection === "download"}
        class={[
          "tab-btn",
          site.activeSection === "download" ? "primary" : "border",
        ]}
        onclick={() => site.selectSection("download")}
      >
        <i>download</i>
        <span>ダウンロード</span>
      </button>

      <button
        id="tab-guide"
        type="button"
        role="tab"
        aria-selected={site.activeSection === "guide"}
        class={[
          "tab-btn",
          site.activeSection === "guide" ? "primary" : "border",
        ]}
        onclick={() => site.selectSection("guide")}
      >
        <i>menu_book</i>
        <span>使い方ガイド</span>
      </button>

      <button
        id="tab-changelog"
        type="button"
        role="tab"
        aria-selected={site.activeSection === "changelog"}
        class={[
          "tab-btn",
          site.activeSection === "changelog" ? "primary" : "border",
        ]}
        onclick={() => site.selectSection("changelog")}
      >
        <i>history</i>
        <span>変更履歴</span>
      </button>
    </div>

    {#if site.activeSection === "download"}
      <div class="panel-stack">
        <article class="border round site-card">
          <div class="card-header-row">
            <h2 class="section-heading no-margin">
              <i>install_desktop</i>
              <span>最新インストーラのダウンロード</span>
            </h2>
            <div
              class="channel-switch"
              role="group"
              aria-label="リリースチャンネル"
            >
              <button
                type="button"
                class={[
                  "small action-btn",
                  site.selectedChannel === "stable" ? "primary" : "border",
                ]}
                onclick={() => site.selectChannel("stable")}
              >
                <span>安定版</span>
                {#if site.stableRelease}
                  <span class="tag-hint">{site.stableRelease.tagName}</span>
                {/if}
              </button>
              <button
                type="button"
                class={[
                  "small action-btn",
                  site.selectedChannel === "pre-release" ? "primary" : "border",
                ]}
                onclick={() => site.selectChannel("pre-release")}
              >
                <span>プレリリース</span>
                {#if site.prerelease}
                  <span class="tag-hint">{site.prerelease.tagName}</span>
                {/if}
              </button>
            </div>
          </div>

          <div class="section-body">
            {#if site.isLoading}
              <div class="status-box fill round loading-row">
                <progress class="circle small"></progress>
                <span class="small-text muted"
                  >リリース情報を取得しています...</span
                >
              </div>
            {:else if site.errorMessage}
              <div class="status-box fill round error-guide">
                <div class="error-header">
                  <i>{site.isRateLimited ? "hourglass_top" : "cloud_off"}</i>
                  <strong>リリース情報の自動取得に失敗しました</strong>
                </div>
                <p class="small-text muted no-margin">{site.errorMessage}</p>
                <div class="fallback-actions">
                  <a
                    class="button primary small action-btn"
                    href={site.releasesPageUrl}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    <i>open_in_new</i>
                    <span>GitHub Releases から直接ダウンロード</span>
                  </a>
                </div>
              </div>
            {:else if site.activeRelease}
              <div class="release-meta-bar fill round">
                <div class="release-meta-main">
                  <span class="chip small primary bold no-margin">
                    {site.activeRelease.tagName}
                  </span>
                  {#if site.activeRelease.publishedAt}
                    <span class="small-text muted">
                      公開日: {formatReleaseDate(
                        site.activeRelease.publishedAt,
                      )}
                    </span>
                  {/if}
                </div>
                <a
                  class="button border small action-btn"
                  href={site.activeRelease.htmlUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  <i>open_in_new</i>
                  <span>リリースページ</span>
                </a>
              </div>

              {#if site.activeRelease.installers.length > 0}
                <div class="installer-grid">
                  {#each site.activeRelease.installers as asset (asset.name)}
                    <a
                      class="installer-card surface-container-low border round"
                      href={asset.downloadUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      <div class="installer-top">
                        <i class="primary-text">{asset.icon}</i>
                        <div class="installer-info">
                          <span class="bold installer-title"
                            >{asset.platformLabel}</span
                          >
                          <span class="small-text muted">{asset.hint}</span>
                        </div>
                      </div>
                      <div class="installer-footer">
                        <code class="installer-file">{asset.name}</code>
                        {#if asset.sizeBytes > 0}
                          <span class="chip tiny border no-margin">
                            {formatAssetSize(asset.sizeBytes)}
                          </span>
                        {/if}
                      </div>
                    </a>
                  {/each}
                </div>
              {/if}

              {#if site.activeRelease.body}
                <details class="release-notes-details fill round">
                  <summary class="small-text bold details-summary">
                    {site.activeRelease.tagName} のリリースノート
                  </summary>
                  <pre class="release-notes-pre small-text">{site.activeRelease
                      .body}</pre>
                </details>
              {/if}
            {:else}
              <div class="status-box fill round small-text muted">
                選択中のチャンネルには公開済みリリースがありません。
              </div>
            {/if}
          </div>
        </article>

        <article class="border round site-card">
          <h2 class="section-heading no-margin">
            <i>checklist</i>
            <span>動作環境</span>
          </h2>
          <div class="section-body env-grid">
            <div class="env-item fill round">
              <div class="bold env-title">
                <i>desktop_windows</i>
                <span>Windows 10 / 11 (x64)</span>
              </div>
              <p class="small-text muted no-margin">
                <code>*_x64-setup.exe</code> を実行して導入できます。自動アップデートに対応しています。
              </p>
            </div>
            <div class="env-item fill round">
              <div class="bold env-title">
                <i>terminal</i>
                <span>Linux (x86_64)</span>
              </div>
              <p class="small-text muted no-margin">
                <code>.AppImage</code>・<code>.deb</code>・<code>.rpm</code> から選択できます。
              </p>
            </div>
          </div>
        </article>
      </div>
    {:else if site.activeSection === "guide"}
      <article class="border round site-card">
        <h2 class="section-heading no-margin">
          <i>menu_book</i>
          <span>使い方ガイド</span>
        </h2>
        {#if site.guideTocItems.length > 0}
          <nav class="toc-bar" aria-label="ガイド目次">
            {#each site.guideTocItems as item (item.id)}
              <a class="chip small border no-margin" href={`#${item.id}`}>
                {item.text}
              </a>
            {/each}
          </nav>
        {/if}
        <div class="section-body readme-content">
          {#if site.readmeHtml}
            <!-- eslint-disable-next-line svelte/no-at-html-tags -->
            {@html site.readmeHtml}
          {:else}
            <p class="small-text muted">
              使い方ガイドの読み込みデータがありません。
            </p>
          {/if}
        </div>
      </article>
    {:else}
      <article class="border round site-card">
        <h2 class="section-heading no-margin">
          <i>history</i>
          <span>変更履歴</span>
        </h2>
        <div class="section-body">
          {#if site.changelogSections.length === 0}
            <div class="status-box fill round small-text muted">
              表示可能な変更履歴がありません。
            </div>
          {:else}
            <div class="changelog-list">
              {#each site.changelogSections as sec, idx (`${sec.version}-${idx}`)}
                <details
                  class="release-notes-details fill round"
                  open={idx === 0}
                >
                  <summary class="details-summary">
                    <span class="chip small primary bold no-margin"
                      >{sec.version}</span
                    >
                    {#if sec.date}
                      <span class="small-text muted">{sec.date}</span>
                    {/if}
                  </summary>
                  <div class="changelog-body">
                    {#each sec.categories as cat (cat.key)}
                      <div class="changelog-group">
                        <span class="chip tiny border category-chip"
                          >{cat.label}</span
                        >
                        <ul class="commit-list no-margin">
                          {#each cat.commits as commit (commit.hash)}
                            <li class="commit-item small-text">
                              <span class="commit-msg">{commit.message}</span>
                              <code class="commit-hash muted"
                                >{commit.hash}</code
                              >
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
    {/if}
  </main>

  <footer class="site-footer surface-container-low">
    <div class="site-footer-inner">
      <div class="footer-meta">
        <div class="bold">{site.appTitle} ({site.appLicense})</div>
        <div class="small-text muted">
          Copyleft 🄯 ANKRED All Rights Reversed.
        </div>
      </div>

      <nav class="footer-links" aria-label="関連リンク">
        <a
          href={site.passengerPortalUrl}
          target="_blank"
          rel="noopener noreferrer"
          class="footer-link"
        >
          <i>map</i>
          <span>Machirun ポータル</span>
        </a>
        <a
          href={site.releasesPageUrl}
          target="_blank"
          rel="noopener noreferrer"
          class="footer-link"
        >
          <i>download</i>
          <span>Releases</span>
        </a>
        <a
          href={site.repositoryUrl}
          target="_blank"
          rel="noopener noreferrer"
          class="footer-link"
        >
          <i>code</i>
          <span>GitHub</span>
        </a>
        <a
          href={site.issuesUrl}
          target="_blank"
          rel="noopener noreferrer"
          class="footer-link"
        >
          <i>bug_report</i>
          <span>Issues</span>
        </a>
      </nav>
    </div>
  </footer>
</div>
