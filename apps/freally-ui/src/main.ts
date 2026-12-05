import { mount } from "svelte";

// ⛔ The Freally UI kit's two themes come first (`src/ui-kit`, synced from
// `Freally Bugs/ui-kit`): light and dark on Freally green, as tokens.
import "./ui-kit/theme.css";
// Settings ▸ Accessibility: the kit's colour-vision, high-contrast, motion and forced-colours layer.
import "./ui-kit/a11y.css";
// ⛔ The fleet's cursor, the ring and its dot (`src/cursor-kit`, synced from
// `Freally Bugs/cursor-kit`). Its ink is the kit's `--color-primary-ink`.
import "./cursor-kit/cursor.css";
// ⛔ The fleet's display (`src/plot-kit`, synced from `Freally Bugs/plot-kit`):
// every drawing from data wears its pen. After the tokens, which it follows.
import "./plot-kit/css/plot.css";
// The fleet's EULA form (`Freally Bugs/eula-kit`), after the app's tokens.
import "./eula-kit/css/eula.css";
// Every checkbox and radio: off gray, under the pointer white, on green (17.5j).
import "./styles/toggles.css";
// The hardware set's rendered key and switch (17.5c), after the toggles they set apart.
import "./styles/controls.css";
import { preloadInterfaceSounds } from "./lib/fx/sound";

import App from "./App.svelte";
import { mountCursor } from "./cursor-kit/cursor.js";
import { applyTheme } from "./lib/theme";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Freally File Manager v1.1.0: missing #app mount point");
}

// The theme named before anything is drawn, so the window never opens in
// the other one for a frame.
applyTheme();
// Before the first render, on `<body>`: the system's arrow and hand never
// show, not even for a frame.
mountCursor();

const app = mount(App, { target });

export default app;

// Roadmap 17.5e: the interface sounds decoded at the first touch, before any
// move needs one (an audio graph may start only after a gesture).
for (const kind of ["pointerdown", "keydown"] as const)
  window.addEventListener(kind, () => void preloadInterfaceSounds(), { once: true, capture: true });
