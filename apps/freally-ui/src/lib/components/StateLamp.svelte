<!--
  THE REAL HARDWARE (roadmap 17.5p): a job's state as the fleet's rendered
  lamp: a domed lens in an anodized ring, from the shared hardware set
  (`public/ui/fader/{dark,light}/lamp_*.webp`, rendered once by the
  playbook's `fader.py --only lamp` and synced by `scripts/family-art.mjs`;
  never drawn or retouched here). The unlit lamp is the base layer and the
  state's lit tile lies over it, so the state stays the engine's and the
  page only chooses which light shows. Rendered at 4×, so it is crisp at
  every density. The state's word is the badge beside it: the lamp is
  decoration to a reader.
-->
<script lang="ts" module>
  import type { JobState } from "../types";

  export type Lamp = "off" | "on" | "warn" | "stop";

  /** Which light a job's state lights. */
  export function lampFor(state: JobState | string): Lamp {
    switch (state) {
      case "running":
      case "succeeded":
        return "on";
      case "paused":
        return "warn";
      case "failed":
        return "stop";
      default:
        return "off";
    }
  }
</script>

<script lang="ts">
  let { state }: { state: JobState | string } = $props();
  const lamp = $derived(lampFor(state));
</script>

<span class="lamp" data-lamp={lamp} aria-hidden="true"><span class="lit"></span></span>

<style>
  .lamp {
    --lamp-off: url("/ui/fader/dark/lamp_off.webp");
    --lamp-on: url("/ui/fader/dark/lamp_on.webp");
    --lamp-warn: url("/ui/fader/dark/lamp_warn.webp");
    --lamp-stop: url("/ui/fader/dark/lamp_stop.webp");
    position: relative;
    display: inline-block;
    flex: none;
    inline-size: 10px;
    block-size: 10px;
    vertical-align: -1px;
    background: var(--lamp-off) center / contain no-repeat;
  }

  :global(html[data-theme="light"]) .lamp {
    --lamp-off: url("/ui/fader/light/lamp_off.webp");
    --lamp-on: url("/ui/fader/light/lamp_on.webp");
    --lamp-warn: url("/ui/fader/light/lamp_warn.webp");
    --lamp-stop: url("/ui/fader/light/lamp_stop.webp");
  }

  .lit {
    position: absolute;
    inset: 0;
    background: center / contain no-repeat;
    opacity: 0;
    transition: opacity 160ms ease;
  }

  .lamp[data-lamp="on"] .lit {
    background-image: var(--lamp-on);
    opacity: 1;
  }

  .lamp[data-lamp="warn"] .lit {
    background-image: var(--lamp-warn);
    opacity: 1;
  }

  .lamp[data-lamp="stop"] .lit {
    background-image: var(--lamp-stop);
    opacity: 1;
  }
</style>
