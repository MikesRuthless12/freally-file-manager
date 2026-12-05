<script lang="ts">
  // ⛔⛔ THE FREALLY INTRO, from 2026-12-04: the app's logo with freallyproducts.com's scanner
  // sweeping down it twice (2 s each), silent, on the app's first run only, then the app (the owner: "the image for the actual intro
  // using the same thing as the website does on the freallyproducts.com main page with the logo
  // …, where that scanner type of bar goes down it and then starts back at the top, it can do that
  // like 4 times and then go right into the app"; "no music, nothing else"). The intro kit's `scan`
  // layer, synced into `src/intro-kit/`, never edited here. Reduced motion: the kit's still.
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  import { LEAVE_MS, mountScan, scanLength } from "../intro-kit/scan/scan.js";
  import "../intro-kit/scan/scan.css";

  import face from "../../src-tauri/icons/freally_app_icon.png";

  // Rust's watchdog closes the window at `SPLASH_MS` = SCAN_MS + LEAVE_MS, should the page never
  // say it is done. `splash_window.test.ts` holds the kit, the stylesheet and Rust together.

  let stage: HTMLDivElement;
  let playing = $state(false);
  let leaving = $state(false);
  let done = false;
  let hold: ReturnType<typeof setTimeout> | undefined;
  let leave: ReturnType<typeof setTimeout> | undefined;

  function finish() {
    leaving = true;
    leave = setTimeout(() => {
      if (done) return;
      done = true;
      void invoke("splash_finished", { playedThrough: true });
    }, LEAVE_MS);
  }

  onMount(() => {
    // Decorative, in a window with no interface: the app's window is what gets announced.
    mountScan(stage, { logo: face });
    playing = true;
    const reducedMotion =
      typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
    hold = setTimeout(finish, scanLength({ reducedMotion }));
  });

  // Both timers, the fade's too (Gemini's review, B-113).
  onDestroy(() => {
    clearTimeout(hold);
    clearTimeout(leave);
  });
</script>

<div
  class="splash-stage"
  bind:this={stage}
  data-playing={playing}
  data-leaving={leaving}
  data-testid="splash-figure"
></div>
