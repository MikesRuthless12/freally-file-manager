<script lang="ts">
  // ⛔⛔ THE FREALLY INTRO: THE COPY (the owner, 2026-11-17: "for File Manager, files being copied
  // in the icon with a progressbar"; "i want them all to play their own trap beat though, that is
  // a standard"). The fleet's intro engine (`src/intro-kit/`, synced from `Freally Bugs/intro-kit`,
  // never edited here) plays File Manager's scene on its icon: the F's arm is the progress bar,
  // filled a step on every 808 note; files fly out of the folder along the arrow on the hats; the
  // lock lights on the last downbeat. Its beat: a dark trap beat on the owner's loop.
  //
  // ⚠ Nothing starts until the face has decoded. ⛔ Reduced motion: the icon still and silent for
  // STILL_MS. ⛔ No WebGL2: the still picture, so the window never fails to the desktop.
  import { onDestroy, onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  import face from "../../src-tauri/icons/freally_app_icon.png";
  import { createIntro, loadImage, type Intro } from "../intro-kit/core/intro.js";
  import music from "../intro-kit/scene-file-manager/music.json";
  import sound from "../intro-kit/scene-file-manager/intro.wav";
  import { fileManagerScene, type IntroMusic } from "../intro-kit/scene-file-manager/scene.js";

  /** How long the intro plays, ms: its scene's own length. `splash_window.test.ts` holds it to
   *  the scene, to the stylesheet and to Rust's `SPLASH_MS`. */
  const PLAY_MS = 8020;
  /** The fade on the way out. ⛔ Must match `--leave-duration` in `window.css`. */
  const LEAVE_MS = 420;
  /** Reduced motion: the still, this long. */
  const STILL_MS = 900;
  /** How long the face may take before the still is shown instead. */
  const FACE_WAIT_MS = 4000;
  /** The window's square, CSS px. */
  const STAGE = 560;
  /** How long a suspended sound is given to resume before the intro plays without waiting for it
   *  (Oscillate's): a context with no output device never does, and the kit then runs the picture
   *  on the page's clock (intro-kit 55afac61ccbe). `splash_resume.test.ts` pins it. */
  const RESUME_WAIT_MS = 400;

  void PLAY_MS;

  const reduced =
    typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

  let canvas = $state<HTMLCanvasElement | null>(null);
  let playing = $state(false);
  let leaving = $state(false);
  let fallback = $state(false);
  let intro: Intro | null = null;
  let context: AudioContext | null = null;
  let done = false;
  let hold: ReturnType<typeof setTimeout> | undefined;

  function finish(playedThrough: boolean) {
    leaving = true;
    setTimeout(() => {
      if (done) return;
      done = true;
      void invoke("splash_finished", { playedThrough });
    }, LEAVE_MS);
  }

  onMount(() => {
    context = typeof AudioContext === "function" ? new AudioContext() : null;
    const audio = (async () => {
      if (context === null || reduced) return null;
      try {
        const bytes = await (await fetch(sound)).arrayBuffer();
        return await context.decodeAudioData(bytes);
      } catch {
        return null;
      }
    })();
    void (async () => {
      try {
        const image = await Promise.race([
          loadImage(face),
          new Promise<never>((_, fail) => setTimeout(() => fail(new Error("the face took too long")), FACE_WAIT_MS)),
        ]);
        if (canvas === null) throw new Error("no stage");
        intro = createIntro(canvas, fileManagerScene(music as IntroMusic, { canvas: STAGE }), image);
        intro.draw(0);
      } catch {
        fallback = true;
      }
      playing = true;
      if (reduced || fallback || intro === null) {
        intro?.still();
        hold = setTimeout(() => finish(false), STILL_MS);
        return;
      }
      if (context !== null && context.state === "suspended")
        await Promise.race([
          context.resume().catch(() => {}),
          new Promise((resolve) => setTimeout(resolve, RESUME_WAIT_MS)),
        ]);
      await intro.play({ audio: await audio, context });
      finish(true);
    })();
  });

  onDestroy(() => {
    clearTimeout(hold);
    intro?.destroy();
    void context?.close();
  });
</script>

<div class="splash-stage" data-playing={playing} data-leaving={leaving} data-reduced={reduced}>
  {#if fallback}
    <img src={face} alt="" draggable="false" class="splash-still" data-testid="splash-figure" />
  {:else}
    <!-- Decorative, in a window with no interface: the app's window is what gets announced. -->
    <canvas bind:this={canvas} aria-hidden="true" class="splash-intro" data-testid="splash-figure"></canvas>
  {/if}
</div>
