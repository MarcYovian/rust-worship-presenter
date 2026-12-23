import { applyRouteDocumentClasses, resolveCurrentBrowserRoute } from "./lib/router";

// Synchronously apply `obs-transparent` on <html> BEFORE styles/Svelte mount (zero dark flash in OBS).
const initialRoute = resolveCurrentBrowserRoute();
applyRouteDocumentClasses(initialRoute);

import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";

const app = mount(App, {
  target: document.getElementById("app")!,
  props: {
    initialRoute,
  },
});

export default app;
