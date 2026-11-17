<!--
  The family's turning wordmark (roadmap 17.5f): in the family the turning
  name is the window's title, so the caption draws none. Freally MIDI
  Master's `src/components/layout/Wordmark.tsx`, ported number for number,
  as Freally Oscillate and Freally Flipcopy ported it:

  - an extrusion, not a flip: DEPTH copies of the name stacked along Z
    inside one `preserve-3d` parent, each mixed a step further toward the
    ground, so at 90° there is a solid green edge, never a hairline;
  - the face in `--color-text`'s wordmark token (white on dark, black on
    light), a bright green shoulder, the body falling away;
  - the version inside every layer, so it turns as part of the solid;
  - back-face visible on purpose: the back of the letters goes past;
  - transform-only, so it composites on the GPU and repaints nothing;
  - ⛔ still where it must be: reduced motion (the OS's or the app's), and
    WebKit (WKWebView, WebKitGTK), whose 3D may be software and held a whole
    page at 11–14 frames a second (`paints3d`).

  The product name is a brand: never translated.
-->
<script lang="ts" module>
  /** How many stacked copies make the extruded edge. */
  export const DEPTH = 10;
  /** The product name. A brand, so it is not translated. */
  export const NAME = "Freally File Manager";

  /** `1.0.0-rc.1` → `v1.0.0RC.1`, as the family writes a version. */
  export function versionLabel(version: string): string {
    return `v${version.replace(/-([0-9a-z.]+)$/i, (_m, tag: string) => tag.toUpperCase())}`;
  }

  /** What the layer at `depth` is painted in: mixed toward the ground, never faded. */
  export function layerColour(depth: number): string {
    if (depth === 0) return "var(--wordmark-face)";
    if (depth === 1) return "var(--wordmark-shoulder)";
    const lit = Math.round(100 - ((depth - 1) / DEPTH) * 82);
    return `color-mix(in srgb, var(--wordmark-shoulder) ${lit}%, var(--wordmark-depth))`;
  }

  /** Whether this engine turns a 3D transform well enough to leave one running. */
  export function paints3d(): boolean {
    const agent = typeof navigator === "undefined" ? "" : navigator.userAgent;
    const webkit = /AppleWebKit/.test(agent) && !/Chrome|Chromium|Edg\//.test(agent);
    if (webkit) return false;
    if (typeof matchMedia !== "function") return true;
    return matchMedia("(-webkit-transform-3d)").matches;
  }
</script>

<script lang="ts">
  const version: string | null = typeof __APP_VERSION__ === "string" ? __APP_VERSION__ : null;
  const still = !paints3d();
  /** Back to front, so the painter's order matches the depth order. */
  const layers = Array.from({ length: DEPTH }, (_, i) => DEPTH - 1 - i);
</script>

<div
  class="wordmark"
  role="img"
  aria-label={version ? `${NAME} ${versionLabel(version)}` : NAME}
  data-testid="wordmark"
>
  <span class="wordmark__spin" data-still={still || undefined}>
    {#each layers as depth (depth)}
      <span
        class="wordmark__layer"
        data-depth={depth}
        style:transform="translateZ({-depth}px)"
        style:color={layerColour(depth)}
        aria-hidden="true"
      >
        {NAME}<span class="wordmark__version">{version ? versionLabel(version) : "—"}</span>
      </span>
    {/each}
  </span>
</div>

<style>
  .wordmark {
    /* The mark is Latin in every language: it reads left to right in Arabic too. */
    direction: ltr;
    /* The perspective on the parent of what turns, short, so it looks carved. */
    perspective: 380px;
    position: relative;
    display: grid;
    place-items: center;
    overflow: hidden;
    padding: 0 10px;
    background: radial-gradient(
      150px 20px at 50% 60%,
      color-mix(in srgb, var(--color-primary) 13%, transparent),
      transparent 72%
    );
  }

  .wordmark__spin {
    transform-style: preserve-3d;
    position: relative;
    display: grid;
    place-items: center;
    animation: wordmark-turn 7s cubic-bezier(0.62, 0, 0.38, 1) infinite;
  }

  .wordmark__layer {
    grid-area: 1 / 1;
    white-space: nowrap;
    font-size: 0.64rem;
    font-weight: 800;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    backface-visibility: visible;
    user-select: none;
  }

  .wordmark__version {
    margin-inline-start: 0.7em;
    font-size: 0.82em;
    letter-spacing: 0.1em;
    opacity: 0.72;
  }

  .wordmark__layer[data-depth="0"] {
    text-shadow:
      0 0 4px var(--wordmark-glow),
      0 0 12px var(--wordmark-glow-far);
  }

  .wordmark__layer[data-depth="1"] {
    text-shadow: 0 0 7px var(--wordmark-glow-shoulder);
  }

  @keyframes wordmark-turn {
    0%,
    14% {
      transform: rotateY(0deg);
    }
    50%,
    64% {
      transform: rotateY(180deg);
    }
    100% {
      transform: rotateY(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .wordmark__spin {
      animation: none;
      transform: rotateY(0deg);
    }
  }

  :global(html[data-motion="reduce"]) .wordmark__spin,
  .wordmark__spin[data-still] {
    animation: none;
    transform: rotateY(0deg);
  }
</style>
