<script lang="ts">
  // ⛔⛔ THE FREALLY INTRO: THE ICON ALONE (the owner, 2026-11-30: "i just want the icon for the intro
  // of the app, and i want it the same size as the intro picture/blender render is even now, just
  // remove everything accept for the image"). The animated scene and its beat are gone: the beat was
  // made from purchased sample packs and its melody from a purchased loop, and a sample pack's licence
  // never allows its sounds inside an app (the global rule *No purchased sample, ever*). The icon shows
  // still and silent, at the size the scene drew it (`window.css`' `.splash-icon`), for STILL_MS, then
  // fades out. A new intro comes later, made only from the app's own sounds.
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  import { HOLD_MS } from "../intro-kit/core/intro.js";

  import face from "../../src-tauri/icons/freally_app_icon.png";

  /** Rust's watchdog closes the window at `SPLASH_MS` = this + LEAVE_MS, should the page never say it
   *  is done. `splash_window.test.ts` holds the three together. */
  const PLAY_MS = 8020;
  /** The fade on the way out. ⛔ Must match `--leave-duration` in `window.css`. */
  const LEAVE_MS = 420;
  /** How long the icon shows before the fade: the old intro's length, this app's value in the
   *  intro kit (the owner, 2026-12-01: "stay there … as long as the intro was before … and then
   *  go to the app"). It held 0.9 s until 2026-12-03. */
  const STILL_MS = HOLD_MS["file-manager"];

  void PLAY_MS;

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
    playing = true;
    hold = setTimeout(finish, STILL_MS);
  });

  // Both timers, the fade's too (Gemini's review, B-113).
  onDestroy(() => {
    clearTimeout(hold);
    clearTimeout(leave);
  });
</script>

<div class="splash-stage" data-playing={playing} data-leaving={leaving}>
  <!-- Decorative, in a window with no interface: the app's window is what gets announced. -->
  <img src={face} alt="" draggable="false" class="splash-icon" data-testid="splash-figure" />
</div>
