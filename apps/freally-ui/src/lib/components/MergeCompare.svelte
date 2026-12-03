<!--
  THE MERGE PREVIEWS (Phase 53; the owner, 2026-11-18: "Build it now"): two
  versions of one file side by side, opened from a clash (the conflict dialog:
  the file already there and the one arriving) or a sync conflict (the file
  and the copy kept beside it). What is shown follows the file's kind:

  - an image: either one, or the two blended by a slider, or the changes lit
    as a heatmap, with how many pixels changed;
  - a Photoshop file: its layers added, removed, repainted, shown or hidden;
  - audio: both waveforms, in depth (the plot kit's `Wave`), and how they
    differ;
  - video: each clip's length and tracks, and a strip of frames when the
    person's own ffmpeg is turned on (Settings → Collaboration);
  - a PDF: pages added or removed, resized, rotated;
  - anything else: said so.

  Nothing here writes: the person answers the clash where it was asked.
-->
<script lang="ts">
  import { escapeToClose } from "../a11y";
  import { modalIn, modalOut } from "../fx/transitions";
  import { t } from "../i18n";
  import {
    mergeAudioCompare,
    mergeDetect,
    mergeFfmpegStatus,
    mergeImageBlend,
    mergeImageCompare,
    mergePdfCompare,
    mergePsdLayers,
    mergeVideoCompare,
    mergeVideoThumbnails,
    type ImageCompareDto,
  } from "../ipc";
  import { Newest } from "../newest";
  import { wavePairs } from "../../plot-kit/core/plot.js";
  import { Inks, nextInkPrefix, Plot, Screen, Wave } from "../../plot-kit/svelte/index.js";

  let {
    a,
    b,
    aLabel,
    bLabel,
    onClose,
  }: { a: string; b: string; aLabel: string; bLabel: string; onClose: () => void } = $props();

  type Waveform = { sampleRate: number; channels: number; durationSecs: number; peaks: [number, number][]; rms: number[] };
  type AudioResult = {
    left: Waveform;
    right: Waveform;
    diff: { samplesIdentical: boolean; durationDeltaSecs: number; meanRmsDelta: number; maxRmsDelta: number };
  };
  type Track = { id: number; kind: string; width: number; height: number; frameCount: number };
  type VideoResult = {
    left: { durationSecs: number; tracks: Track[] };
    right: { durationSecs: number; tracks: Track[] };
    diff: { durationDeltaSecs: number; dimensionsChanged: boolean; trackCountChanged: boolean; likelyReencode: boolean };
  };
  type PdfResult = { pageCountDelta: number; resizedPages: number[]; rotatedPages: number[] };
  type LayerChange = { kind: "added" | "removed" | "repainted" | "visibility-changed" | "undecodable"; layer: string };

  let format = $state<string | null>(null);
  let error = $state<string | null>(null);
  let image = $state<ImageCompareDto | null>(null);
  let view = $state<"blend" | "changes">("blend");
  let alpha = $state(0.5);
  let blended = $state<string | null>(null);
  let layers = $state<LayerChange[] | null>(null);
  let audio = $state<AudioResult | null>(null);
  let video = $state<VideoResult | null>(null);
  let frames = $state<{ a: string[]; b: string[] } | null>(null);
  let ffmpegOff = $state(false);
  let pdf = $state<PdfResult | null>(null);

  // Each wave its own inks: one prefix for both put two sets of the same
  // gradient ids in the page (Gemini's review, B-108).
  const inks = { A: nextInkPrefix(), B: nextInkPrefix() };
  const AUDIO_BUCKETS = 480;

  $effect(() => {
    void load(a, b);
  });

  async function load(left: string, right: string) {
    try {
      format = (await mergeDetect(left)).format;
      if (format === "image") image = await mergeImageCompare(left, right);
      else if (format === "psd") layers = (await mergePsdLayers(left, right)) as LayerChange[];
      else if (format === "audio") audio = (await mergeAudioCompare(left, right, AUDIO_BUCKETS)) as AudioResult;
      else if (format === "pdf") pdf = (await mergePdfCompare(left, right)) as PdfResult;
      else if (format === "video") {
        video = (await mergeVideoCompare(left, right)) as VideoResult;
        const ffmpeg = await mergeFfmpegStatus();
        if (ffmpeg.available) frames = { a: await mergeVideoThumbnails(left, 6), b: await mergeVideoThumbnails(right, 6) };
        else ffmpegOff = true;
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  // The blend, drawn again as the slider moves (a short wait, so a drag asks
  // once), and only the newest: a slow earlier blend that answered last was
  // shown for the slider's new place (B-108).
  const blends = new Newest();
  $effect(() => {
    if (format !== "image" || view !== "blend") return;
    const share = alpha;
    const timer = setTimeout(() => {
      const ticket = blends.ask();
      mergeImageBlend(a, b, share)
        .then((url) => {
          if (blends.isNewest(ticket)) blended = url;
        })
        .catch((e) => {
          if (blends.isNewest(ticket)) error = e instanceof Error ? e.message : String(e);
        });
    }, 120);
    return () => clearTimeout(timer);
  });

  const percent = (ratio: number) => `${(ratio * 100).toFixed(ratio < 0.01 ? 2 : 1)}%`;
  const seconds = (s: number) => `${s.toFixed(2)} s`;
  const wave = (w: Waveform) => {
    const { lows, highs } = wavePairs(w.peaks);
    return { lows, highs, body: w.rms };
  };
  const WAVE_W = 640;
  const WAVE_H = 96;
</script>

<div in:modalIn out:modalOut class="backdrop" role="presentation">
  <div
    class="merge-compare"
    role="dialog"
    aria-modal="true"
    aria-labelledby="merge-compare-title"
    tabindex="-1"
    use:escapeToClose={onClose}
    data-testid="merge-compare"
  >
    <header>
      <h2 id="merge-compare-title">{t("merge-compare-title")}</h2>
      <p class="sides"><span>A: {aLabel}</span> <span>B: {bLabel}</span></p>
    </header>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {:else if format === null}
      <p class="hint">{t("merge-compare-reading")}</p>
    {:else if format === "image" && image}
      <div class="row" role="group" aria-label={t("merge-compare-title")}>
        <button type="button" aria-pressed={view === "blend"} onclick={() => (view = "blend")}>{t("merge-image-blend")}</button>
        <button type="button" aria-pressed={view === "changes"} onclick={() => (view = "changes")}>{t("merge-image-changes")}</button>
      </div>
      {#if view === "blend"}
        <label class="row">
          <span>A</span>
          <input type="range" min="0" max="1" step="0.05" bind:value={alpha} aria-label={t("merge-image-blend")} />
          <span>B</span>
        </label>
        {#if blended}<img class="picture" src={blended} alt={t("merge-image-blend")} data-testid="merge-blend" />{/if}
      {:else}
        <img class="picture" src={image.heatmap} alt={t("merge-image-changes")} data-testid="merge-heatmap" />
      {/if}
      <p class="figures" data-testid="merge-image-stats">
        {t("merge-image-stats", {
          changed: percent(image.stats.changedRatio),
          width: image.stats.width,
          height: image.stats.height,
        })}
      </p>
    {:else if format === "psd" && layers}
      {#if layers.length === 0}
        <p class="figures">{t("merge-psd-same")}</p>
      {:else}
        <ul class="changes" data-testid="merge-psd-layers">
          {#each layers as c, i (i)}
            <li><span class="kind">{t(`merge-psd-${c.kind}`)}</span> {c.layer}</li>
          {/each}
        </ul>
      {/if}
    {:else if format === "audio" && audio}
      {#each [["A", audio.left], ["B", audio.right]] as const as [side, w] (side)}
        {@const drawn = wave(w)}
        <Screen
          title={`${side} · ${seconds(w.durationSecs)}`}
          label={t("merge-audio-wave", { side, seconds: seconds(w.durationSecs) })}
          testId={`merge-wave-${side.toLowerCase()}`}
        >
          <Plot width={WAVE_W} height={WAVE_H}>
            <Inks inks={inks[side]} top={4} foot={WAVE_H - 4} centre={WAVE_H / 2} />
            <Wave highs={drawn.highs} lows={drawn.lows} body={drawn.body} x0={0} width={WAVE_W} mid={WAVE_H / 2} half={WAVE_H / 2 - 4} inks={inks[side]} />
          </Plot>
        </Screen>
      {/each}
      <p class="figures" data-testid="merge-audio-diff">
        {audio.diff.samplesIdentical
          ? t("merge-audio-same")
          : t("merge-audio-differs", { delta: seconds(Math.abs(audio.diff.durationDeltaSecs)), loudness: audio.diff.meanRmsDelta.toFixed(3) })}
      </p>
    {:else if format === "video" && video}
      <dl class="figures" data-testid="merge-video">
        {#each [["A", video.left], ["B", video.right]] as const as [side, v] (side)}
          <dt>{side}</dt>
          <dd>
            {seconds(v.durationSecs)}
            {#each v.tracks.filter((tr) => tr.width > 0) as tr (tr.id)} · {tr.width}×{tr.height}{/each}
          </dd>
        {/each}
      </dl>
      <p class="figures">
        {video.diff.likelyReencode
          ? t("merge-video-reencode")
          : t("merge-video-differs", { delta: seconds(Math.abs(video.diff.durationDeltaSecs)) })}
      </p>
      {#if frames}
        {#each [["A", frames.a], ["B", frames.b]] as const as [side, strip] (side)}
          <div class="strip" aria-label={`${side}`}>
            {#each strip as src, i (i)}<img {src} alt={`${side} ${i + 1}`} />{/each}
          </div>
        {/each}
      {:else if ffmpegOff}
        <p class="hint">{t("merge-video-ffmpeg-off")}</p>
      {/if}
    {:else if format === "pdf" && pdf}
      <ul class="changes" data-testid="merge-pdf">
        <li>{t("merge-pdf-pages", { delta: pdf.pageCountDelta > 0 ? `+${pdf.pageCountDelta}` : `${pdf.pageCountDelta}` })}</li>
        <li>{t("merge-pdf-resized", { pages: pdf.resizedPages.length ? pdf.resizedPages.map((p) => p + 1).join(", ") : "—" })}</li>
        <li>{t("merge-pdf-rotated", { pages: pdf.rotatedPages.length ? pdf.rotatedPages.map((p) => p + 1).join(", ") : "—" })}</li>
      </ul>
    {:else}
      <p class="hint">{t("merge-compare-none")}</p>
    {/if}

    <footer>
      <button type="button" onclick={onClose}>{t("action-close")}</button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.36);
    /* Above the conflict dialog (95) and the Sync drawer (1000) that open it; under the toasts (1100). */
    z-index: 1050;
  }
  .merge-compare {
    inline-size: min(720px, 94vw);
    max-block-size: 90vh;
    overflow: auto;
    padding: 16px 18px;
    border-radius: 12px;
    background: var(--surface, #ffffff);
    color: var(--fg, #1f1f1f);
    border: 1px solid var(--border, rgba(128, 128, 128, 0.3));
    box-shadow: 0 18px 48px rgb(0 0 0 / 0.35);
  }
  header h2 {
    margin: 0 0 4px;
    font-size: 16px;
  }
  .sides {
    display: flex;
    gap: 16px;
    margin: 0 0 12px;
    font-size: 12px;
    color: var(--color-text-2);
    word-break: break-all;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-block: 8px;
  }
  .row input[type="range"] {
    flex: 1;
  }
  .picture {
    display: block;
    max-inline-size: 100%;
    max-block-size: 52vh;
    margin-inline: auto;
    border-radius: 6px;
  }
  .figures {
    font-family: var(--font-mono, ui-monospace, monospace);
    font-size: 12px;
    color: var(--color-text-2);
  }
  dl.figures {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
  }
  .changes {
    margin: 8px 0;
    padding-inline-start: 18px;
  }
  .changes .kind {
    font-weight: 600;
  }
  .strip {
    display: flex;
    gap: 4px;
    overflow-x: auto;
    margin-block: 6px;
  }
  .strip img {
    block-size: 64px;
    border-radius: 4px;
  }
  .error {
    color: var(--color-error);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    margin-block-start: 12px;
  }
</style>
