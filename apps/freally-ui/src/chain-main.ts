import { mount } from "svelte";

// ⛔ The Freally UI kit's two themes come first (`src/ui-kit`), then the
// fleet's cursor (`src/cursor-kit`), as in the main window (`main.ts`).
import "./ui-kit/theme.css";
// Settings ▸ Accessibility: the kit's colour-vision, high-contrast, motion and forced-colours layer.
import "./ui-kit/a11y.css";
import "./cursor-kit/cursor.css";
// Every checkbox and radio: off gray, under the pointer white, on green (17.5j).
import "./styles/toggles.css";

import { mountCursor } from "./cursor-kit/cursor.js";
import ChainPanel from "./lib/components/ChainPanel.svelte";
import { getSettings } from "./lib/ipc";
import { applyTheme, followSavedTheme } from "./lib/theme";

// Roadmap 17.5aj — one panel of the copy chain: a copy Freally took from
// Explorer, in a small window of its own (`src-tauri/src/copy_chain.rs`).
const target = document.getElementById("app");
if (!target) {
  throw new Error("Freally File Manager v1.1.0: missing #app mount point for the copy chain");
}

applyTheme();
// The theme chosen in Settings, and the OS's while it's Auto (B-113): the
// panel draws its own bar in the theme's colours.
followSavedTheme(getSettings);
// Before the first render: the system's arrow and hand never show.
mountCursor();

export default mount(ChainPanel, { target });
