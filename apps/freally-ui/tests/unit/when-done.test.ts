import { describe, expect, it } from "vitest";

import { whenDone } from "../../src/lib/when-done";

/**
 * B-1 (Gemini, 2026-12-01): picking a "When done" action after a run had
 * finished fired it at once (exit, sleep, log off, shut down). It fires once,
 * only when work that was running has all finished.
 */
describe("the footer's When done", () => {
  it("fires once, when the running work finishes", () => {
    let s = whenDone({ sawWork: false, fired: false }, 0);
    expect(s.fire).toBe(false); // a fresh launch with nothing queued
    s = whenDone(s.state, 2);
    expect(s.fire).toBe(false);
    s = whenDone(s.state, 0);
    expect(s.fire).toBe(true);
    s = whenDone(s.state, 0);
    expect(s.fire).toBe(false); // the same finished run, asked again
  });

  it("a choice made after the run ended waits for the next run", () => {
    let s = whenDone(whenDone({ sawWork: false, fired: false }, 1).state, 0);
    expect(s.fire).toBe(true);
    // the user picks another action now: nothing is running, nothing fires
    s = whenDone(s.state, 0);
    expect(s.fire).toBe(false);
    s = whenDone(whenDone(s.state, 3).state, 0);
    expect(s.fire).toBe(true);
  });
});
