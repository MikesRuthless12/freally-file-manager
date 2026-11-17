// ⛔⛔ THE FREALLY INTRO KEEPS ONE SCHEDULE (the owner, 2026-11-17; the global rule: "a test pins
// it (its length, its sound covering it, the still under reduced motion)"). Four places count the
// same milliseconds: the scene (from its music), `Splash.svelte`, `window.css` and Rust's
// `SPLASH_MS`. If two disagree the window closes mid-intro or sits on its last frame. And the
// intro starts and ends on the icon exactly as it is, under 12 s, the camera still.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

import { LEAVE_MS as KIT_LEAVE_MS, STILL_MS as KIT_STILL_MS } from "../../src/intro-kit/core/intro.js";
import { fileManagerScene, type IntroMusic } from "../../src/intro-kit/scene-file-manager/scene.js";

const SRC = resolve("src");
const CSS = readFileSync(join(SRC, "splash", "window.css"), "utf8");
const SVELTE = readFileSync(join(SRC, "splash", "Splash.svelte"), "utf8");
const RUST = readFileSync(resolve("src-tauri", "src", "splash.rs"), "utf8");
const MUSIC = JSON.parse(readFileSync(join(SRC, "intro-kit", "scene-file-manager", "music.json"), "utf8")) as IntroMusic;
const SOUND = readFileSync(join(SRC, "intro-kit", "scene-file-manager", "intro.wav"));
const scene = fileManagerScene(MUSIC);

const cssMs = (name: string) => Number(new RegExp(`--${name}:\\s*(\\d+)ms`).exec(CSS)?.[1] ?? NaN);
const constant = (name: string) => Number(new RegExp(`const ${name} = (\\d+);`).exec(SVELTE)?.[1] ?? NaN);

/** The sound's length, ms, from its WAV header: the `data` chunk over the byte rate. */
function soundMs(): number {
  let at = 12;
  let rate = 0;
  while (at < SOUND.length - 8) {
    const id = SOUND.toString("latin1", at, at + 4);
    const size = SOUND.readUInt32LE(at + 4);
    if (id === "fmt ") rate = SOUND.readUInt32LE(at + 16);
    if (id === "data") return (size / rate) * 1000;
    at += 8 + size + (size & 1);
  }
  return 0;
}

describe("the Freally intro keeps one schedule", () => {
  it("its length is the scene's, under 12 s, in the page, the stylesheet and Rust", () => {
    const play = constant("PLAY_MS");
    expect(play).toBe(scene.duration);
    expect(play).toBeLessThan(12_000);
    expect(cssMs("play-duration")).toBe(play);
    expect(constant("LEAVE_MS")).toBe(KIT_LEAVE_MS);
    expect(cssMs("leave-duration")).toBe(KIT_LEAVE_MS);
    expect(constant("STILL_MS")).toBe(KIT_STILL_MS);
    const rust = /SPLASH_MS: u64 = (\d+) \+ (\d+);/.exec(RUST);
    expect(rust, "splash.rs declares SPLASH_MS as play + leave").not.toBeNull();
    expect([Number(rust?.[1]), Number(rust?.[2])]).toEqual([play, KIT_LEAVE_MS]);
  });

  // ⛔ The owner's sound (2026-11-17): a dark trap beat on his own loop and 808, every
  // drum from his kit, every part sampled from his library (the samples file is local; no path in
  // the repo).
  it("its sound covers it: his loop, his 808 and his kit's drums, every part sampled", () => {
    expect(soundMs()).toBeGreaterThanOrEqual(scene.duration - 50);
    expect(soundMs()).toBeLessThan(12_000);
    const roles = MUSIC.tracks.map((track) => track.sample);
    for (const role of ["808", "hat", "snare", "clap", "file-manager-melody"]) expect(roles).toContain(role);
    expect(MUSIC.tracks.filter((track) => track.sample === undefined)).toEqual([]);
  });

  it("starts and ends on the icon as it is: the bar untouched, no file in flight, the lock dark", () => {
    for (const ms of [0, scene.duration]) {
      const frame = scene.frame(ms);
      expect(frame.face.uActive).toBe(0);
      expect(frame.face.uLock).toBe(0);
      for (const file of frame.face.uFiles as number[][]) expect(file[3]).toBe(0);
      expect(frame.bloom ?? 0).toBe(0);
    }
    expect(scene.still).toBe(0);
  });

  // ⛔ No close-up (the owner, 2026-11-17, to every app: "i do not want a closeup, only for the
  // icon to stay the same size"): the icon the same size in the same place, every 25 ms.
  it("the camera stands still from the first frame to the last: no close-up", () => {
    for (let ms = 0; ms <= scene.duration; ms += 25) {
      const { camera } = scene.frame(ms);
      const at = `${ms} ms`;
      expect(camera?.scale ?? 1, at).toBe(1);
      expect(camera?.focus ?? [0.5, 0.5], at).toEqual([0.5, 0.5]);
      expect(camera?.tilt ?? 0, at).toBe(0);
      expect(camera?.shift ?? [0, 0], at).toEqual([0, 0]);
      expect(camera?.edge ?? 0, at).toBe(0);
    }
  });

  it("the bar fills a step on every 808 note and is full on the last downbeat", () => {
    const beatMs = 60_000 / MUSIC.bpm;
    const at = (beat: number) => MUSIC.leadInMs + beat * beatMs;
    expect(scene.progressAt(at(0) - 1)).toBe(0);
    let last = 0;
    for (let beat = 0; beat <= MUSIC.finalBeat; beat += 0.25) {
      const now = scene.progressAt(at(beat));
      expect(now, `beat ${beat}`).toBeGreaterThanOrEqual(last);
      last = now;
    }
    expect(scene.progressAt(at(MUSIC.finalBeat) + beatMs)).toBe(1);
  });

  it("files leave the folder on the beat, and none after the last bar", () => {
    expect(scene.launches.length).toBeGreaterThan(8);
    const end = MUSIC.leadInMs + MUSIC.finalBeat * (60_000 / MUSIC.bpm);
    for (const start of scene.launches) expect(start).toBeLessThan(end);
  });
});
