/**
 * Copies big enough to watch: a folder of many small files takes Windows
 * (its progress window) and Freally (its job in the app's window) a few
 * seconds, so the owner watching sees which one did the job, and the
 * Explorer driver can see Windows' progress window.
 */

import { spawn } from "node:child_process";
import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const BIG_COUNT = 1_500;

/** `root/<name>` holding BIG_COUNT files of 32 KiB; returns its path. */
export function bigFolder(root: string, name: string): string {
  const dir = join(root, name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const block = Buffer.alloc(32 * 1024, 7);
  for (let i = 0; i < BIG_COUNT; i++) writeFileSync(join(dir, `f${String(i).padStart(4, "0")}.bin`), block);
  return dir;
}

export const countIn = (dir: string): number => {
  try {
    return readdirSync(dir).length;
  } catch {
    return 0;
  }
};

/**
 * Starts watching for Windows' copy progress window (up to `seconds`);
 * the promise says whether it showed.
 */
export function watchForWindowsProgress(seconds = 25): Promise<boolean> {
  const driver = resolve(process.cwd(), "e2e", "explorer", "explorer-driver.ps1");
  return new Promise((done) => {
    let out = "";
    const child = spawn(
      "powershell.exe",
      ["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-File", driver, "waitprogress", String(seconds)],
      { windowsHide: true },
    );
    child.stdout.on("data", (d) => (out += String(d)));
    child.on("exit", () => done(out.trim() === "1"));
    child.on("error", () => done(false));
  });
}
