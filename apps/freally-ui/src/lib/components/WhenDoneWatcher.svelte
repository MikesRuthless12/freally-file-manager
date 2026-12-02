<!--
  The footer's "When done", watched in every view. It ran inside the footer,
  which the compact view does not mount, so a run that finished there fired
  nothing (Gemini's review, B-67). Draws nothing.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { get } from "svelte/store";
  import { postCompletionAction } from "../ipc";
  import { globals, pushToast } from "../stores";
  import { afterDone, whenDone, type WhenDoneState } from "../when-done";

  // Fire once per run, only when running work has all finished
  // (`when-done.ts`). Not $state: the effect tracks the job counts alone, so
  // picking an action never re-runs it (B-1: a pick after a run had ended
  // fired at once).
  let doneState: WhenDoneState = { sawWork: false, fired: false };

  $effect(() => {
    const g = $globals;
    const active = g.activeJobs + g.queuedJobs + g.pausedJobs;
    const next = whenDone(doneState, active);
    doneState = next.state;
    const action = untrack(() => get(afterDone));
    if (!next.fire || action === "keep-open") return;
    postCompletionAction(action).catch((e) => {
      pushToast("error", e instanceof Error ? e.message : String(e));
    });
  });
</script>
