<!--
  THE FLEET DISPLAY (roadmap 17.5o): the Totals drawer's "by kind" on the
  plot kit's pen. One lying bar for each kind of job (copy, move, verify…):
  an unlit track, its lit run as long as the kind's share of everything
  copied, the kind's name in the app's words on its left and its size on
  its right, in the kit's mono face. Colours only from the kit's inks.
-->
<script lang="ts">
  import { barsAcross, barsAcrossHeight } from "../../plot-kit/core/plot.js";
  import { BarsAcross, Plot, Screen } from "../../plot-kit/svelte/index.js";
  import { formatBytes } from "../format";
  import { t } from "../i18n";
  import type { KindBreakdownDto } from "../types";

  let {
    byKind,
    name,
  }: {
    byKind: KindBreakdownDto[];
    /** The kind's name in the app's words. */
    name: (kind: string) => string;
  } = $props();

  const W = 800;
  const LABEL = 150;
  const FIGURE = 110;
  const WIDTH = W - LABEL - FIGURE;
  const ROW = 14;
  const GAP = 12;
  const TOP = 10;

  const values = $derived(byKind.map((k) => k.bytes));
  const all = $derived(values.reduce((s, v) => s + v, 0));
  const bars = $derived(barsAcross(values, LABEL, WIDTH, TOP, all, ROW, GAP));
  const height = $derived(barsAcrossHeight(byKind.length, ROW, GAP) + TOP * 2);
</script>

{#if byKind.length > 0}
  <Screen
    title={t("totals-kinds-title")}
    label={`${t("totals-kinds-title")}: ${byKind
      .map((k) => `${name(k.kind)} ${formatBytes(k.bytes)}`)
      .join(", ")}`}
    testId="totals-kinds"
  >
    <Plot width={W} height={height}>
      {#each bars as bar (bar.at)}
        <text x={LABEL - 12} y={bar.y + ROW - 3} text-anchor="end" class="plot-grid-text"
          >{name(byKind[bar.at].kind)}</text
        >
        <text x={W - 6} y={bar.y + ROW - 3} text-anchor="end" class="plot-grid-text"
          >{formatBytes(byKind[bar.at].bytes)}</text
        >
      {/each}
      <BarsAcross {values} x0={LABEL} width={WIDTH} top={TOP} most={all} row={ROW} gap={GAP} />
    </Plot>
  </Screen>
{/if}
