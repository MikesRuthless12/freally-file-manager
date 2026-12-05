import "@testing-library/jest-dom/vitest";

// jsdom's localStorage can be unavailable under an opaque origin; the panel
// guards it in try/catch, but install a dependable in-memory store so the
// catalog/release cache paths behave deterministically.
class MemoryStorage {
  private store = new Map<string, string>();
  get length(): number {
    return this.store.size;
  }
  key(i: number): string | null {
    return [...this.store.keys()][i] ?? null;
  }
  getItem(k: string): string | null {
    return this.store.has(k) ? (this.store.get(k) as string) : null;
  }
  setItem(k: string, v: string): void {
    this.store.set(k, String(v));
  }
  removeItem(k: string): void {
    this.store.delete(k);
  }
  clear(): void {
    this.store.clear();
  }
}
Object.defineProperty(globalThis, "localStorage", {
  value: new MemoryStorage(),
  configurable: true,
  writable: true,
});

// jsdom has no Web Animations, and a Svelte transition calls element.animate():
// every component test that opens a dialog with one needs it. Found 2026-12-05:
// drop-staging-cancel.test.ts raised two unhandled "element.animate is not a
// function" errors, which fail the run though every test passed. One that
// finishes at once, here for all (two tests kept their own copy before).
Element.prototype.animate ??= function () {
  return {
    cancel() {},
    finish() {},
    currentTime: 0,
    playbackRate: 1,
    set onfinish(done: (() => void) | null) {
      if (done) queueMicrotask(done);
    },
    get onfinish() {
      return null;
    },
  } as unknown as Animation;
};
