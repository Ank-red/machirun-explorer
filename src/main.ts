/**
 * Machirun Explorer フロントエンド起動エントリポイント（`document.body` 直下へマウント）。
 */
import "@fontsource-variable/noto-sans-jp";
import "@fontsource/monaspace-neon/400.css";
import "@fontsource/monaspace-neon/500.css";
import "@fontsource/monaspace-neon/700.css";
import "beercss";
import "material-dynamic-colors";
import "@ankred/toolkit-ui/styles.css";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";

const app = mount(App, {
  target: document.body,
});

export default app;
