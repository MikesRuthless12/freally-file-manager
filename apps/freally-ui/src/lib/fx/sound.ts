/**
 * The family's interface sounds (roadmap 17.5e): the playbook's set
 * (`public/ui/sfx/ui/`, byte for byte), one per move of the timing table,
 * each exactly as long as its move. Played through one Web Audio graph,
 * decoded before they are needed, never an `<audio>` element, and bundled
 * with the app, so no network. Reduced motion has no move, so the short
 * tick plays instead; only the switch (Settings → Appearance) silences them.
 * A sound never delays anything: playing is fire and forget.
 */

import { MOVES, STILL, reducedMotion, type MoveName } from "./motion";

const BASE = "/ui/sfx/ui/";

let context: AudioContext | null = null;
let gain: GainNode | null = null;
const buffers = new Map<string, AudioBuffer>();
let loading: Promise<void> | null = null;
let enabled = true;
let volume = 0.7;

/** The switch and the volume, from the settings (0 to 1). */
export function setInterfaceSounds(on: boolean, level: number): void {
  enabled = on;
  volume = Math.min(1, Math.max(0, level));
  if (gain) gain.gain.value = volume;
}

export function interfaceSounds(): { on: boolean; level: number } {
  return { on: enabled, level: volume };
}

function graph(): AudioContext | null {
  if (context) return context;
  const Ctor = (globalThis as { AudioContext?: typeof AudioContext }).AudioContext;
  if (!Ctor) return null;
  context = new Ctor();
  gain = context.createGain();
  gain.gain.value = volume;
  gain.connect(context.destination);
  return context;
}

/** Decode every sound once, before any is needed. Safe to call again. */
export function preloadInterfaceSounds(): Promise<void> {
  if (loading) return loading;
  const ctx = graph();
  if (!ctx) return Promise.resolve();
  const names = [...new Set([...Object.values(MOVES).map((m) => m.sound), STILL.sound])];
  loading = Promise.all(
    names.map(async (name) => {
      try {
        const reply = await fetch(BASE + name);
        if (!reply.ok) return;
        buffers.set(name, await ctx.decodeAudioData(await reply.arrayBuffer()));
      } catch {
        // A sound that cannot load is a silent move, never an error in the way.
      }
    }),
  ).then(() => undefined);
  return loading;
}

/** Which sound a move plays now: its own, or the tick under reduced motion. */
export function soundFor(name: MoveName): string {
  return reducedMotion() ? STILL.sound : (MOVES[name]?.sound ?? STILL.sound);
}

/** Play a move's sound, if the switch is on. Never waits, never throws. */
export function playMove(name: MoveName): void {
  if (!enabled || volume === 0) return;
  const ctx = graph();
  if (!ctx) return;
  const buffer = buffers.get(soundFor(name));
  if (!buffer) {
    void preloadInterfaceSounds();
    return;
  }
  try {
    if (ctx.state === "suspended") void ctx.resume();
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.connect(gain!);
    source.start();
  } catch {
    // never in the way
  }
}
