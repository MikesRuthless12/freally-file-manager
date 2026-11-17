import { mount } from "svelte";
import Splash from "./Splash.svelte";
import "./window.css";
import { mountCursor } from "../cursor-kit/cursor.js";
import "../cursor-kit/cursor.css";

// The fleet cursor, before the first render, as in `main.ts`: the system's arrow never shows over
// the intro's window either.
mountCursor();

const target = document.getElementById("splash-root");
if (!target) throw new Error("missing #splash-root");

export default mount(Splash, { target });
