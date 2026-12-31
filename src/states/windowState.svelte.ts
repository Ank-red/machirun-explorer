/** ボーダーレスウィンドウ操作アダプタ・テーマモード・HCT シードカラーを管理する状態クラス。 */
import { applySeedThemeToDocument, ThemeController } from "aquarim";
import type {
  ResolvedColorMode,
  ThemeMode,
  TitlebarWindowAdapter,
} from "aquarim";
import { createTauriWindowAdapter } from "aquarim/tauri";

/** カラーモードを永続化する localStorage キー */
const COLOR_MODE_STORAGE_KEY = "explorer_color_mode";

/** Machirun Explorer のブランドテーマカラー（HCT シード） */
const DEFAULT_THEME_COLOR = "#80801f";

/** ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス */
export class WindowState {
  /** ウィンドウが現在最大化状態かどうか */
  isMaximized = $state<boolean>(false);

  /** 選択中のテーマモード（ダーク / ライト / システム連動） */
  themeMode = $state<ThemeMode>("dark");

  /** 解決済みの実効カラーモード（ダーク / ライト） */
  colorMode = $state<ResolvedColorMode>("dark");

  /** Tauri ウィンドウ操作アダプタ */
  readonly windowAdapter: TitlebarWindowAdapter = createTauriWindowAdapter();

  private readonly themeController = new ThemeController({
    storageKey: COLOR_MODE_STORAGE_KEY,
    defaultMode: "dark",
    allowSystem: true,
    defaultSeedColor: DEFAULT_THEME_COLOR,
  });

  /**
   * テーマ復元・OS テーマ追従・最大化状態の同期を開始する
   *
   * @returns アンマウント時のクリーンアップ関数
   */
  mount(): () => void {
    this.themeMode = this.themeController.restore();
    this.colorMode = this.themeController.resolved;
    applySeedThemeToDocument(DEFAULT_THEME_COLOR);
    this.syncDocumentThemeAttr();

    const stopSystemObserve = this.themeController.observeSystemTheme(
      (mode, resolved) => {
        this.themeMode = mode;
        this.colorMode = resolved;
        this.syncDocumentThemeAttr();
      },
    );

    let disposed = false;
    let unlistenResize: (() => void) | null = null;

    if (this.windowAdapter.isSupported()) {
      const syncMaximized = async (): Promise<void> => {
        const maximized = await this.windowAdapter.isMaximized();
        if (!disposed) {
          this.isMaximized = maximized;
        }
      };

      const initResize = async (): Promise<void> => {
        await syncMaximized();
        const unlisten = await this.windowAdapter.onResized(() => {
          void syncMaximized();
        });
        if (disposed) {
          unlisten();
        } else {
          unlistenResize = unlisten;
        }
      };

      void initResize();
    }

    return () => {
      disposed = true;
      stopSystemObserve();
      unlistenResize?.();
    };
  }

  /** ウィンドウの最大化と元に戻すを切り替える */
  toggleMaximize(): void {
    if (!this.windowAdapter.isSupported()) return;
    void this.windowAdapter
      .toggleMaximize()
      .then(() => this.windowAdapter.isMaximized())
      .then((maximized) => {
        this.isMaximized = maximized;
      });
  }

  /** テーマモードを 3 段階（ダーク / システム連動 / ライト）で巡回切り替えて永続化する */
  toggleColorMode(): void {
    const next = this.themeController.cycle();
    this.themeMode = next.mode;
    this.colorMode = next.resolved;
    this.syncDocumentThemeAttr();
  }

  /** 実効カラーモード（ライト / ダーク）を明示的に反転させて永続化する */
  flipColorMode(): void {
    const target: ResolvedColorMode =
      this.colorMode === "dark" ? "light" : "dark";
    this.colorMode = this.themeController.setMode(target);
    this.themeMode = this.themeController.mode;
    this.syncDocumentThemeAttr();
  }

  /** 画面を再読み込みする */
  reloadPage(): void {
    if (!this.windowAdapter) return;
    window.location.reload();
  }

  private syncDocumentThemeAttr(): void {
    if (typeof document !== "undefined" && document.documentElement) {
      document.documentElement.dataset["theme"] = this.colorMode;
    }
  }
}
