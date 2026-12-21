/**
 * Machirun Explorer フロントエンド起動エントリポイント（`document.body` 直下へマウント）。
 */
import "@fontsource-variable/noto-sans-jp";
import "beercss";
import "material-dynamic-colors";
import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";

const app = mount(App, {
  target: document.body,
});

export default app;
