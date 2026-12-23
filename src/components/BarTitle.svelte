<!-- ボーダーレスウィンドウ用のタイトルバー・メニュー・更新通知ラッパー -->
<script lang="ts">
  import { BarTitle as ToolkitBarTitle } from "@ankred/toolkit-ui/svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type {
    TitlebarAction,
    TitlebarMenu,
    TitlebarWindowAdapter,
  } from "@ankred/toolkit-ui/types";
  import type { AppMode, SettingsCategoryId } from "../core/types.ts";

  let {
    title = "Machirun Explorer",
    version = "",
    currentMode = "report",
    settingsOpen = false,
    surveyMode = false,
    isVrOverlayRunning = false,
    isMaximized = false,
    colorMode = "dark",
    hasAvailableUpdate = false,
    availableVersion = null,
    windowAdapter,
    ontogglemaximize,
    onchangemode,
    onopensettings,
    ontogglecolormode,
    onreload,
    ontogglesurveymode,
    ontogglevroverlay,
    oncheckupdates,
    onopenrepository,
    onopenissues,
  }: {
    title?: string;
    version?: string;
    currentMode: AppMode;
    settingsOpen: boolean;
    surveyMode: boolean;
    isVrOverlayRunning: boolean;
    isMaximized: boolean;
    colorMode: "dark" | "light";
    hasAvailableUpdate: boolean;
    availableVersion: string | null;
    windowAdapter: TitlebarWindowAdapter;
    ontogglemaximize: () => void;
    onchangemode: (mode: AppMode) => void;
    onopensettings: (categoryId?: SettingsCategoryId) => void;
    ontogglecolormode: () => void;
    onreload: () => void;
    ontogglesurveymode: () => void;
    ontogglevroverlay: () => void;
    oncheckupdates: () => void;
    onopenrepository: () => void;
    onopenissues: () => void;
  } = $props();

  const menus = $derived.by<readonly TitlebarMenu[]>(() => {
    const viewMenu: TitlebarMenu = {
      id: "view",
      label: "表示",
      items: [
        {
          id: "mode-report",
          label: "報告書",
          icon: "description",
          selected: !settingsOpen && currentMode === "report",
          onSelect: () => onchangemode("report"),
        },
        {
          id: "mode-map",
          label: "地図",
          icon: "map",
          selected: !settingsOpen && currentMode === "map",
          onSelect: () => onchangemode("map"),
        },
        {
          id: "mode-history",
          label: "履歴",
          icon: "history",
          selected: !settingsOpen && currentMode === "history",
          onSelect: () => onchangemode("history"),
        },
        {
          id: "mode-info",
          label: "情報",
          icon: "info",
          selected: !settingsOpen && currentMode === "info",
          onSelect: () => onchangemode("info"),
        },
        { kind: "separator" },
        {
          id: "open-settings",
          label: "設定...",
          icon: "tune",
          shortcut: "Ctrl+,",
          selected: settingsOpen,
          onSelect: () => onopensettings("template"),
        },
        {
          id: "toggle-theme",
          label:
            colorMode === "dark" ? "ライトテーマへ切替" : "ダークテーマへ切替",
          icon: colorMode === "dark" ? "light_mode" : "dark_mode",
          onSelect: ontogglecolormode,
        },
        ...(IS_TAURI
          ? [
              {
                id: "toggle-maximize",
                label: isMaximized ? "元のサイズに戻す" : "ウィンドウを最大化",
                icon: isMaximized ? "filter_none" : "crop_square",
                onSelect: ontogglemaximize,
              },
            ]
          : []),
        {
          id: "reload",
          label: "画面を再読み込み",
          icon: "refresh",
          onSelect: onreload,
        },
      ],
    };

    const helpMenu: TitlebarMenu = {
      id: "help",
      label: "ヘルプ",
      dot: IS_TAURI && hasAvailableUpdate,
      items: [
        ...(IS_TAURI
          ? [
              {
                id: "check-updates",
                label: "アップデートの確認",
                icon: "system_update",
                badge:
                  hasAvailableUpdate && availableVersion
                    ? `v${availableVersion}`
                    : undefined,
                onSelect: oncheckupdates,
              },
            ]
          : []),
        {
          id: "open-about",
          label: "ソフトウェア情報",
          icon: "info",
          onSelect: () => onopensettings("about"),
        },
        {
          id: "guide-info",
          label: "使い方ガイド",
          icon: "menu_book",
          onSelect: () => onchangemode("info"),
        },
        { kind: "separator" },
        {
          id: "repository",
          label: "GitHub リポジトリ",
          icon: "code",
          onSelect: onopenrepository,
        },
        {
          id: "issues",
          label: "不具合報告・要望 (Issues)",
          icon: "bug_report",
          onSelect: onopenissues,
        },
      ],
    };

    if (!IS_TAURI) {
      return [viewMenu, helpMenu];
    }

    const toolsMenu: TitlebarMenu = {
      id: "tools",
      label: "ツール",
      items: [
        {
          id: "toggle-survey-mode",
          label: surveyMode
            ? "調査中モードを OFF にする"
            : "調査中モードを ON にする",
          icon: surveyMode ? "sensors_off" : "sensors",
          onSelect: ontogglesurveymode,
        },
        {
          id: "toggle-vr-overlay",
          label: isVrOverlayRunning
            ? "VR オーバーレイを停止"
            : "VR オーバーレイを開始",
          icon: "vrpano",
          onSelect: ontogglevroverlay,
        },
      ],
    };

    return [viewMenu, toolsMenu, helpMenu];
  });

  const actions = $derived<readonly TitlebarAction[]>(
    IS_TAURI && hasAvailableUpdate && availableVersion
      ? [
          {
            id: "available-update",
            label: `v${availableVersion}`,
            icon: "system_update",
            tone: "primary",
            variant: "chip",
            title: `新しいバージョン v${availableVersion} が利用可能です`,
            onClick: () => onopensettings("about"),
          },
        ]
      : [],
  );
</script>

<ToolkitBarTitle
  {title}
  {version}
  icon="explore"
  position="flow"
  visibility="always"
  {menus}
  {actions}
  {windowAdapter}
  legacyHeightCssVar="--explorer-titlebar-height"
/>
