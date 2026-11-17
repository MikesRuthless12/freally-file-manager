<!--
  A WAVEFORM IN DEPTH (`waveLayers`): the band between each slice's lowest and highest sample
  (`lows`, `highs`) a soft halo, the loudness inside it (`body`) a bright body lit from the
  centre line, a fine lit edge along its top and its foot. With `played` (0 to 1) the whole wave
  is drawn matte and its played part lit over it, the playhead where that part ends; without it
  the whole wave is lit. Nothing without samples.
  ⚠ The plot's inks need its centre line: `<Inks … centre={mid} />` (the `core` ink).
  ⛔ The plot kit's Svelte layer: synced, never edited (`check-plot-kit.mjs`).
-->
<svelte:options namespace="svg" />

<script lang="ts">
  import { inkUrl, waveLayers, waveX, type WaveLayers } from '../core/plot.js';

  let {
    highs,
    lows,
    body,
    x0,
    width,
    mid,
    half,
    played,
    inks,
    testId,
  }: {
    /** Each slice's highest sample, −1 to 1 (or its loudest, 0 to 1, with no `lows`). */
    highs: readonly number[];
    /** Each slice's lowest sample, −1 to 1; left out, drawn the same both ways. */
    lows?: readonly number[] | null | undefined;
    /** Each slice's loudness (RMS), 0 to 1: the bright body inside the band. */
    body?: readonly number[] | null | undefined;
    x0: number;
    width: number;
    mid: number;
    half: number;
    /** How much has played, 0 to 1; left out, the whole wave is lit and there is no playhead. */
    played?: number | null | undefined;
    inks: string;
    testId?: string | undefined;
  } = $props();

  const whole = $derived(waveLayers(highs, lows, x0, width, mid, half, { body }));
  const share = $derived(played === undefined || played === null ? null : played);
  const lit = $derived(
    share === null ? whole : waveLayers(highs, lows, x0, width, mid, half, { body, from: 0, to: share }),
  );
</script>

{#snippet layers(drawn: WaveLayers, part: 'rest' | 'played')}
  {#if drawn.peak !== ''}
    <g data-part={part}>
      <path d={drawn.peak} class="plot-wave-peak" data-part={part} />
      {#if drawn.body !== ''}
        <path
          d={drawn.body}
          class="plot-wave-body"
          data-part={part}
          fill={part === 'rest' ? undefined : inkUrl(inks, 'core')}
        />
      {/if}
      <path d={drawn.top} class="plot-wave-edge" data-part={part} />
      <path d={drawn.foot} class="plot-wave-edge" data-part={part} />
    </g>
  {/if}
{/snippet}

{#if whole.peak !== ''}
  <g data-testid={testId}>
    <line x1={x0} y1={mid} x2={x0 + width} y2={mid} class="plot-centre" />
    {#if share !== null}
      {@render layers(whole, 'rest')}
    {/if}
    {@render layers(lit, 'played')}
    {#if share !== null}
      <line
        x1={waveX(share, x0, width)}
        y1={mid - half}
        x2={waveX(share, x0, width)}
        y2={mid + half}
        class="plot-playhead"
      />
    {/if}
  </g>
{/if}
