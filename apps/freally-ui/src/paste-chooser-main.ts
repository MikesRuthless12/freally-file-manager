import { mount } from "svelte";

// ⛔ The Freally UI kit's two themes come first (`src/ui-kit`), then the
// fleet's cursor (`src/cursor-kit`), as in the main window (`main.ts`).
import "./ui-kit/theme.css";
// Settings ▸ Accessibility: the kit's colour-vision, high-contrast, motion and forced-colours layer.
import "./ui-kit/a11y.css";
import "./cursor-kit/cursor.css";
import "./styles/toggles.css";

import { mountCursor } from "./cursor-kit/cursor.js";
import PasteChooserWindow from "./lib/components/PasteChooserWindow.svelte";
import { getSettings } from "./lib/ipc";
import { applyTheme, followSavedTheme } from "./lib/theme";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Freally File Manager v1.1.0: missing #app mount point for the paste chooser");
}

applyTheme();
// The theme chosen in Settings, and the OS's while it's Auto (B-113).
followSavedTheme(getSettings);
// Before the first render: the system's arrow and hand never show.
mountCursor();

export default mount(PasteChooserWindow, { target });
