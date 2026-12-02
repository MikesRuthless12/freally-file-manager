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
export function whenDone(state: WhenDoneState, active: number): { state: WhenDoneState; fire: boolean } {
  if (active > 0) return { state: { sawWork: true, fired: false }, fire: false };
  if (!state.sawWork || state.fired) return { state, fire: false };
  return { state: { ...state, fired: true }, fire: true };
}
