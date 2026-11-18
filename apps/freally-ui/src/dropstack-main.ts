import { mount } from "svelte";

// ⛔ The Freally UI kit's two themes come first (`src/ui-kit`), then the
// fleet's cursor (`src/cursor-kit`), as in the main window (`main.ts`).
import "./ui-kit/theme.css";
import "./cursor-kit/cursor.css";
// Every checkbox and radio: off gray, under the pointer white, on green (17.5j).
import "./styles/toggles.css";
// The hardware set's rendered key and switch (17.5c), after the toggles they set apart.
import "./styles/controls.css";

import { mountCursor } from "./cursor-kit/cursor.js";
import DropStack from "./lib/components/DropStack.svelte";
import { applyTheme } from "./lib/theme";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Freally File Manager v1.0.0: missing #app mount point for Drop Stack");
}

applyTheme();
// Before the first render: the system's arrow and hand never show.
mountCursor();

const win = mount(DropStack, { target });

export default win;
