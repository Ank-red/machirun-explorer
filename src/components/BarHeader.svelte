<!-- アプリ上部の 4 タブ切替・設定ダイアログ起動ボタン・調査中モード・OSC 状態表示ヘッダーバー -->
<script lang="ts">
  import BrandWordmark from "./BrandWordmark.svelte";
  import { KEYSHORTCUT_SETTINGS } from "../core/keyboard.ts";
  import { IS_TAURI } from "../core/platform.ts";
  import type {
    AppMode,
    OscRelayRole,
    SettingsCategoryId,
  } from "../core/types.ts";

  const TABS: { id: AppMode; label: string; icon: string; title: string }[] = [
    {
      id: "report",
      label: "報告書",
      icon: "description",
      title: "汎用公文書 PDF 作成・Discord コピー・調査中モード切替",
    },
    {
      id: "map",
      label: "地図",
      icon: "map",
      title: "クラウド地図の自動読込・背景切替・経路探索・現在地表示",
    },
    {
      id: "history",
      label: "履歴",
      icon: "history",
      title: "作成済み報告書の確認・PDF 閲覧・Discord コピー",
    },
    {
      id: "info",
      label: "ガイド",
      icon: "menu_book",
      title: "使い方ガイド・ソフトウェア情報・変更履歴",
    },
  ];

  let {
    currentMode = "report",
    settingsOpen = false,
    surveyMode = false,
    surveyModeLabel = "待機中 (OFF)",
    isOscListening = false,
    oscRelayRole = "stopped",
    hasPose = false,
    oscStatusLabel = "OSC 停止中",
    hasAvailableUpdate = false,
    availableVersion = null,
    onchangemode,
    onopensettings,
  }: {
    currentMode?: AppMode;
    settingsOpen?: boolean;
    surveyMode?: boolean;
    surveyModeLabel?: string;
    isOscListening?: boolean;
    oscRelayRole?: OscRelayRole;
    hasPose?: boolean;
    oscStatusLabel?: string;
    hasAvailableUpdate?: boolean;
    availableVersion?: string | null;
    onchangemode: (mode: AppMode) => void;
    onopensettings: (categoryId?: SettingsCategoryId) => void;
  } = $props();
</script>

<header class="transparent app-header">
  <nav class="responsive toolbar elevate padding app-toolbar">
    <button
      type="button"
      class="transparent brand-slot"
      aria-label="Machirun Explorer ホーム（報告書タブ）へ"
      onclick={() => onchangemode("report")}
    >
      <BrandWordmark height="1.25rem" />
    </button>

    <div class="mode-switch" role="tablist" aria-label="画面切替">
      {#each TABS as tab (tab.id)}
        <button
          type="button"
          role="tab"
          aria-selected={currentMode === tab.id}
          class={currentMode === tab.id
            ? "primary small tab-btn"
            : "border small tab-btn"}
          title={tab.title}
          onclick={() => onchangemode(tab.id)}
        >
          <i>{tab.icon}</i>
          <span>{tab.label}</span>
        </button>
      {/each}
    </div>

    <div class="max spacer"></div>

    <div class="header-actions">
      {#if IS_TAURI}
        {#if hasAvailableUpdate && availableVersion}
          <button
            type="button"
            class="chip small primary no-margin"
            onclick={() => onopensettings("about")}
          >
            <i>system_update</i>
            <span class="mono-data">v{availableVersion}</span>
          </button>
        {/if}

        <span
          class={[
            "chip small no-margin",
            oscRelayRole === "conflict" && "error-container",
            oscRelayRole !== "conflict" &&
              isOscListening &&
              hasPose &&
              "primary",
            oscRelayRole !== "conflict" && isOscListening && !hasPose && "fill",
            oscRelayRole !== "conflict" && !isOscListening && "border",
          ]}
        >
          <i
            >{oscRelayRole === "conflict"
              ? "warning"
              : isOscListening
                ? "wifi_tethering"
                : "wifi_tethering_off"}</i
          >
          <span>{oscStatusLabel}</span>
        </span>

        <span
          class={["chip small no-margin", surveyMode ? "primary" : "border"]}
        >
          <i>{surveyMode ? "sensors" : "sensors_off"}</i>
          <span>{surveyModeLabel}</span>
        </span>
      {/if}

      <button
        type="button"
        class={settingsOpen ? "primary small tab-btn" : "border small tab-btn"}
        aria-haspopup="dialog"
        aria-expanded={settingsOpen}
        aria-keyshortcuts={KEYSHORTCUT_SETTINGS}
        aria-label="設定ダイアログを開く"
        title="テンプレート・フォルダ・OSC・VR・ソフトウェア情報 (Ctrl+,)"
        onclick={() => onopensettings()}
      >
        <i>tune</i>
        <span>設定</span>
      </button>
    </div>
  </nav>
</header>

<style>
  .app-header {
    align-items: center;
    block-size: auto;
    display: flex;
    flex-direction: column;
    inset-block-start: 0;
    max-width: 100%;
    padding: 0.45rem 0.65rem 0.25rem;
    position: sticky;
    z-index: 100;
  }

  .app-toolbar {
    align-self: center;
    block-size: auto;
    flex-wrap: wrap;
    gap: 0.45rem;
    max-inline-size: 72rem;
    min-block-size: 3.25rem;
    min-width: 0;
    padding: 0.45rem 0.6rem;
    width: 100%;
  }

  .brand-slot {
    align-items: center;
    block-size: auto;
    display: inline-flex;
    flex-shrink: 0;
    margin: 0;
    min-inline-size: 0;
    padding: 0.2rem 0.35rem 0.2rem 0.15rem;
  }

  .header-actions {
    align-items: center;
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.35rem;
    justify-content: flex-end;
    min-width: 0;
  }

  .mode-switch {
    align-items: center;
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.3rem;
    min-width: 0;
  }

  .tab-btn {
    margin: 0;
    padding-inline: 0.7rem;
  }

  @media (max-width: 960px) {
    .brand-slot {
      display: none;
    }
  }

  @media (max-width: 720px) {
    .app-toolbar {
      justify-content: flex-start;
      row-gap: 0.45rem;
    }

    .spacer {
      display: none;
    }

    .header-actions {
      justify-content: flex-start;
      width: 100%;
    }
  }

  @media (max-width: 440px) {
    .app-header {
      padding: 0.35rem 0.4rem 0.2rem;
    }

    .app-toolbar {
      padding: 0.35rem 0.45rem;
    }

    .brand-slot {
      display: inline-flex;
    }

    .mode-switch {
      display: grid;
      gap: 0.25rem;
      grid-template-columns: repeat(4, minmax(0, 1fr));
      width: 100%;
    }

    .tab-btn {
      flex-direction: column;
      font-size: 0.7rem;
      gap: 0.1rem;
      height: auto;
      line-height: 1.1;
      min-inline-size: 0;
      padding: 0.35rem 0.2rem;
    }

    .tab-btn i {
      font-size: 1.1rem;
    }
  }
</style>
