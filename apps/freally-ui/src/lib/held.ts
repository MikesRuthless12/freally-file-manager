/**
 * Listeners (and timers) a component holds until it goes.
 *
 * A component awaited `listen(...)` and kept the stop it returned. One that
 * unmounted (or whose effect re-ran) before the await resolved had already
 * run its cleanup, so the listener, and its handler, stayed for good
 * (Gemini's review, B-105). Here a stop that arrives after the component
 * went is used at once.
 */

/** A listener begun now and ended by the returned stop, even when the
 * stop comes before the listener is in place. A listener that can't start
 * has nothing to end (the callers' listeners were all best-effort). */
export function held(start: () => Promise<() => void>): () => void {
  let stopped = false;
  let stop: (() => void) | undefined;
  start().then(
    (un) => {
      if (stopped) un();
      else stop = un;
    },
    () => {},
  );
  return () => {
    stopped = true;
    stop?.();
    stop = undefined;
  };
}

/** Several held stops, ended together on `release()`. */
export class Holder {
  private stops: (() => void)[] = [];
  private gone = false;

  /** Hold a listener begun now (see {@link held}). */
  hold(start: () => Promise<() => void>): void {
    this.add(held(start));
  }

  /** Hold any stop (a timer's `clearInterval`); one handed over after
   * `release()` is used at once. */
  add(stop: () => void): void {
    if (this.gone) stop();
    else this.stops.push(stop);
  }

  /** Whether the holder has been released (its component is gone). */
  get released(): boolean {
    return this.gone;
  }

  release(): void {
    this.gone = true;
    for (const stop of this.stops.splice(0)) {
      try {
        stop();
      } catch {
        // A stop that throws must not keep the others.
      }
    }
  }
}
