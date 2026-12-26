/**
 * ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス。
 */
import { createTauriWindowAdapter } from "@ankred/toolkit-ui/tauri";
import {
  applyBeerCssColorMode,
  applyBeerCssThemeColor,
} from "@ankred/toolkit-ui/theme";
import type { TitlebarWindowAdapter } from "@ankred/toolkit-ui/types";
import { readStorageString, writeStorageString } from "../core/platform.ts";

/** カラーモードを永続化する localStorage キー */
const COLOR_MODE_STORAGE_KEY = "explorer_color_mode";

/** Machirun Explorer のブランドテーマカラー */
const DEFAULT_THEME_COLOR = "#80801f";

/**
 * ボーダーレスウィンドウ操作アダプタ・テーマ切替を管理する状態クラス
 */
export class WindowState {
  /** ウィンドウが現在最大化状態かどうか */
  isMaximized = $state<boolean>(false);

  /** 現在のカラーモード（ダーク / ライト） */
  colorMode = $state<"dark" | "light">("dark");

  /** Tauri ウィンドウ操作アダプタ */
  readonly windowAdapter: TitlebarWindowAdapter = createTauriWindowAdapter();

  /**
   * テーマ復元・最大化状態の同期を開始する
   * @returns アンマウント時のクリーンアップ関数
   */
  mount(): () => void {
    this.restoreColorMode();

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

  /** ダークモードとライトモードを切り替えて永続化する */
  toggleColorMode(): void {
    this.colorMode = this.colorMode === "dark" ? "light" : "dark";
    this.applyColorMode();
    writeStorageString(COLOR_MODE_STORAGE_KEY, this.colorMode);
  }

  /** 画面を再読み込みする */
  reloadPage(): void {
    if (!this.windowAdapter) return;
    window.location.reload();
  }

  private restoreColorMode(): void {
    const saved = readStorageString(COLOR_MODE_STORAGE_KEY);
    if (saved === "dark" || saved === "light") {
      this.colorMode = saved;
    }
    this.applyColorMode();
  }

  private applyColorMode(): void {
    applyBeerCssColorMode(this.colorMode);
    applyBeerCssThemeColor(DEFAULT_THEME_COLOR);
  }
}
