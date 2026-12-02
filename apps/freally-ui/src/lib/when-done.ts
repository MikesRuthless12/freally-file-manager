import { writable } from "svelte/store";
import type { PostCompletionAction } from "./ipc";

/**
 * The footer's "When done" (exit, sleep, log off, shut down): fired once, only
 * when work that was running has all finished. Picking an action after a run
 * had ended reset the latch and fired it at once (Gemini's review, B-1); a
 * choice made then waits for the next run.
 */
export interface WhenDoneState {
  /** Work has been seen running since the last time the action fired. */
  sawWork: boolean;
  /** The action has fired for the run that last finished. */
  fired: boolean;
}

/** The next state, and whether the action fires now, given how many jobs are still active. */
export function whenDone(
  state: WhenDoneState,
  active: number,
): { state: WhenDoneState; fire: boolean } {
  if (active > 0)
    return { state: { sawWork: true, fired: false }, fire: false };
  if (!state.sawWork || state.fired) return { state, fire: false };
  return { state: { ...state, fired: true }, fire: true };
}

// When-done action. Persisted to localStorage so it survives a full app
// restart. Phase 42 follow-up: default flipped from "keep-open" to "exit" per
// user directive — fresh installs close the app once all queued copies
// finish. Anything more invasive (shutdown / log-off / sleep) still requires
// explicit opt-in.
const ACTION_KEY = "freally-after-done";

function storedAction(): PostCompletionAction {
  try {
    return (
      (localStorage.getItem(ACTION_KEY) as PostCompletionAction | null) ??
      "exit"
    );
  } catch {
    return "exit";
  }
}

/**
 * The footer's pick, read by the watcher that runs in every view. It lived in
 * the footer, which the compact view does not mount, so When done never fired
 * there (Gemini's review, B-67).
 */
export const afterDone = writable<PostCompletionAction>(storedAction());

/** Pick the action; it applies from the next run that finishes, never now. */
export function chooseAfterDone(action: PostCompletionAction): void {
  afterDone.set(action);
  try {
    localStorage.setItem(ACTION_KEY, action);
  } catch {
    // Best-effort — a private-mode browser can reject setItem.
  }
}
