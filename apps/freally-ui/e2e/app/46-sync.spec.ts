/**
 * Two-way sync, end to end: a pair added (its left folder from the picker,
 * its right typed), every mode offered, the pair run until both sides hold
 * the same files, the live mirror carrying a new file across on its own,
 * and the pair removed. Its folders are the spec's own.
 */

import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "@playwright/test";

import { bigFolder } from "./big";
import { expect, invoke, paths, test } from "./fixtures";

test("sync: a pair added, run, live-mirrored and removed @sync.pair", async ({ page, pickers }) => {
  test.setTimeout(120_000);
  const base = paths("sync").dest;
  const left = join(base, "left");
  const right = join(base, "right");
  rmSync(base, { recursive: true, force: true });
  mkdirSync(join(left, "notes"), { recursive: true });
  mkdirSync(right, { recursive: true });
  writeFileSync(join(left, "one.txt"), "one\n");
  writeFileSync(join(left, "two.txt"), "two\n".repeat(500));
  writeFileSync(join(left, "notes", "three.md"), "# three\n");

  await page.locator("footer").getByRole("button", { name: "Sync" }).click();
  const drawer = page.getByRole("dialog", { name: "Two-way sync" });
  await expect(drawer).toBeVisible();
  await expect(drawer).toContainText("No sync pairs configured yet");

  await drawer.getByRole("button", { name: "Add pair" }).click();
  await drawer.getByPlaceholder("e.g. Documents ↔ NAS").fill("Leg pair");
  await pickers.answer(left);
  await drawer.getByRole("button", { name: "…" }).first().click();
  await expect(drawer.getByPlaceholder("Pick or paste an absolute path").first()).toHaveValue(left);
  await drawer.getByPlaceholder("Pick or paste an absolute path").nth(1).fill(right);
  const mode = drawer.getByRole("combobox");
  for (const value of ["mirror-left-to-right", "mirror-right-to-left", "contribute-left-to-right", "two-way"])
    await mode.selectOption(value);
  await drawer.getByRole("button", { name: "Save pair" }).click();

  const pair = drawer.getByRole("listitem").filter({ hasText: "Leg pair" });
  await expect(pair).toBeVisible();
  await expect(pair).toContainText("Never run");
  await expect(pair).toContainText("Two-way");

  // Run: both sides hold the same three files.
  await pair.getByRole("button", { name: "Run now" }).click();
  await expect(pair).toContainText("+3 / −0 / !0", { timeout: 30_000 });
  for (const rel of ["one.txt", "two.txt", join("notes", "three.md")])
    expect(readFileSync(join(right, rel), "utf8"), rel).toBe(readFileSync(join(left, rel), "utf8"));

  // The live mirror: a file written on the left reaches the right unasked.
  await pair.getByRole("button", { name: "Start live mirror" }).click();
  await expect(pair.getByText("Watching", { exact: true })).toBeVisible();
  const listed = await invoke<{ label: string; liveMirror: boolean }[]>(page, "list_sync_pairs");
  expect(listed.find((p) => p.label === "Leg pair")?.liveMirror, "the bridge lists the mirror running").toBe(true);
  writeFileSync(join(left, "four.txt"), "four\n");
  await expect.poll(() => existsSync(join(right, "four.txt")), { timeout: 30_000 }).toBe(true);
  expect(readFileSync(join(right, "four.txt"), "utf8")).toBe("four\n");
  await pair.getByRole("button", { name: "Stop live mirror" }).click();
  await expect(pair.getByRole("button", { name: "Start live mirror" })).toBeVisible();
  await expect(pair.getByText("Watching", { exact: true })).toBeHidden();

  // Removed, after the app's own question; the folders untouched.
  await pickers.answer(true);
  await pair.getByRole("button", { name: "Remove" }).click();
  await expect(drawer).toContainText("No sync pairs configured yet");
  expect(existsSync(join(right, "one.txt"))).toBe(true);
});

/** A pair made over the bridge (the Add form is the first test's), and the drawer open on it. */
async function pairOf(page: Page, label: string, left: string, right: string) {
  await invoke(page, "add_sync_pair", { label, left, right, mode: "two-way" });
  await page.locator("footer").getByRole("button", { name: "Sync" }).click();
  const drawer = page.getByRole("dialog", { name: "Two-way sync" });
  await expect(drawer).toBeVisible();
  await drawer.getByRole("button", { name: "Refresh" }).click();
  const pair = drawer.getByRole("listitem").filter({ hasText: label });
  await expect(pair).toBeVisible();
  return { drawer, pair };
}

async function removePair(page: Page, label: string) {
  const pairs = await invoke<{ id: string; label: string }[]>(page, "list_sync_pairs");
  for (const p of pairs.filter((x) => x.label === label)) await invoke(page, "remove_sync_pair", { pairId: p.id });
}

test("sync: conflicts settled from the conflict view: Keep left, Keep right, Keep both, each as it says on disk @sync.conflicts", async ({
  page,
}) => {
  test.setTimeout(120_000);
  const base = paths("sync-conflicts").dest;
  const left = join(base, "left");
  const right = join(base, "right");
  rmSync(base, { recursive: true, force: true });
  mkdirSync(left, { recursive: true });
  mkdirSync(right, { recursive: true });
  const NAMES = ["a.txt", "b.txt", "c.txt"];
  for (const n of NAMES) writeFileSync(join(left, n), `base ${n}\n`);
  const { drawer, pair } = await pairOf(page, "Leg conflicts", left, right);
  await pair.getByRole("button", { name: "Run now" }).click();
  await expect(pair).toContainText("+3 / −0 / !0", { timeout: 30_000 });

  // Both sides edited: the right later, so the right wins each by the rule
  // and the left's edit is kept beside its file.
  const now = Date.now() / 1000;
  for (const n of NAMES) {
    writeFileSync(join(left, n), `left ${n}\n`);
    utimesSync(join(left, n), now - 60, now - 60);
    writeFileSync(join(right, n), `right ${n}\n`);
    utimesSync(join(right, n), now, now);
  }
  await pair.getByRole("button", { name: "Run now" }).click();
  await expect(pair.getByRole("button", { name: "View conflicts (3)" })).toBeVisible({ timeout: 30_000 });
  await pair.getByRole("button", { name: "View conflicts (3)" }).click();
  const view = drawer.locator(".conflict-detail");
  await expect(view).toContainText("Conflicts (3)");
  const kept = (n: string) => readdirSync(left).filter((f) => f.startsWith(n.replace(".txt", ".sync-conflict-")));
  for (const n of NAMES) expect(kept(n), `${n}: the left's edit kept beside it`).toHaveLength(1);
  // A row by its own name exactly: every row also shows its loser's path,
  // `<stem>.sync-conflict-<time>-device-<hex>.txt`, and a device id ending
  // in "a" put "a.txt" in all three (the full leg's red, 2026-12-03).
  const row = (n: string) => view.getByRole("listitem").filter({ has: page.getByText(n, { exact: true }) });

  // a.txt: Keep left (the loser): its edit back on both sides, the copy gone.
  await row("a.txt").getByRole("button", { name: "Keep left" }).click();
  await expect(row("a.txt")).toHaveCount(0);
  expect(readFileSync(join(left, "a.txt"), "utf8")).toBe("left a.txt\n");
  expect(readFileSync(join(right, "a.txt"), "utf8")).toBe("left a.txt\n");
  expect(kept("a.txt")).toHaveLength(0);
  // b.txt: Keep right (the winner): the kept copy deleted.
  await row("b.txt").getByRole("button", { name: "Keep right" }).click();
  await expect(row("b.txt")).toHaveCount(0);
  expect(readFileSync(join(left, "b.txt"), "utf8")).toBe("right b.txt\n");
  expect(kept("b.txt")).toHaveLength(0);
  // c.txt: Keep both: the winner in place, the left's edit kept beside it.
  await row("c.txt").getByRole("button", { name: "Keep both" }).click();
  await expect(row("c.txt")).toHaveCount(0);
  expect(readFileSync(join(left, "c.txt"), "utf8")).toBe("right c.txt\n");
  expect(kept("c.txt")).toHaveLength(1);
  await view.getByRole("button", { name: /Close/ }).click();
  await drawer.getByRole("button", { name: "Close" }).last().click();
  await removePair(page, "Leg conflicts");
});

test("sync: a running pass paused and resumed from its pair, then ending whole @sync.pause", async ({ page }) => {
  test.setTimeout(180_000);
  const base = paths("sync-pause").dest;
  const left = join(base, "left");
  const right = join(base, "right");
  rmSync(base, { recursive: true, force: true });
  mkdirSync(left, { recursive: true });
  mkdirSync(right, { recursive: true });
  // Enough to catch mid-way: three big folders.
  for (const name of ["one", "two", "three"]) bigFolder(left, name);
  const total = ["one", "two", "three"].reduce((n, d) => n + readdirSync(join(left, d)).length, 0);
  const { drawer, pair } = await pairOf(page, "Leg pause", left, right);
  // Every word the pair's status says while the pass runs, kept as said: a
  // pass can move from "Reading the folders…" to its end between two looks.
  await page.evaluate(() => {
    const said: string[] = [];
    (window as unknown as { __syncSaid: string[] }).__syncSaid = said;
    new MutationObserver(() => {
      for (const el of document.querySelectorAll("[role=dialog] li [role=status]")) {
        const text = (el.textContent ?? "").trim();
        if (text && said.at(-1) !== text) said.push(text);
      }
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
  });
  await pair.getByRole("button", { name: "Run now" }).click();
  await pair.getByRole("button", { name: "Pause" }).click();
  await expect(pair.getByRole("button", { name: "Resume" })).toBeVisible();
  // Parked: nothing more arrives on the right while paused.
  const count = () => ["one", "two", "three"].reduce((n, d) => n + (existsSync(join(right, d)) ? readdirSync(join(right, d)).length : 0), 0);
  await page.waitForTimeout(1_000);
  const held = count();
  await page.waitForTimeout(1_500);
  expect(count(), "no file arrives while paused").toBe(held);
  expect(held).toBeLessThan(total);
  await pair.getByRole("button", { name: "Resume" }).click();
  // The pass says how far it has got, never a bare dot (owner, 2026-11-18:
  // this very pass looked stuck to him).
  await expect(pair).toContainText(`+${total} / −0 / !0`, { timeout: 120_000 });
  const said = await page.evaluate(() => (window as unknown as { __syncSaid: string[] }).__syncSaid);
  const of = ` of ${total.toLocaleString("en-US")} files`;
  expect(said, "it said it was reading the folders").toContain("Reading the folders…");
  expect(
    said.some((t) => /^[\d,]+ of /.test(t) && t.endsWith(of)),
    `it said how far it got: ${said.slice(0, 6).join(" | ")}`,
  ).toBe(true);
  expect(count()).toBe(total);
  await drawer.getByRole("button", { name: "Close" }).last().click();
  await removePair(page, "Leg pause");
});

test("sync: a running pass cancelled from its pair stops there, the rest never written @sync.cancel", async ({ page }) => {
  test.setTimeout(120_000);
  const base = paths("sync-cancel").dest;
  const left = join(base, "left");
  const right = join(base, "right");
  rmSync(base, { recursive: true, force: true });
  mkdirSync(left, { recursive: true });
  mkdirSync(right, { recursive: true });
  for (const name of ["one", "two", "three"]) bigFolder(left, name);
  const total = ["one", "two", "three"].reduce((n, d) => n + readdirSync(join(left, d)).length, 0);
  const count = () => ["one", "two", "three"].reduce((n, d) => n + (existsSync(join(right, d)) ? readdirSync(join(right, d)).length : 0), 0);
  const { drawer, pair } = await pairOf(page, "Leg cancel", left, right);
  await pair.getByRole("button", { name: "Run now" }).click();
  // Held first, so Cancel lands on a pass still running.
  await pair.getByRole("button", { name: "Pause" }).click();
  await expect(pair.getByRole("button", { name: "Resume" })).toBeVisible();
  await pair.getByRole("button", { name: "Cancel" }).click();
  await expect(pair.getByRole("button", { name: "Run now" })).toBeVisible({ timeout: 30_000 });
  const stopped = count();
  await page.waitForTimeout(1_500);
  expect(count(), "nothing more arrives once cancelled").toBe(stopped);
  expect(stopped).toBeLessThan(total);
  await drawer.getByRole("button", { name: "Close" }).last().click();
  await removePair(page, "Leg cancel");
});

test("sync: the conflict engine switched to the three-tree machine and back, saved at once @sync.engine", async ({ page }) => {
  await page.locator("footer").getByRole("button", { name: "Sync" }).click();
  const drawer = page.getByRole("dialog", { name: "Two-way sync" });
  const engine = drawer.getByRole("switch", { name: "Three-tree conflict engine" });
  await expect(engine).toBeVisible();
  const was = await invoke<boolean>(page, "sync_engine_get");
  expect(await engine.isChecked()).toBe(was);
  await engine.click();
  await expect.poll(() => invoke<boolean>(page, "sync_engine_get")).toBe(!was);
  await engine.click();
  await expect.poll(() => invoke<boolean>(page, "sync_engine_get")).toBe(was);
  await drawer.getByRole("button", { name: "Close" }).last().click();
});
