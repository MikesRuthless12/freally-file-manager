import { mount } from "svelte";
import Splash from "./Splash.svelte";
import "./window.css";

// ⛔ No fleet cursor here. The intro's window lets every click and move through to the desktop
// and the apps under it (`splash.rs`), so the pointer over it is the person's own, never the
// ring (owner, 2026-11-22: "ensure that it doesn't turn my cursor into a circle with a dot in
// the middle").

const target = document.getElementById("splash-root");
if (!target) throw new Error("missing #splash-root");

export default mount(Splash, { target });
