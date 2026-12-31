<!-- ボーダーレスウィンドウ用のタイトルバー・メニュー・状態バッジ・更新通知ラッパー -->
<script lang="ts">
  import type {
    ResolvedColorMode,
    ThemeMode,
    TitlebarAction,
    TitlebarBadge,
    TitlebarMenu,
    TitlebarWindowAdapter,
  } from "aquarim";
  import { BarTitle as AquarimBarTitle } from "aquarim/svelte";
  import { IS_TAURI } from "../core/platform.ts";
  import type {
    AppMode,
    OscRelayRole,
    SettingsCategoryId,
  } from "../core/types.ts";

  let {
    title = "Machirun Explorer",
    version = "",
    currentMode = "report",
    settingsOpen = false,
    surveyMode = false,
    surveyModeLabel = "待機中 (OFF)",
    isOscListening = false,
    oscRelayRole = "stopped",
    hasPose = false,
    oscStatusLabel = "OSC 停止中",
    isVrOverlayRunning = false,
    isMaximized = false,
    themeMode = "dark",
    colorMode = "dark",
    hasAvailableUpdate = false,
    availableVersion = null,
    windowAdapter,
    ontogglemaximize,
    onchangemode,
    onopensettings,
    ontogglecolormode,
    onflipcolormode,
    onreload,
    ontogglesurveymode,
    ontoggleosc,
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
    surveyModeLabel?: string;
    isOscListening?: boolean;
    oscRelayRole?: OscRelayRole;
    hasPose?: boolean;
    oscStatusLabel?: string;
    isVrOverlayRunning: boolean;
    isMaximized: boolean;
    themeMode?: ThemeMode;
    colorMode: ResolvedColorMode;
    hasAvailableUpdate: boolean;
    availableVersion: string | null;
    windowAdapter: TitlebarWindowAdapter;
    ontogglemaximize: () => void;
    onchangemode: (mode: AppMode) => void;
    onopensettings: (categoryId?: SettingsCategoryId) => void;
    ontogglecolormode: () => void;
    onflipcolormode?: () => void;
    onreload: () => void;
    ontogglesurveymode: () => void;
    ontoggleosc: () => void;
    ontogglevroverlay: () => void;
    oncheckupdates: () => void;
    onopenrepository: () => void;
    onopenissues: () => void;
  } = $props();

  function resolveOscBadgeTone(
    role: OscRelayRole,
    listening: boolean,
    receivingPose: boolean,
  ): TitlebarBadge["tone"] {
    if (role === "conflict") return "error";
    if (!listening) return "neutral";
    return receivingPose ? "primary" : "secondary";
  }

  function resolveOscBadgeIcon(role: OscRelayRole, listening: boolean): string {
    if (role === "conflict") return "warning";
    return listening ? "wifi_tethering" : "wifi_tethering_off";
  }

  const badges = $derived<readonly TitlebarBadge[]>(
    IS_TAURI
      ? [
          {
            id: "osc-status",
            label: oscStatusLabel,
            icon: resolveOscBadgeIcon(oscRelayRole, isOscListening),
            tone: resolveOscBadgeTone(oscRelayRole, isOscListening, hasPose),
            title: "OSC 受信の設定を開く",
            onClick: () => onopensettings("osc"),
          },
          {
            id: "survey-mode",
            label: surveyModeLabel,
            icon: surveyMode ? "sensors" : "sensors_off",
            tone: surveyMode ? "primary" : "neutral",
            title: "クリックで調査中モードを切り替え",
            onClick: ontogglesurveymode,
          },
        ]
      : [],
  );

  function buildViewMenu(): TitlebarMenu {
    return {
      id: "view",
      label: "表示",
      items: [
        {
          id: "mode-report",
          label: "報告書",
          icon: "description",
          role: "menuitemradio",
          checked: !settingsOpen && currentMode === "report",
          onSelect: () => onchangemode("report"),
        },
        {
          id: "mode-map",
          label: "地図",
          icon: "map",
          role: "menuitemradio",
          checked: !settingsOpen && currentMode === "map",
          onSelect: () => onchangemode("map"),
        },
        {
          id: "mode-history",
          label: "履歴",
          icon: "history",
          role: "menuitemradio",
          checked: !settingsOpen && currentMode === "history",
          onSelect: () => onchangemode("history"),
        },
        { kind: "separator" },
        {
          id: "open-settings",
          label: "設定...",
          icon: "tune",
          shortcut: "Ctrl+,",
          checked: settingsOpen,
          onSelect: () => onopensettings(),
        },
        {
          id: "toggle-theme",
          label:
            colorMode === "dark" ? "ライトテーマへ切替" : "ダークテーマへ切替",
          icon: colorMode === "dark" ? "light_mode" : "dark_mode",
          onSelect: onflipcolormode ?? ontogglecolormode,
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
  }

  function buildToolsMenu(): TitlebarMenu {
    return {
      id: "tools",
      label: "ツール",
      dot: surveyMode || isOscListening || isVrOverlayRunning,
      items: [
        {
          id: "toggle-survey-mode",
          label: surveyMode
            ? "調査中モードを OFF にする"
            : "調査中モードを ON にする",
          icon: surveyMode ? "sensors_off" : "sensors",
          dot: surveyMode,
          onSelect: ontogglesurveymode,
        },
        {
          id: "toggle-osc",
          label: isOscListening ? "OSC 受信を停止" : "OSC 受信を開始",
          icon: isOscListening ? "wifi_tethering_off" : "wifi_tethering",
          dot: isOscListening,
          onSelect: ontoggleosc,
        },
        {
          id: "toggle-vr-overlay",
          label: isVrOverlayRunning
            ? "VR オーバーレイを停止"
            : "VR オーバーレイを開始",
          icon: "vrpano",
          dot: isVrOverlayRunning,
          onSelect: ontogglevroverlay,
        },
      ],
    };
  }

  function buildHelpMenu(): TitlebarMenu {
    return {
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
          label: "ソフトウェア情報・使い方ガイド",
          icon: "info",
          onSelect: () => onopensettings("about"),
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
  }

  const menus = $derived<readonly TitlebarMenu[]>(
    IS_TAURI
      ? [buildViewMenu(), buildToolsMenu(), buildHelpMenu()]
      : [buildViewMenu(), buildHelpMenu()],
  );

  const actions = $derived<readonly TitlebarAction[]>([
    ...(IS_TAURI && hasAvailableUpdate && availableVersion
      ? [
          {
            id: "available-update",
            label: `v${availableVersion}`,
            icon: "system_update",
            tone: "primary" as const,
            variant: "chip" as const,
            title: `新しいバージョン v${availableVersion} が利用可能です`,
            onClick: () => onopensettings("about"),
          },
        ]
      : []),
    {
      id: "open-settings-action",
      icon: "settings",
      ariaLabel: "設定を開く",
      title: "設定 (Ctrl+,)",
      active: settingsOpen,
      onClick: () => onopensettings(),
    },
  ]);
</script>

<AquarimBarTitle
  {title}
  {version}
  icon="explore"
  position="flow"
  visibility="always"
  enableShortcuts={false}
  showThemeToggle={true}
  {themeMode}
  onToggleTheme={ontogglecolormode}
  {menus}
  {badges}
  {actions}
  {windowAdapter}
  legacyHeightCssVar="--explorer-titlebar-height"
/>
