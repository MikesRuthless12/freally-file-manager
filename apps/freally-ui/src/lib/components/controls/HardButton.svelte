<script lang="ts">
  // ⛔⛔ THE COMMAND KEY (roadmap 17.5c) — Freally Sourcerer's `hardware/HardButton.svelte`, itself Freally Oscillate's `hardware/HardButton.tsx` (Freally Flipcopy's),
  // ported to Svelte 5 (Build 5.9, TASK-027; owner, 2026-10-06: "all my apps will have the same
  // exact blender based controls").
  //
  // A real `<button>`, its focus, its keys and its name all the browser's, drawn with the
  // playbook's rendered key behind its label. Hover lifts the cap's sheen; a press plays the cap
  // down and back with a ring of light blooming round it; ⚠ reduced motion keeps the press (the cap
  // down) without the bloom. ⚠ Three slices, so the key's rounded ends keep the render's
  // proportions (`hardware.json`'s `slice`): the ends at the key's height, the middle stretching to
  // the one width every key shares (`--hard-key-w`).
  //
  // ⛔ Disabled means disabled: Chromium and WebView2 hand a disabled button its pointer events
  // (only `click` is withheld), so every handler asks first: no lift, no press, no bloom, and none
  // of the caller's handlers reached. A key disabled while hovered or held goes back to rest.
  // ⛔ A press is let go when the key or the window loses focus: Enter clicks on key-DOWN, so a
  // click that moves focus sends the key-up elsewhere.
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  import { art, BUTTON, FRAME_MS, frameRow, PRESS_DOWN, PRESS_UP, reducedMotion, rowPosition } from "./art";

  interface Props extends Omit<HTMLButtonAttributes, "class" | "children"> {
    children: Snippet;
    /** The one action a place is for: its label in the accent. */
    primary?: boolean;
  }

  let { children, primary, disabled, ...rest }: Props = $props();

  let frame = $state("rest");
  /** Held down: what reduced motion shows, as the cap down with no bloom. */
  let held = $state(false);
  let timers: ReturnType<typeof setTimeout>[] = [];
  let hover = false;
  let down = false;

  const off = $derived(disabled === true);

  function clear() {
    for (const t of timers) clearTimeout(t);
    timers = [];
  }

  function play(frames: readonly string[], then: () => string) {
    clear();
    frames.forEach((name, i) => {
      timers.push(setTimeout(() => (frame = name), i * FRAME_MS));
    });
    timers.push(setTimeout(() => (frame = then()), frames.length * FRAME_MS));
  }

  function up() {
    down = false;
    held = false;
    if (reducedMotion()) frame = hover ? "hover" : "rest";
    else play(PRESS_UP, () => (hover ? "hover" : "rest"));
  }

  function press() {
    down = true;
    held = true;
    // ⚠ reduced motion keeps the press, the cap down, without the bloom
    if (!reducedMotion()) play(PRESS_DOWN, () => PRESS_DOWN[PRESS_DOWN.length - 1] ?? "rest");
  }

  /** Lets go of a press whose key-up or pointer-up will never come here. */
  function release() {
    if (down) up();
  }

  // ⛔ Disabled while hovered or held: back to rest, at once.
  $effect(() => {
    if (!off) return;
    clear();
    hover = false;
    down = false;
    held = false;
    frame = "rest";
  });

  // ⚠ The window's blur, only while held: a listener per key for the life of the page would be a
  // hundred listeners for a moment that is one key's.
  $effect(() => {
    if (!held) return;
    const onWindowBlur = () => release();
    window.addEventListener("blur", onWindowBlur);
    return () => window.removeEventListener("blur", onWindowBlur);
  });

  $effect(() => clear);

  // ⛔ A disabled key is drawn at rest whatever its press state says.
  const shown = $derived(off ? "rest" : frame);
  const row = $derived(rowPosition(frameRow(shown)));
  const image = art(BUTTON.atlas);
</script>

<!-- ⚠ One literal class and no caller's: every key is the same key, and a place that needs to
     arrange keys styles its own container. A caller's `data-testid` and other attributes arrive. -->
<button
  type="button"
  {...rest}
  disabled={off}
  class="freally-hard-button"
  data-primary={primary === true ? true : undefined}
  data-frame={shown}
  data-held={off ? false : held}
  onpointerenter={(e) => {
    if (off) return;
    hover = true;
    if (frame === "rest") frame = "hover";
    rest.onpointerenter?.(e);
  }}
  onpointerleave={(e) => {
    if (off) return;
    hover = false;
    // ⛔ pressed, slid off and let go elsewhere: the key comes back up
    if (down) up();
    else if (frame === "hover") frame = "rest";
    rest.onpointerleave?.(e);
  }}
  onpointerdown={(e) => {
    if (off) return;
    if (e.button === 0) press();
    rest.onpointerdown?.(e);
  }}
  onpointerup={(e) => {
    if (off) return;
    up();
    rest.onpointerup?.(e);
  }}
  onpointercancel={(e) => {
    if (off) return;
    up();
    rest.onpointercancel?.(e);
  }}
  onclick={(e) => {
    if (off) return;
    rest.onclick?.(e);
  }}
  onkeydown={(e) => {
    if (off) return;
    if ((e.key === "Enter" || e.key === " ") && !e.repeat) press();
    rest.onkeydown?.(e);
  }}
  onkeyup={(e) => {
    if (off) return;
    if (e.key === "Enter" || e.key === " ") up();
    rest.onkeyup?.(e);
  }}
  onblur={(e) => {
    // ⛔ Focus gone mid-press: its key-up goes elsewhere.
    release();
    rest.onblur?.(e);
  }}
>
  <span class="freally-hard-button-face" aria-hidden="true">
    <span class="freally-hard-button-end" style:background-image={image} style:background-position={`0 ${row}`}></span>
    <span class="freally-hard-button-middle" style:background-image={image} style:background-position={`50% ${row}`}></span>
    <span class="freally-hard-button-end" style:background-image={image} style:background-position={`100% ${row}`}></span>
  </span>
  <span class="freally-hard-button-label">{@render children()}</span>
</button>
