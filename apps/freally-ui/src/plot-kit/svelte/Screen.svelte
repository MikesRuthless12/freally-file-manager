<!--
  ⛔⛔ THE FREALLY PLOT KIT — ITS SVELTE LAYER. The kit's pieces as Svelte 5 components, drawn
  from `../core/plot.js` (the geometry and the inks) in `../css/plot.css`'s classes. It mirrors
  the React layer (`../react/plot-react.js`) piece for piece: the same names, the same props,
  the same markup. ⛔ Synced, never edited (`check-plot-kit.mjs`).

  THE SCREEN: the glass a picture is drawn on, its title and live figures on its head, and a
  sentence for a reader in place of the drawing (`label`). `accent` sets the screen's own ink
  (any CSS colour, a `var(--…)` of the app's). `legend` is a snippet on the head, between the
  title and the figures.
-->
<script lang="ts" module>
  /** A figure on a screen's head: its word and its value. */
  export interface PlotReadout {
    readonly key: string;
    readonly label: string;
    readonly value: string;
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    label,
    readouts = [],
    legend,
    size = 'large',
    held = false,
    heldWord,
    fit,
    accent,
    testId,
    className,
    children,
  }: {
    title: string;
    /** What the picture shows, in words, for a reader. */
    label: string;
    readouts?: readonly PlotReadout[] | undefined;
    legend?: Snippet | undefined;
    /** `large` (its head and figures shown) or `small` (the drawing alone). */
    size?: 'large' | 'small' | undefined;
    /** A held moment (frozen, paused): the drawing dimmed. */
    held?: boolean | undefined;
    /** The word that says it is held, on the head. */
    heldWord?: string | undefined;
    /** `tight` for a narrow screen: each figure on the head as wide as its own digits. */
    fit?: 'tight' | undefined;
    /** The screen's own ink: any CSS colour. */
    accent?: string | undefined;
    testId?: string | undefined;
    className?: string | undefined;
    children?: Snippet | undefined;
  } = $props();
</script>

<figure
  class={className === undefined ? 'plot-screen' : `plot-screen ${className}`}
  data-size={size}
  data-held={held ? 'true' : 'false'}
  data-fit={fit}
  aria-label={label}
  style:--plot-accent={accent}
  data-testid={testId}
>
  {#if size === 'large'}
    <div class="plot-head">
      <span class="plot-title"><span class="plot-led" aria-hidden="true"></span>{title}</span>
      {@render legend?.()}
      {#if held && heldWord !== undefined}
        <span class="plot-title" data-testid={testId && `${testId}-held`}>{heldWord}</span>
      {/if}
      <dl class="plot-readouts">
        {#each readouts as readout (readout.key)}
          <div class="plot-readout">
            <dt>{readout.label}</dt>
            <dd dir="ltr" data-testid={testId && `${testId}-${readout.key}`}>{readout.value}</dd>
          </div>
        {/each}
      </dl>
    </div>
  {/if}
  {@render children?.()}
</figure>
