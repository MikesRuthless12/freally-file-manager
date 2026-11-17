<!--
  THE FLEET DISPLAY (roadmap 17.5o): the Totals drawer's last thirty days
  on the plot kit's pen (`src/plot-kit`, synced from `Freally Bugs/plot-kit`,
  never edited here).

  Each day is a lit bar standing on a calibrated grid: daily totals are
  counts of a day, so they stand apart; a curve between them would draw
  values no day had. The grid's figures are this app's own byte sizes in the
  kit's mono face, the dates sit on a ruler under it, and the window's total
  and file count are on the screen's head. Nothing is drawn before there are
  days: the screen says it is waiting.

  Colours come only from the kit's inks and properties: the accent is the
  fleet's green as a line (`--color-primary-ink`) in both themes.
-->
<script lang="ts">
  import { countScale, spaced } from "../../plot-kit/core/plot.js";
  import {
    BarsUp,
    Inks,
    nextInkPrefix,
    Plot,
    Rows,
    Ruler,
    Screen,
    Waiting,
  } from "../../plot-kit/svelte/index.js";
  import { byteUnitFor, formatBytes, formatNumber } from "../format";
  import { locale, t } from "../i18n";
  import type { DayTotalDto } from "../types";

  let { days }: { days: DayTotalDto[] } = $props();

  /** The plot's own units: the SVG scales to the drawer, its lines stay 1 px. */
  const W = 800;
  const H = 132;
  const GUTTER = 70;
  const MARGIN = 10;
  const PAD = 10;
  const RULER = 24;
  const WIDTH = W - GUTTER - MARGIN;

  const inks = nextInkPrefix();

  const bytes = $derived(days.map((d) => d.bytes));
  const most = $derived(bytes.reduce((m, v) => Math.max(m, v), 0));
  /**
   * The grid is round in the unit the busiest day is told in (2, 4, 6,
   * 8 GiB), so the bars and the scale are drawn in that unit too.
   */
  const unit = $derived(byteUnitFor(most));
  const values = $derived(bytes.map((b) => b / unit.size));
  const scale = $derived(
    countScale(most / unit.size, H, PAD, 4, (v: number) =>
      v === 0 ? "0" : `${formatNumber(v, $locale.code, Number.isInteger(v) ? 0 : 1)} ${unit.name}`,
    ),
  );
  const total = $derived(bytes.reduce((s, v) => s + v, 0));
  /** The day that copied the most, if any day copied at all. */
  const busiest = $derived(
    days.reduce<DayTotalDto | null>((b, d) => (d.bytes > (b?.bytes ?? 0) ? d : b), null),
  );

  const dateText = (ms: number) =>
    new Date(ms).toLocaleDateString(undefined, { month: "short", day: "numeric" });

  /**
   * A mark under every seventh day, counted back from the last, so today
   * always has its date; the words that would touch are dropped (`spaced`).
   */
  const marks = $derived.by(() => {
    // Each day's slot, as `barsUp` lays them out: a quiet day stands no
    // bar but keeps its place, so the mark goes under the slot's middle.
    const slot = WIDTH / Math.max(1, days.length);
    const weekly = days
      .map((d, at) => ({ at, d }))
      .filter(({ at }) => (days.length - 1 - at) % 7 === 0)
      .map(({ at, d }) => ({
        x: (at + 0.5) * slot,
        value: d.dateMs,
        text: dateText(d.dateMs),
      }));
    return spaced(weekly, WIDTH, 64);
  });

  const label = $derived(
    days.length > 0
      ? `${t("totals-spark-title")}: ${formatBytes(total)}, ${dateText(days[0].dateMs)} – ${dateText(days[days.length - 1].dateMs)}`
      : t("totals-spark-title"),
  );
</script>

<Screen
  title={t("totals-spark-title")}
  {label}
  readouts={days.length > 0
    ? [
        { key: "bytes", label: t("totals-window-bytes"), value: formatBytes(total) },
        ...(busiest
          ? [
              {
                key: "busiest",
                label: t("totals-window-busiest"),
                value: `${dateText(busiest.dateMs)} · ${formatBytes(busiest.bytes)}`,
              },
            ]
          : []),
      ]
    : []}
  testId="totals-chart"
>
  {#if days.length === 0}
    <Waiting width={W} height={H + RULER} words={t("totals-loading")} />
  {:else if total === 0}
    <!-- A month that copied nothing says so: a grid of 0.3 B steps would
         draw a scale for data there is none of. -->
    <Waiting width={W} height={H + RULER} words={t("history-empty")} />
  {:else}
    <Plot width={W} height={H + RULER}>
      <Inks {inks} top={PAD} foot={H} />
      <Rows rows={scale.rows} x0={GUTTER} width={WIDTH} gutter={GUTTER} />
      <BarsUp {values} x0={GUTTER} width={WIDTH} foot={H} y={scale.y} {inks} gap={4} />
      <Ruler {marks} x0={GUTTER} y={H} width={WIDTH} />
    </Plot>
  {/if}
</Screen>
