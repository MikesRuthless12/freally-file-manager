/**
 * ⛔⛔ THE FREALLY PLOT KIT — ITS CORE (the owner, 2026-11-16, on Freally Oscillate's plugin
 * display: "can you ensure that all my apps … have this look and feel, this is PHENOMENAL!").
 *
 * One pen for every drawing an app makes from data: a curve, an envelope, a waveform, a spectrum,
 * a meter, a graph, a usage or progress chart. This file is the pen's GEOMETRY and its INKS, with
 * no framework in it: plain functions over numbers that answer numbers, path strings and plain
 * objects. React, Svelte, a canvas and a page with no build step all draw from it.
 *
 * The pen's rules (each held by `plot-kit.test.mjs`):
 *
 * - SHAPES FILLED WITH LIGHT: a gradient of the accent, strong where the value is high and gone
 *   by the foot, by LEVEL (user space, the plot's own height), never by a shape's own box;
 * - CURVES SMOOTH: a monotone curve through every measured point that never overshoots between
 *   two of them. The pen is smoothed, never the data;
 * - ONLY WHAT THE DATA SAYS: a value that is not a number is left out, never drawn as a place;
 *   with nothing measured, an empty path (the screen says it is waiting);
 * - FIGURES READ AS FIGURES: a true minus, a unit, as many places as the figure has.
 *
 * ⛔ Synced, never edited: an app's `src/plot-kit/` is a copy of `Freally Bugs/plot-kit/kit/`,
 * held byte for byte by `check-plot-kit.mjs`. A change lands in the kit first.
 */

// ── Figures ────────────────────────────────────────────────────────────────

/** A true minus sign: a hyphen is not one, and reads as a dash beside a figure. */
const MINUS = '−';
/** What a figure that is not a number is drawn as. */
const NONE = '—';

/** A number as a time ruler says it: `50 ms`, `1.5 s`. */
export function timeText(seconds) {
  if (!Number.isFinite(seconds)) return NONE;
  if (seconds === 0) return '0';
  if (Math.abs(seconds) < 1) return `${String(Math.round(seconds * 1000))} ms`;
  // As many places as the figure has, to two: a ruler stepping in quarters read 1.25 s as
  // "1.3 s" and 1.75 s as "1.8 s", two ticks named for places they do not stand.
  const places = Number.isInteger(seconds)
    ? 0
    : seconds >= 10
      ? 0
      : Number.isInteger(Math.round(seconds * 1000) / 100)
        ? 1
        : 2;
  return `${seconds.toFixed(places)} s`;
}

/** A readout's seconds: three figures, `ms` under a second. */
export function readoutTime(seconds) {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return NONE;
  if (seconds < 1) return `${String(Math.round(seconds * 1000))} ms`;
  return `${seconds.toFixed(seconds < 10 ? 2 : 1)} s`;
}

/**
 * Seconds as a clock shows them: `0:00`, `1:30`, `1:02:05`. For a track, a file, a transport:
 * anything minutes long, where `timeText`'s seconds would read as `210 s`. Whole seconds,
 * rounded down (a clock shows the second it is in).
 */
export function clockText(seconds) {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return NONE;
  const whole = Math.floor(seconds + 1e-9);
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const rest = String(whole % 60).padStart(2, '0');
  return hours > 0
    ? `${String(hours)}:${String(minutes).padStart(2, '0')}:${rest}`
    : `${String(minutes)}:${rest}`;
}

/** Decibels as a readout: `−4.2 dB`. */
export function dbText(db) {
  if (db === null || !Number.isFinite(db)) return NONE;
  return `${db < 0 ? MINUS : ''}${Math.abs(db).toFixed(1)} dB`;
}

/** A linear level as dBFS, one place: `−18.2 dB`, or a dash for silence. */
export function peakText(linear) {
  if (linear === null || !Number.isFinite(linear) || linear <= 1e-6) return NONE;
  return dbText(20 * Math.log10(linear));
}

/** A signed figure as a scale says it: `+6`, `0`, `−12`. */
export function signedText(value, places = 0) {
  const size = Math.abs(value).toFixed(places);
  if (Number(size) === 0) return '0';
  return `${value < 0 ? MINUS : '+'}${size}`;
}

/** A frequency as a ruler says it: `50 Hz`, `2 kHz`. */
export function hzText(hz) {
  if (!Number.isFinite(hz)) return NONE;
  return hz >= 1000 ? `${String(Math.round(hz / 100) / 10)} kHz` : `${String(Math.round(hz))} Hz`;
}

/** A share (0 to 1) as a figure: `42 %`. */
export function percentText(share, places = 0) {
  if (share === null || !Number.isFinite(share)) return NONE;
  return `${(share * 100).toFixed(places)} %`;
}

/** A linear level as dBFS; silence is `-Infinity`. */
export function levelDb(linear) {
  return linear > 0 && Number.isFinite(linear) ? 20 * Math.log10(linear) : -Infinity;
}

// ── Scales ─────────────────────────────────────────────────────────────────

/** The steps a scale may take, smallest first: 1, 2, 2.5 and 5 of each decade. */
const NICE_STEPS = [0.005, 0.01, 0.02, 0.025, 0.05, 0.1, 0.2, 0.25, 0.5, 1, 2, 2.5, 5, 10];

/** The nicest of `steps` that puts at most `most` marks over `span`. */
export function niceStep(span, most, steps = NICE_STEPS) {
  return steps.find((step) => span / step <= most) ?? steps[steps.length - 1] ?? 1;
}

/**
 * The nicest step over ANY span: 1, 2, 2.5 or 5 times a power of ten, at most `most` marks.
 * For a count or a size, where the span may be thousands (`niceStep`'s table stops at 10).
 */
export function niceStepOver(span, most) {
  if (!(span > 0) || !(most > 0)) return 1;
  const rough = span / most;
  const power = 10 ** Math.floor(Math.log10(rough));
  for (const times of [1, 2, 2.5, 5, 10]) {
    if (times * power >= rough - 1e-12) return times * power;
  }
  return 10 * power;
}

/**
 * LABELS THAT DO NOT TOUCH. Each mark keeps its words only if they would stand `gap` px clear
 * of the last labelled one's; the scale's last word never runs off its end (`width`).
 */
export function spaced(marks, width, gap) {
  let last = -Infinity;
  return marks.map((mark) => {
    const labelled = mark.x - last >= gap && mark.x <= width - gap / 2;
    if (labelled) last = mark.x;
    return { ...mark, labelled };
  });
}

/** Marks every `step` from `from` to `to`, each drawn at `x(value)`. */
export function marksOver(from, to, step, x) {
  const out = [];
  if (!(step > 0)) return out;
  for (let at = Math.ceil(from / step - 1e-9) * step; at <= to + 1e-9; at += step) {
    // `+ 0`: a mark a hair under nought rounds to negative zero, and a scale starts at 0, not −0.
    out.push({ x: x(at), value: Math.round(at * 1e6) / 1e6 + 0 });
  }
  return out;
}

/**
 * ONE LINEAR WINDOW over `span` (seconds, beats, anything that runs evenly), `width` px wide:
 * where each value is drawn, and its marks with the words that fit (`gap` px apart).
 */
export function linearAxis(span, width, gap = 44) {
  const reach = span > 0 ? span : 1;
  const x = (value) => (Math.min(Math.max(value, 0), reach) / reach) * width;
  const step = niceStep(reach, Math.max(2, Math.floor(width / 64)));
  return { span: reach, x, marks: spaced(marksOver(0, reach, step, x), width, gap) };
}

/** The steps a clock's ruler takes, seconds: 1, 2, 5, 10, 15 and 30 of a second, a minute, then hours. */
const CLOCK_STEPS = [
  1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200, 86400,
];

/**
 * A CLOCK'S WINDOW over `seconds` (a file, a track, a take), `width` px wide: as `linearAxis`,
 * with its marks on a clock's own steps (5 s, 30 s, 1 min, 5 min … never 7 s or 250 s), so a
 * 3:33 file is marked each 30 s and an hour-long one each 5 min. Name the marks with
 * `clockText`. Under a second or two, where a clock has no step, use `linearAxis`.
 */
export function clockAxis(seconds, width, gap = 44) {
  const reach = seconds > 0 ? seconds : 1;
  const x = (value) => (Math.min(Math.max(value, 0), reach) / reach) * width;
  const most = Math.max(2, Math.floor(width / 64));
  const step =
    CLOCK_STEPS.find((each) => reach / each <= most) ??
    86400 * niceStepOver(reach / 86400, most);
  return { span: reach, x, marks: spaced(marksOver(0, reach, step, x), width, gap) };
}

/** The frequencies a curve is drawn over: what a listener hears. */
export const HZ_FROM = 20;
/** See `HZ_FROM`. */
export const HZ_TO = 20000;

/** The frequencies a ruler names: 1, 2 and 5 of each decade. */
const HZ_MARKS = [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];

/** THE FREQUENCY SCALE: logarithmic, `HZ_FROM` at 0 and `HZ_TO` at `width`. */
export function hzScale(width, gap = 56) {
  const span = Math.log(HZ_TO / HZ_FROM);
  const at = (hz) => (Math.log(Math.min(Math.max(hz, HZ_FROM), HZ_TO) / HZ_FROM) / span) * width;
  // The ruler's first and last marks stand at its ends, so they keep their words always.
  const marks = spaced(
    HZ_MARKS.map((hz) => ({ x: at(hz), value: hz, text: hzText(hz) })),
    width + gap,
    gap,
  );
  return { at, marks };
}

/**
 * A SCALE UP A PLOT, from `top` (drawn at `pad`) to `foot` (drawn at `height`): where a value
 * lies (one outside is held to its edge) and its rows, each named, the row at 0 marked `zero`.
 * `steps` the steps a row may take, `most` the most rows, `places` the figures' decimals.
 */
export function levelScale(top, foot, height, pad = 0, steps = [3, 6, 12, 24], most = 5, places = 0) {
  const span = top - foot;
  const y = (value) =>
    span > 0
      ? pad + ((top - Math.min(Math.max(value, foot), top)) / span) * (height - pad)
      : height;
  const step = niceStep(span, most, steps);
  const rows = [];
  if (span > 0 && step > 0) {
    for (let value = Math.floor(top / step + 1e-9) * step; value >= foot - 1e-9; value -= step) {
      const exact = Math.round(value * 1e6) / 1e6 + 0;
      rows.push({ y: y(exact), value: exact, text: signedText(exact, places), zero: exact === 0 });
    }
  }
  return { top, foot, y, rows };
}

/**
 * A SCALE FOR COUNTS AND SIZES: from 0 at `foot` up to the next nice figure past `most` at
 * `pad`. Its rows are named by `text` (a count, bytes, a duration: the app's own words).
 */
export function countScale(most, height, pad = 0, rows = 4, text = (value) => String(value)) {
  const peak = Number.isFinite(most) && most > 0 ? most : 1;
  const step = niceStepOver(peak, rows);
  const top = Math.ceil(peak / step - 1e-9) * step;
  const y = (value) => pad + (1 - Math.min(Math.max(value, 0), top) / top) * (height - pad);
  const out = [];
  for (let value = 0; value <= top + 1e-9; value += step) {
    const exact = Math.round(value * 1e6) / 1e6 + 0;
    out.push({ y: y(exact), value: exact, text: text(exact), zero: exact === 0 });
  }
  return { top, foot: 0, y, rows: out };
}

/**
 * A live figure's place up a plot, held inside it: a value past the scale's end sits on that
 * end, and one with no finite place at all (silence) at the foot. A dot drawn off its plot, or
 * at no place, is a reading nobody can see.
 */
export function heldIn(y, top, foot) {
  return Number.isFinite(y) ? Math.min(foot, Math.max(top, y)) : foot;
}

/**
 * A 1 px line on whole device pixels: `value` moved to the middle of the device pixel it falls
 * in. For a canvas (an SVG's straight lines are kept crisp by the stylesheet).
 */
export function crisp(value, ratio = 1) {
  const scale = ratio > 0 ? ratio : 1;
  return (Math.floor(value * scale) + 0.5) / scale;
}

// ── The pen ────────────────────────────────────────────────────────────────

const fixed = (value) => value.toFixed(1);

/**
 * A SMOOTH CURVE THROUGH EVERY POINT: monotone cubic interpolation (Fritsch–Carlson), written
 * as the Bézier segments that FOLLOW the first point (lead it with `M x y`, or use
 * `lineThrough`). It passes through each measured point and never rises above or falls below two
 * neighbours between them, so the curve says nothing the data does not.
 */
export function smoothThrough(points) {
  const count = points.length;
  if (count < 2) return '';
  const at = (index) => points[index] ?? { x: 0, y: 0 };
  const run = [];
  const slope = [];
  for (let index = 0; index < count - 1; index += 1) {
    const dx = at(index + 1).x - at(index).x;
    run.push(dx);
    slope.push(dx === 0 ? 0 : (at(index + 1).y - at(index).y) / dx);
  }
  const rise = (index) => slope[index] ?? 0;
  // Each point's tangent: flat where the curve turns (a peak stays a peak), else the mean.
  const tangent = points.map((_, index) => {
    if (index === 0) return rise(0);
    if (index === count - 1) return rise(count - 2);
    return rise(index - 1) * rise(index) <= 0 ? 0 : (rise(index - 1) + rise(index)) / 2;
  });
  // The limiter that keeps each span monotone: no overshoot between two points.
  for (let index = 0; index < count - 1; index += 1) {
    const here = rise(index);
    if (here === 0) {
      tangent[index] = 0;
      tangent[index + 1] = 0;
      continue;
    }
    const first = (tangent[index] ?? 0) / here;
    const second = (tangent[index + 1] ?? 0) / here;
    const size = first * first + second * second;
    if (size > 9) {
      const scale = 3 / Math.sqrt(size);
      tangent[index] = scale * first * here;
      tangent[index + 1] = scale * second * here;
    }
  }
  let out = '';
  for (let index = 0; index < count - 1; index += 1) {
    const from = at(index);
    const to = at(index + 1);
    const third = (run[index] ?? 0) / 3;
    const c1 = { x: from.x + third, y: from.y + (tangent[index] ?? 0) * third };
    const c2 = { x: to.x - third, y: to.y - (tangent[index + 1] ?? 0) * third };
    out += ` C${fixed(c1.x)} ${fixed(c1.y)} ${fixed(c2.x)} ${fixed(c2.y)} ${fixed(to.x)} ${fixed(to.y)}`;
  }
  return out;
}

/** The points that are numbers, in the order given: one that is not is left out, never drawn. */
export function realPoints(points) {
  return points.filter((point) => Number.isFinite(point.x) && Number.isFinite(point.y));
}

/** A LINE THROUGH EVERY POINT: the lit top of a shape. Empty with fewer than two. */
export function lineThrough(points) {
  const first = points[0];
  if (first === undefined || points.length < 2) return '';
  return `M${fixed(first.x)} ${fixed(first.y)}${smoothThrough(points)}`;
}

/**
 * STRAIGHT SEGMENTS through every point, for a drawing whose corners are its data (a step
 * chart, a waveform's peaks at one per pixel). Empty with fewer than two.
 */
export function straightThrough(points) {
  if (points.length < 2) return '';
  return points
    .map((point, at) => `${at === 0 ? 'M' : 'L'}${fixed(point.x)} ${fixed(point.y)}`)
    .join(' ');
}

/**
 * THE LIGHT BETWEEN A LINE AND A LEVEL: the shape closed to `level` (the plot's foot under a
 * curve, 0 dB under a response, the centre under a transfer). Empty with fewer than two points.
 */
export function areaTo(points, level) {
  const first = points[0];
  const last = points[points.length - 1];
  if (first === undefined || last === undefined || points.length < 2) return '';
  const base = fixed(level);
  return `M${fixed(first.x)} ${base} L${fixed(first.x)} ${fixed(first.y)}${smoothThrough(points)} L${fixed(last.x)} ${base} Z`;
}

/**
 * THE LIGHT BETWEEN A LINE AND THE LINE OF NO CHANGE: the shape closed along `line` (a height
 * at each x: what would be drawn if nothing changed), so what is lit IS the change.
 */
export function areaBetween(points, line) {
  const first = points[0];
  const last = points[points.length - 1];
  if (first === undefined || last === undefined || points.length < 2) return '';
  return `M${fixed(first.x)} ${fixed(line(first.x))} L${fixed(first.x)} ${fixed(first.y)}${smoothThrough(points)} L${fixed(last.x)} ${fixed(line(last.x))} Z`;
}

/** The straight line through `from` and `to`, as a height at each `x`. */
export function lineAt(from, to) {
  const slope = to.x === from.x ? 0 : (to.y - from.y) / (to.x - from.x);
  return (x) => from.y + (x - from.x) * slope;
}

/**
 * A decay read through a wider window, AFTER its loudest value: each later value the mean of
 * itself and `reach` neighbours either side, nearer ones weighted more. A noise-like tail
 * wobbles around the line it falls along by how short its bins are, not by anything it does;
 * read wider it is the same measurement, steadier. The attack and the peak are drawn exactly as
 * measured. (Feed it decibels: a tail falls along a straight line in decibels.)
 */
export function steadied(values, reach) {
  if (reach <= 0 || values.length < 3) return values;
  const peak = values.indexOf(Math.max(...values));
  return values.map((value, at) => {
    if (at <= peak) return value;
    // Never reaching back over the peak: the fall is steadied with the fall's own values.
    const span = Math.min(reach, at - peak - 1, values.length - 1 - at);
    if (span <= 0) return value;
    let sum = 0;
    let weights = 0;
    for (let step = -span; step <= span; step += 1) {
      const weight = span + 1 - Math.abs(step);
      sum += (values[at + step] ?? value) * weight;
      weights += weight;
    }
    return sum / weights;
  });
}

/** The bins of `values` (spanning `from` to `to`) that fall within `start` to `end`, and their span. */
export function binsWithin(values, from, to, start, end) {
  const count = values.length;
  if (count === 0 || to <= from) return { values: [], from: start, to: start };
  const width = (to - from) / count;
  const first = Math.max(0, Math.floor((start - from) / width + 1e-9));
  const last = Math.min(count, Math.ceil((end - from) / width - 1e-9));
  return { values: values.slice(first, last), from: from + first * width, to: from + last * width };
}

/** Evenly spaced bins as points: each bin at its middle (`x` of its place), at `y` of its value. */
export function binPoints(values, from, to, x, y) {
  const width = values.length === 0 ? 0 : (to - from) / values.length;
  return realPoints(values.map((value, at) => ({ x: x(from + (at + 0.5) * width), y: y(value) })));
}

// ── Waveforms ──────────────────────────────────────────────────────────────

/**
 * A WAVEFORM'S ENVELOPE as one closed shape: each peak (0 to 1, loudest sample of its slice)
 * drawn up AND down from the centre line `mid`, `half` px at full scale, from `x0` across
 * `width`. `from` and `to` (shares of the whole, 0 to 1) draw a part of it: the played part
 * is the same shape over a shorter span, so its edge is exactly where the playhead stands.
 * Straight segments: a waveform's corners are its data. Empty with fewer than two peaks.
 */
export function waveArea(peaks, x0, width, mid, half, from = 0, to = 1) {
  const count = peaks.length;
  if (count < 2 || !(to > from)) return '';
  const first = Math.max(0, Math.floor(from * (count - 1) + 1e-9));
  const last = Math.min(count - 1, Math.ceil(to * (count - 1) - 1e-9));
  if (last <= first) return '';
  const step = width / (count - 1);
  const reach = (at) => {
    const peak = peaks[at];
    return Number.isFinite(peak) ? Math.min(1, Math.max(0, peak)) * half : 0;
  };
  const clip = (at) => x0 + Math.min(Math.max(at, from * (count - 1)), to * (count - 1)) * step;
  let up = '';
  let down = '';
  for (let at = first; at <= last; at += 1) {
    up += `${at === first ? 'M' : ' L'}${fixed(clip(at))} ${fixed(mid - reach(at))}`;
  }
  for (let at = last; at >= first; at -= 1) {
    down += ` L${fixed(clip(at))} ${fixed(mid + reach(at))}`;
  }
  return `${up}${down} Z`;
}

/**
 * A WAVEFORM IN DEPTH, as a real one is seen: not one filled outline.
 *
 * `highs` and `lows` are each slice's highest and lowest SAMPLE, −1 to 1, as an analysis
 * answers them. A dense slice straddles the centre (its low under it, its high over it) and
 * the two make an envelope; a slow wave's slice lies on one side (an 808's tail, a sub), and
 * the two trace the wave itself where it is, a hair apart. `lows` left out, the wave is known
 * by its loudest sample alone and is drawn the same both ways (`highs` as magnitudes).
 *
 * - `peak`: the band between each slice's low and its high, closed;
 * - `body`: the loudness INSIDE that band (`body`: each slice's RMS, 0 to 1), about the centre
 *   and never outside the band: the dense part of the sound, which the eye reads as its
 *   weight. Empty where no `body` is given: the kit draws no loudness nobody measured;
 * - `top` and `foot`: the band's two edges as open lines, for the lit line along each. Where
 *   the band is a hair thick they are the wave's own trace, so a slow wave is never lost.
 *
 * `from` and `to` (shares of the whole) draw a part: the played part is the same shapes over a
 * shorter span, so its edge is exactly where the playhead stands. Straight segments: a
 * waveform's corners are its data. Every path empty with fewer than two slices.
 */
export function waveLayers(highs, lows, x0, width, mid, half, options = {}) {
  const { body, from = 0, to = 1 } = options;
  const none = { peak: '', body: '', top: '', foot: '' };
  const count = highs.length;
  if (count < 2 || !(to > from)) return none;
  const first = Math.max(0, Math.floor(from * (count - 1) + 1e-9));
  const last = Math.min(count - 1, Math.ceil(to * (count - 1) - 1e-9));
  if (last <= first) return none;
  const step = width / (count - 1);
  const sample = (value) => (Number.isFinite(value) ? Math.min(1, Math.max(-1, value)) : 0);
  const mirrored = lows === undefined || lows === null || lows.length !== count;
  // ⚠ A slice whose low is given above its high is the same band, the other way up.
  const high = (at) => (mirrored ? Math.abs(sample(highs[at])) : Math.max(sample(highs[at]), sample(lows[at])));
  const low = (at) => (mirrored ? -Math.abs(sample(highs[at])) : Math.min(sample(highs[at]), sample(lows[at])));
  const x = (at) => x0 + Math.min(Math.max(at, from * (count - 1)), to * (count - 1)) * step;
  const y = (value) => mid - value * half;
  const out = (value) => {
    let path = '';
    for (let at = first; at <= last; at += 1) {
      path += `${at === first ? 'M' : ' L'}${fixed(x(at))} ${fixed(y(value(at)))}`;
    }
    return path;
  };
  const back = (value) => {
    let path = '';
    for (let at = last; at >= first; at -= 1) path += ` L${fixed(x(at))} ${fixed(y(value(at)))}`;
    return path;
  };
  const top = out(high);
  const foot = out(low);
  let inside = '';
  if (body !== undefined && body !== null && body.length === count) {
    const loud = (at) => (Number.isFinite(body[at]) ? Math.min(1, Math.max(0, body[at])) : 0);
    // The loudness about the centre, held inside the band; where the band lies wholly to one
    // side of it, on the band's nearer edge (no thickness: nothing is drawn outside the wave).
    const held = (at, value) => Math.min(high(at), Math.max(low(at), value));
    const up = (at) => held(at, loud(at));
    const down = (at) => Math.min(up(at), held(at, -loud(at)));
    inside = `${out(up)}${back(down)} Z`;
  }
  return { peak: `${top}${back(low)} Z`, body: inside, top, foot };
}

/** `[low, high]` pairs, as an analysis answers a wave's slices, as the two lists `waveLayers` takes. */
export function wavePairs(pairs) {
  return {
    lows: pairs.map((pair) => pair[0]),
    highs: pairs.map((pair) => pair[1]),
  };
}

/**
 * A share (0 to 1) held to whole pixels of a plot `width` wide: a playhead moved by a media
 * element's clock (sixty times a second) redraws its wave once for each pixel it crosses, and
 * stands on a whole pixel. Found by Freally Sourcerer's preview.
 */
export function onPixels(share, width) {
  if (!Number.isFinite(share) || !(width > 0)) return 0;
  return Math.round(Math.min(1, Math.max(0, share)) * width) / width;
}

/** Where a share of a waveform (0 to 1) stands across it: the playhead's x. */
export function waveX(share, x0, width) {
  const held = Number.isFinite(share) ? Math.min(1, Math.max(0, share)) : 0;
  return x0 + held * width;
}

// ── Bars ───────────────────────────────────────────────────────────────────

/**
 * BARS STANDING on the plot's foot: one for each value, evenly across `width` from `x0`, with
 * `gap` px between them (never thinner than 1 px). `y` is the scale (`countScale(…).y`). A
 * value that is not a number, or is nothing, has no bar.
 */
export function barsUp(values, x0, width, foot, y, gap = 2) {
  const count = values.length;
  if (count === 0) return [];
  const slot = width / count;
  const wide = Math.max(1, slot - gap);
  const out = [];
  values.forEach((value, at) => {
    if (!Number.isFinite(value) || value <= 0) return;
    const top = Math.min(foot, y(value));
    out.push({ at, value, x: x0 + at * slot + (slot - wide) / 2, y: top, width: wide, height: foot - top });
  });
  return out;
}

/**
 * BARS LYING across the plot: one row for each value, `row` px tall with `gap` px between
 * rows, each as long as its share of `most` over `width` from `x0`. Every row is answered
 * (its track, for the app's own label), a value that is not a number with no length.
 */
export function barsAcross(values, x0, width, top, most, row = 14, gap = 6) {
  const peak = Number.isFinite(most) && most > 0 ? most : 1;
  return values.map((value, at) => {
    const share = Number.isFinite(value) && value > 0 ? Math.min(1, value / peak) : 0;
    return { at, value, x: x0, y: top + at * (row + gap), width: share * width, height: row, share };
  });
}

/** How tall `count` lying bars stand, with their gaps. */
export function barsAcrossHeight(count, row = 14, gap = 6) {
  return count <= 0 ? 0 : count * row + (count - 1) * gap;
}

// ── Meters, ladders and progress ───────────────────────────────────────────

/** A meter cell's height, px. */
export const METER_CELL = 4;
/** The gap above a meter cell, px. */
export const METER_GAP = 2;
/** How far down a level meter reads, dBFS. */
export const METER_FLOOR_DB = -60;

/**
 * How many cells a ladder `height` tall holds, and how many a share (0 to 1) lights. Anything
 * at all lights the first cell: a little is never shown as nothing.
 */
export function ladderCells(height, share) {
  const count = Math.max(1, Math.floor((height + METER_GAP) / (METER_CELL + METER_GAP)));
  const held = share === null || !Number.isFinite(share) ? 0 : Math.min(1, Math.max(0, share));
  return { count, lit: held <= 0 ? 0 : Math.max(1, Math.round(held * count)) };
}

/** A level meter's cells: `db` dBFS on 0 to `METER_FLOOR_DB`. */
export function meterCells(height, db) {
  const share = db === null || !Number.isFinite(db) ? 0 : (db - METER_FLOOR_DB) / -METER_FLOOR_DB;
  return ladderCells(height, share);
}

/** Where cell `at` (0 at the foot) of a ladder `height` tall is drawn: its top edge, px. */
export function ladderCellY(height, at) {
  return height - (at + 1) * (METER_CELL + METER_GAP) + METER_GAP;
}

/**
 * A PROGRESS RING'S lit arc: from 12 o'clock clockwise through `share` (0 to 1) of the circle
 * at radius `r` about (`cx`, `cy`). Empty for nothing; a whole ring is two half arcs (one arc
 * cannot close on itself).
 */
export function ringArc(cx, cy, r, share) {
  const held = Number.isFinite(share) ? Math.min(1, Math.max(0, share)) : 0;
  if (held <= 0 || !(r > 0)) return '';
  const top = `${fixed(cx)} ${fixed(cy - r)}`;
  if (held >= 1) {
    return `M${top} A${fixed(r)} ${fixed(r)} 0 1 1 ${fixed(cx)} ${fixed(cy + r)} A${fixed(r)} ${fixed(r)} 0 1 1 ${top}`;
  }
  const angle = held * 2 * Math.PI;
  const x = cx + r * Math.sin(angle);
  const y = cy - r * Math.cos(angle);
  return `M${top} A${fixed(r)} ${fixed(r)} 0 ${held > 0.5 ? 1 : 0} 1 ${fixed(x)} ${fixed(y)}`;
}

/** A progress bar's lit length: `share` (0 to 1) of `width`, held inside it. */
export function progressWidth(share, width) {
  const held = Number.isFinite(share) ? Math.min(1, Math.max(0, share)) : 0;
  return held * width;
}

/**
 * Where a small figure stands in the corner of a plot with no ruler: the foot, unless the
 * drawing ends there (`endY`), then the top. A figure over a line reads as neither.
 */
export function cornerY(endY, height) {
  return endY > height * 0.55 ? 12 : height - 4;
}

// ── The inks ───────────────────────────────────────────────────────────────

/**
 * THE INKS' STOPS: how strong the accent is at each stop of each ink, 0 to 1. The stylesheet
 * (`plot.css`, `.plot-fade`) carries the same figures for an SVG; a canvas takes them from here.
 * `plot-kit.test.mjs` holds the two equal.
 *
 * - `body` the main shapes, `soft` a shape under them: from the plot's top to its foot;
 * - `up` and `down` two halves drawn from a centre line outwards;
 * - `swing` light that grows away from a line of no change, both ways, nothing at the line;
 *   `sway` the same, soft: a shape's own mass under the light of what changes;
 * - `core` the other way about: brightest AT a centre line and falling off towards the plot's
 *   edges, the light inside a waveform's body.
 */
export const INK_STOPS = Object.freeze({
  body: Object.freeze({ top: 0.72, mid: 0.4, foot: 0.1 }),
  soft: Object.freeze({ top: 0.36, mid: 0.2, foot: 0.05 }),
  up: Object.freeze({ top: 0.2, mid: 0.08, foot: 0 }),
  down: Object.freeze({ top: 0.2, mid: 0.08, foot: 0 }),
  swing: Object.freeze({ top: 0.66, zero: 0.04 }),
  sway: Object.freeze({ top: 0.2, zero: 0.02 }),
  core: Object.freeze({ top: 0.34, zero: 0.96 }),
});

/** Where a fall ink's middle stop sits, as a share of its run. */
export const INK_MID = 0.55;

/** An ink's gradient id: `<prefix>-<kind>`. Give each plot its own prefix (ids are page-wide). */
export function inkId(prefix, kind) {
  return `${prefix}-${kind}`;
}

/** What a filled shape names its ink as: `url(#<prefix>-<kind>)`. */
export function inkUrl(prefix, kind) {
  return `url(#${inkId(prefix, kind)})`;
}

let plots = 0;

/** A prefix no other plot on the page has, for a plot's ink ids: `plot-1`, `plot-2` … */
export function nextInkPrefix() {
  plots += 1;
  return `plot-${String(plots)}`;
}

/**
 * THE INKS A PLOT DEFINES, as plain data: one gradient for each ink, running up the plot in
 * user space (so two shapes at one level wear one tone). `top` and `foot` the level axis's
 * ends, px; `centre` adds `up`, `down` and `core`; `zero` adds `swing` (and `sway` with
 * `soft`).
 * Each stop is `{ offset, kind, at }`: draw it as
 * `<stop offset class="plot-fade" data-kind data-at>` (`inkDefsMarkup` writes that).
 */
export function inkDefs(prefix, { top, foot, centre, zero, soft = false }) {
  const fall = (kind, from, to) => ({
    id: inkId(prefix, kind),
    kind,
    y1: from,
    y2: to,
    stops: [
      { offset: 0, kind, at: 'top' },
      { offset: INK_MID, kind, at: 'mid' },
      { offset: 1, kind, at: 'foot' },
    ],
  });
  const out = [fall('body', top, foot), fall('soft', top, foot)];
  /** An ink about a line: its `top` strength at both ends of the plot, its `zero` at the line. */
  const about = (kind, line) => {
    const share = foot > top ? Math.min(1, Math.max(0, (line - top) / (foot - top))) : 0.5;
    return {
      id: inkId(prefix, kind),
      kind,
      y1: top,
      y2: foot,
      stops: [
        { offset: 0, kind, at: 'top' },
        { offset: share, kind, at: 'zero' },
        { offset: 1, kind, at: 'top' },
      ],
    };
  };
  if (centre !== undefined) {
    out.push(fall('up', centre, top), fall('down', centre, foot), about('core', centre));
  }
  if (zero !== undefined) {
    for (const kind of soft ? ['swing', 'sway'] : ['swing']) out.push(about(kind, zero));
  }
  return out;
}

/** `inkDefs` as the SVG a plot holds: a `<defs>` of `<linearGradient>`s, for a page or `{@html}`. */
export function inkDefsMarkup(prefix, options) {
  const gradients = inkDefs(prefix, options).map((ink) => {
    const stops = ink.stops
      .map(
        (stop) =>
          `<stop offset="${String(stop.offset)}" class="plot-fade" data-kind="${stop.kind}" data-at="${stop.at}"/>`,
      )
      .join('');
    return `<linearGradient id="${ink.id}" gradientUnits="userSpaceOnUse" x1="0" y1="${String(ink.y1)}" x2="0" y2="${String(ink.y2)}">${stops}</linearGradient>`;
  });
  return `<defs>${gradients.join('')}</defs>`;
}

/** How strong an ink is at one of its stops, 0 to 1. */
export function inkStrength(kind, at) {
  return INK_STOPS[kind]?.[at] ?? 0;
}

// ── A canvas ───────────────────────────────────────────────────────────────

/**
 * `rgb(…)` or `rgba(…)` as the browser computes a colour, or a hex (`#rgb`, `#rrggbb`, `#rrggbbaa`:
 * an app's own colour, a clip's or a track's), with `alpha` in place of its own. Any other colour
 * is answered as it is.
 */
export function withAlpha(colour, alpha) {
  const held = String(Math.round(Math.min(1, Math.max(0, alpha)) * 1000) / 1000);
  const text = String(colour).trim();
  const hex = /^#([\da-f]{3}|[\da-f]{6}|[\da-f]{8})$/i.exec(text);
  if (hex !== null) {
    const digits = hex[1].length === 3 ? [...hex[1]].map((digit) => digit + digit).join('') : hex[1];
    const channel = (at) => Number.parseInt(digits.slice(at, at + 2), 16);
    return `rgba(${channel(0)}, ${channel(2)}, ${channel(4)}, ${held})`;
  }
  const parts = /rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)/.exec(text);
  if (parts === null) return text;
  return `rgba(${parts[1]}, ${parts[2]}, ${parts[3]}, ${held})`;
}

/**
 * THE PEN'S COLOURS AS A CANVAS NEEDS THEM, read from the stylesheet's custom properties on
 * `element` (so they follow the theme and the element's own accent): each a computed
 * `rgb(…)`, the glow a share (0 in the light theme, where an LCD does not glow), and the two
 * faces. Read it again when the theme changes. The one function here that touches the page.
 */
export function readInks(element) {
  const view = element.ownerDocument.defaultView;
  const probe = element.ownerDocument.createElement('span');
  probe.style.position = 'absolute';
  probe.style.visibility = 'hidden';
  probe.style.pointerEvents = 'none';
  element.appendChild(probe);
  const colour = (name) => {
    probe.style.color = `var(${name})`;
    return view.getComputedStyle(probe).color;
  };
  const own = view.getComputedStyle(element);
  const figure = (name, otherwise) => {
    const read = Number.parseFloat(own.getPropertyValue(name));
    return Number.isFinite(read) ? read : otherwise;
  };
  const inks = {
    accent: colour('--plot-accent'),
    ink: colour('--plot-ink'),
    label: colour('--plot-label'),
    ground: colour('--plot-ground'),
    warn: colour('--plot-warn'),
    glow: figure('--plot-glow', 0) / 100,
    mono: own.getPropertyValue('--plot-mono').trim(),
    face: own.getPropertyValue('--plot-face').trim(),
  };
  element.removeChild(probe);
  return inks;
}

/**
 * AN INK FOR A CANVAS: the gradient `kind` over the plot's own height (`top` to `foot`, px, in
 * the canvas's user space; `zero` where a swing ink's line of no change lies), in `accent`
 * (a computed `rgb(…)`: `readInks(…).accent`). Set it as `fillStyle`.
 */
export function canvasInk(context, accent, kind, top, foot, zero) {
  const gradient = context.createLinearGradient(0, top, 0, foot);
  const stops = INK_STOPS[kind];
  if (stops === undefined) return gradient;
  if ('zero' in stops) {
    const line = zero === undefined ? (top + foot) / 2 : zero;
    const share = foot > top ? Math.min(1, Math.max(0, (line - top) / (foot - top))) : 0.5;
    gradient.addColorStop(0, withAlpha(accent, stops.top));
    gradient.addColorStop(share, withAlpha(accent, stops.zero));
    gradient.addColorStop(1, withAlpha(accent, stops.top));
    return gradient;
  }
  gradient.addColorStop(0, withAlpha(accent, stops.top));
  gradient.addColorStop(INK_MID, withAlpha(accent, stops.mid));
  gradient.addColorStop(1, withAlpha(accent, stops.foot));
  return gradient;
}

/**
 * THE LIT LINE ON A CANVAS: strokes the current path (or `path`, a `Path2D`) as the stylesheet
 * draws `.plot-line`: round joins and caps, 2 px, a tight glow and a wide one in the dark theme
 * (`inks.glow` is 0 in the light). `width` in the canvas's user space.
 */
export function strokeLit(context, inks, path, width = 2) {
  context.save();
  context.lineJoin = 'round';
  context.lineCap = 'round';
  context.lineWidth = width;
  context.strokeStyle = inks.accent;
  const draw = () => (path === undefined || path === null ? context.stroke() : context.stroke(path));
  if (inks.glow > 0) {
    context.shadowColor = withAlpha(inks.accent, inks.glow * 0.6);
    context.shadowBlur = 7;
    draw();
    context.shadowColor = withAlpha(inks.accent, inks.glow);
    context.shadowBlur = 2;
  }
  draw();
  context.restore();
}

/**
 * THE WAVEFORM'S LOOK, for a canvas: the figures `plot.css` gives `.plot-wave-*` in an SVG (the
 * kit's test holds the two equal). `played`: the band's light, the edge's, and the glows' reach
 * in px (each a share of `--plot-glow`, so none in the light theme); `rest`: the part not yet
 * played, matte in the label's tone, with no glow.
 */
export const WAVE_LOOK = Object.freeze({
  played: Object.freeze({ peak: 0.3, edge: 0.9, bodyGlow: 3, edgeGlow: 2 }),
  rest: Object.freeze({ peak: 0.2, body: 0.34, edge: 0.5 }),
});

/**
 * A WAVEFORM IN DEPTH ON A CANVAS, as the stylesheet draws one in an SVG: `layers` is what
 * `waveLayers(…)` answers. The band soft, the loudness lit from the centre line (the `core` ink,
 * brightest at `mid`, reaching `top` and `foot`), and a fine lit edge along the band's top and
 * its foot. `part: 'rest'` draws the part not yet played. `accent` is the wave's own colour where
 * it is not the screen's (a clip's, a track's: a hex or an `rgb(…)`); `width` the edge's, in the
 * canvas's user space (1: one CSS pixel on a canvas scaled by its pixel ratio). A layer that is
 * empty (or `null`) is not drawn. Each layer is a path string, which `Path2D` takes as it is, or a
 * `Path2D` already made: a canvas repainted every frame keeps its waves' paths and parses none.
 */
export function paintWave(context, inks, layers, options = {}) {
  const { top = 0, foot = 0, mid = (top + foot) / 2, part = 'played', accent, width = 1 } = options;
  const resting = part === 'rest';
  const colour = resting ? inks.label : (accent ?? inks.accent);
  const glow = resting ? 0 : inks.glow;
  const look = resting ? WAVE_LOOK.rest : WAVE_LOOK.played;
  const drawn = (layer) => layer !== '' && layer !== null && layer !== undefined;
  const path = (layer) => (typeof layer === 'string' ? new Path2D(layer) : layer);
  const shine = (reach) => {
    context.shadowColor = glow > 0 && reach > 0 ? withAlpha(colour, glow) : 'transparent';
    context.shadowBlur = glow > 0 ? reach : 0;
  };
  context.save();
  if (drawn(layers.peak)) {
    shine(0);
    context.fillStyle = withAlpha(colour, look.peak);
    context.fill(path(layers.peak));
  }
  if (drawn(layers.body)) {
    shine(resting ? 0 : WAVE_LOOK.played.bodyGlow);
    context.fillStyle = resting ? withAlpha(colour, look.body) : canvasInk(context, colour, 'core', top, foot, mid);
    context.fill(path(layers.body));
  }
  shine(resting ? 0 : WAVE_LOOK.played.edgeGlow);
  context.lineJoin = 'round';
  context.lineCap = 'round';
  context.lineWidth = width;
  context.strokeStyle = withAlpha(colour, look.edge);
  for (const edge of [layers.top, layers.foot]) {
    if (drawn(edge)) context.stroke(path(edge));
  }
  context.restore();
}
