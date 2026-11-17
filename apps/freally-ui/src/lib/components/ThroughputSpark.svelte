<!--
  THE FLEET DISPLAY (roadmap 17.5o): the Header's throughput over the last
  minute on the plot kit's pen, as a small glass screen in the header strip:
  the samples' light filled to the foot, a smooth lit line through every
  sample (a monotone curve that never overshoots), and the value now as a
  lit dot. Nothing is drawn before there are two samples to join.
-->
<script lang="ts">
  import { areaTo, countScale, inkUrl, lineThrough } from "../../plot-kit/core/plot.js";
  import { Inks, nextInkPrefix, Now, Plot, Screen, Shape } from "../../plot-kit/svelte/index.js";
  import { t } from "../i18n";

  let { samples }: { samples: number[] } = $props();

  /** The plot's own units; the screen is drawn 112 × 30 px in the strip. */
  const W = 112;
  const H = 26;
  const PAD = 4;
  /** Room at the right for the value-now dot, so it is drawn whole. */
  const DOT = 2;
  const END = W - DOT - 1;

  const inks = nextInkPrefix();

  const points = $derived.by(() => {
    if (samples.length < 2) return [];
    const most = samples.reduce((m, v) => Math.max(m, v), 0);
    const scale = countScale(most, H, PAD, 1);
    const step = END / (samples.length - 1);
    return samples.map((v, at) => ({ x: at * step, y: scale.y(v) }));
  });
  const last = $derived(points.at(-1));
</script>

{#if points.length >= 2 && last}
  <span class="throughput-spark">
    <Screen title={t("diag-spark-aria")} label={t("diag-spark-aria")} size="small" testId="throughput-spark">
      <Plot width={W} height={H}>
        <Inks {inks} top={PAD} foot={H} />
        <Shape
          {points}
          fills={[{ d: areaTo(points, H), ink: inkUrl(inks, "body") }]}
          line={lineThrough(points)}
          weight="fine"
        />
        <Now x={last.x} y={last.y} r={DOT} />
      </Plot>
    </Screen>
  </span>
{/if}

<style>
  /* The strip's height decides the screen's: the plot keeps its aspect. */
  .throughput-spark {
    display: inline-block;
    inline-size: 112px;
    vertical-align: middle;
  }
</style>
