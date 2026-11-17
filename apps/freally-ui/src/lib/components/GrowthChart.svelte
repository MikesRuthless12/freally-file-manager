<!--
  THE FLEET DISPLAY (roadmap 17.5o): the Library's storage growth on the
  plot kit's pen (`src/plot-kit`, synced, never edited here).

  The repository's unique bytes after each snapshot, laid out by the
  snapshot's time (not its index, so a quiet month looks quiet): a smooth
  lit line through every snapshot (a monotone curve, which never draws a
  dip the data does not have), its light filled to the foot, the latest
  as a lit dot. The grid is round in the unit the largest size is told in,
  its figures in the kit's mono face; the first and last dates sit on a
  ruler under it. Colours come only from the kit's inks.
-->
<script lang="ts">
  import { areaTo, countScale, inkUrl, lineThrough } from "../../plot-kit/core/plot.js";
  import {
    Inks,
    nextInkPrefix,
    Now,
    Plot,
    Rows,
    Ruler,
    Screen,
    Shape,
  } from "../../plot-kit/svelte/index.js";
  import { byteUnitFor, formatBytes, formatNumber } from "../format";
  import type { GrowthPointDto } from "../ipc";
  import { locale, t } from "../i18n";

  let { growth }: { growth: GrowthPointDto[] } = $props();

  const W = 800;
  const H = 120;
  const GUTTER = 70;
  const MARGIN = 10;
  const PAD = 10;
  const RULER = 24;
  const WIDTH = W - GUTTER - MARGIN;

  const inks = nextInkPrefix();

  const most = $derived(growth.reduce((m, g) => Math.max(m, g.cumulativeUniqueBytes), 0));
  const unit = $derived(byteUnitFor(most));
  const scale = $derived(
    countScale(most / unit.size, H, PAD, 4, (v: number) =>
      v === 0 ? "0" : `${formatNumber(v, $locale.code, Number.isInteger(v) ? 0 : 1)} ${unit.name}`,
    ),
  );

  /** Where each snapshot sits across the plot, by its time. */
  const across = $derived.by(() => {
    const first = growth[0]?.tsMs ?? 0;
    const span = (growth.at(-1)?.tsMs ?? 0) - first;
    return growth.map((g, at) =>
      span > 0 ? ((g.tsMs - first) / span) * WIDTH : (at / Math.max(1, growth.length - 1)) * WIDTH,
    );
  });

  const points = $derived(
    growth.map((g, at) => ({
      x: GUTTER + across[at],
      y: scale.y(g.cumulativeUniqueBytes / unit.size),
    })),
  );
  const last = $derived(points.at(-1));

  const dateText = (ms: number) =>
    new Date(ms).toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });

  /**
   * The first and the last snapshot's dates, at the ruler's two ends (the
   * kit's ruler anchors a word at an end inside the plot), or one date when
   * every snapshot is of the same moment.
   */
  const marks = $derived.by(() => {
    if (growth.length < 2) return [];
    const ends = growth[0].tsMs === growth[growth.length - 1].tsMs ? [0] : [0, growth.length - 1];
    return ends.map((at) => ({
      x: across[at],
      value: growth[at].tsMs,
      text: dateText(growth[at].tsMs),
      labelled: true,
    }));
  });

  const label = $derived(
    growth.length > 0
      ? `${t("report-growth-title")}: ${formatBytes(growth[0].cumulativeUniqueBytes)} – ${formatBytes(growth[growth.length - 1].cumulativeUniqueBytes)}, ${dateText(growth[0].tsMs)} – ${dateText(growth[growth.length - 1].tsMs)}`
      : t("report-growth-title"),
  );
</script>

{#if points.length >= 2 && last}
  <Screen title={t("report-growth-title")} {label} testId="library-growth">
    <Plot width={W} height={H + RULER}>
      <Inks {inks} top={PAD} foot={H} />
      <Rows rows={scale.rows} x0={GUTTER} width={WIDTH} gutter={GUTTER} />
      <Shape
        {points}
        fills={[{ d: areaTo(points, H), ink: inkUrl(inks, "body") }]}
        line={lineThrough(points)}
      />
      <Now x={last.x} y={last.y} r={3} />
      <Ruler {marks} x0={GUTTER} y={H} width={WIDTH} />
    </Plot>
  </Screen>
{/if}
