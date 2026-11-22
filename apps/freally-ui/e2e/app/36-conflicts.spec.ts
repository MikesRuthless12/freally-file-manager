/**
 * A copy onto files that already exist, with "Ask every time": the pre-copy
 * plan exported first, then the conflict dialog, each file answered its own
 * way (overwrite, skip, keep both, a rule for its extension, all remaining),
 * the quick hash asked, the rules saved as a profile, and every file on disk
 * as its answer said. The tree and its old copy are the spec's own.
 */

import { existsSync, mkdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { pdf, png, wav } from "./media";
import { ended } from "./tree";

const NAMES = ["a.txt", "b.txt", "c.txt", "d.jpg", "e.txt"];

type Profiles = { names: string[]; active: string | null };

test("conflicts: the plan exported, then every clash answered its own way and saved as a profile @copy.conflicts", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  const base = paths("conflicts").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Clash");
  const out = join(base, "out");
  const old = join(out, "Clash");
  mkdirSync(src, { recursive: true });
  mkdirSync(old, { recursive: true });
  const day = Date.now() / 1000 - 86_400;
  for (const name of NAMES) {
    writeFileSync(join(old, name), `old ${name}\n`);
    utimesSync(join(old, name), day, day);
    writeFileSync(join(src, name), `new ${name}, longer\n`);
  }

  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  const policy = dialog.getByLabel("If a file already exists:");
  for (const v of ["skip", "overwrite", "overwrite-if-newer", "skip-identical-else-overwrite", "skip-identical-else-prompt", "keep-both", "prompt"])
    await policy.selectOption(v);
  await pickers.answer(out);
  await dialog.getByRole("button", { name: "Pick destination" }).click();

  // The plan, before anything is copied.
  const plan = join(base, "plan.html");
  await pickers.answer(plan);
  const asked = Date.now();
  await dialog.getByRole("button", { name: "Export plan" }).click();
  await expect(page.locator(".toast").filter({ hasText: "Plan exported — 5 file(s), 0 filename finding(s)" })).toBeVisible({
    timeout: 15_000,
  });
  console.log(`the plan exported in ${Date.now() - asked} ms`);
  await expect.poll(() => existsSync(plan)).toBe(true);
  expect(readFileSync(plan, "utf8")).toContain("d.jpg");

  await dialog.getByRole("button", { name: "Start copying" }).click();
  await expect(dialog).toBeHidden();

  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash).toBeVisible({ timeout: 30_000 });
  const row = (name: string) => clash.getByRole("option").filter({ hasText: name });
  const answer = async (name: string, action: string) => {
    await expect(row(name)).toBeVisible({ timeout: 30_000 });
    await row(name).getByRole("button").click();
    await clash.locator(".row-actions").getByRole("button", { name: action, exact: true }).click();
    await expect(row(name)).toContainText("✓");
  };

  // The quick hash on the first asked: the two differ.
  const first = clash.getByRole("option").first();
  await expect(first).toBeVisible({ timeout: 30_000 });
  await first.getByRole("button").click();
  await clash.getByRole("button", { name: "Quick hash (SHA-256)" }).click();
  await expect(clash.getByText("Different", { exact: true })).toBeVisible();

  // Each answered as it is asked: the copy asks about four files at a time,
  // in no set order, the fifth once one is answered (found 2026-11-18: a.txt
  // came fifth, and a test that waited for it first waited forever).
  const answers: Record<string, string> = { "a.txt": "Overwrite", "b.txt": "Skip", "c.txt": "Keep both" };
  const left = new Set(Object.keys(answers));
  const deadline = Date.now() + 60_000;
  while (left.size > 0) {
    const asked = [];
    for (const name of left) if ((await row(name).count()) > 0) asked.push(name);
    for (const name of asked) {
      await answer(name, answers[name]);
      left.delete(name);
    }
    if (asked.length === 0) {
      expect(Date.now(), `never asked about ${[...left].join(", ")}`).toBeLessThan(deadline);
      await page.waitForTimeout(200);
    }
  }
  // d.jpg: a rule for its extension, then the rules kept as a profile.
  await expect(row("d.jpg")).toBeVisible({ timeout: 30_000 });
  await row("d.jpg").getByRole("button").click();
  await clash.getByLabel("Apply to all of this extension").selectOption("skip");
  await expect(row("d.jpg")).toContainText("✓");
  await clash.getByRole("button", { name: "Save these rules as profile…" }).click();
  await clash.getByPlaceholder("Profile name").fill("leg-conflicts");
  await clash.locator(".profile-row").getByRole("button", { name: "Save these rules as profile…" }).click();
  await expect(page.locator(".toast").filter({ hasText: "Conflict profile saved" })).toBeVisible();
  // e.txt: whatever is left, overwritten.
  await expect(row("e.txt")).toBeVisible({ timeout: 30_000 });
  await clash.getByLabel("Apply to all remaining").selectOption("overwrite");
  await expect(row("e.txt")).toContainText("✓");

  const job = await ended(page, src);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  if (await clash.isVisible()) await clash.getByRole("button", { name: "Close" }).click();

  const read = (name: string) => readFileSync(join(old, name), "utf8");
  expect(read("a.txt"), "overwritten").toBe("new a.txt, longer\n");
  expect(read("b.txt"), "skipped").toBe("old b.txt\n");
  expect(read("c.txt"), "kept, beside the new").toBe("old c.txt\n");
  expect(read("c_2.txt"), "the new one, renamed").toBe("new c.txt, longer\n");
  expect(read("d.jpg"), "skipped by its rule").toBe("old d.jpg\n");
  expect(read("e.txt"), "overwritten with the rest").toBe("new e.txt, longer\n");
  expect((await invoke<Profiles>(page, "list_conflict_profiles")).names).toContain("leg-conflicts");
});

test("conflicts: closing the dialog with files still pending skips them, and the copy ends @copy.conflicts-close", async ({
  page,
  pickers,
}) => {
  test.setTimeout(90_000);
  const base = paths("conflicts-close").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Pending");
  const old = join(base, "out", "Pending");
  mkdirSync(src, { recursive: true });
  mkdirSync(old, { recursive: true });
  for (const name of ["p.txt", "q.txt"]) {
    writeFileSync(join(src, name), `new ${name}\n`);
    writeFileSync(join(old, name), `old ${name}\n`);
  }
  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel("If a file already exists:").selectOption("prompt");
  await pickers.answer(join(base, "out"));
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();

  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash).toBeVisible({ timeout: 30_000 });
  // Closed with both still unanswered: the safe answer, Skip, for each, and
  // the copy goes on to its end rather than waiting on questions no one
  // can see any more.
  await clash.getByRole("button", { name: "Close" }).click();
  await expect(clash).toBeHidden();
  const job = await ended(page, src, 30_000);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  expect(readFileSync(join(old, "p.txt"), "utf8")).toBe("old p.txt\n");
  expect(readFileSync(join(old, "q.txt"), "utf8")).toBe("old q.txt\n");
});

test("conflicts: a job cancelled with its clashes still open ends, its questions go with it, and the next copy runs @copy.conflicts-cancel", async ({
  page,
  pickers,
}) => {
  test.setTimeout(90_000);
  const base = paths("conflicts-cancel").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Asked");
  const old = join(base, "out", "Asked");
  mkdirSync(src, { recursive: true });
  mkdirSync(old, { recursive: true });
  for (const name of ["r.txt", "s.txt"]) {
    writeFileSync(join(src, name), `new ${name}\n`);
    writeFileSync(join(old, name), `old ${name}\n`);
  }
  const copy = async (from: string, to: string, policy?: string) => {
    await drop(page, [from]);
    const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await expect(dialog).toBeVisible();
    if (policy) await dialog.getByLabel("If a file already exists:").selectOption(policy);
    await pickers.answer(to);
    await dialog.getByRole("button", { name: "Pick destination" }).click();
    await dialog.getByRole("button", { name: "Start copying" }).click();
  };
  await copy(src, join(base, "out"), "prompt");
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash).toBeVisible({ timeout: 30_000 });

  // Cancelled from outside the dialog (the tray, the phone, Cancel all):
  // the questions go with the job (found 2026-11-18: the job waited on them
  // forever, and every copy after it hung behind it).
  const job = (await invoke<{ id: number; src: string }[]>(page, "list_jobs")).find((j) => j.src === src);
  expect(job, "the asking job is listed").toBeTruthy();
  await invoke(page, "cancel_job", { id: job!.id });
  await expect(clash).toBeHidden({ timeout: 15_000 });
  expect((await ended(page, src, 15_000)).state).toBe("cancelled");
  expect(readFileSync(join(old, "r.txt"), "utf8")).toBe("old r.txt\n");

  // The queue is free: the next copy runs to its end.
  const next = join(base, "Next");
  mkdirSync(next, { recursive: true });
  writeFileSync(join(next, "n.txt"), "next\n");
  mkdirSync(join(base, "after"), { recursive: true });
  await copy(next, join(base, "after"));
  expect((await ended(page, next, 30_000)).state).toBe("succeeded");
  expect(existsSync(join(base, "after", "Next", "n.txt"))).toBe(true);
});

test("settings: a saved conflict profile listed, made the one every new job starts with, answering a clash unasked, then deleted @settings.conflict-profiles", async ({
  page,
  pickers,
}) => {
  test.setTimeout(90_000);
  const NAME = "leg-skip-text";
  await invoke(page, "save_conflict_profile", {
    name: NAME,
    profile: { rules: [{ pattern: "*.txt", resolution: "skip" }], fallback: null },
  });
  const listing = () => invoke<Profiles>(page, "list_conflict_profiles");
  // Whatever happens, the profile never outlives the test: a profile left
  // active answers every later test's clashes by its rule (found
  // 2026-11-18: a red here skipped @copy.content-collisions' question).
  try {

    const transfer = async () => {
      await page.locator("footer").getByRole("button", { name: /settings/i }).click();
      const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
      await expect(modal).toBeVisible();
      await modal.locator(".tabs button").filter({ hasText: /^\s*Transfer\s*$/ }).click();
      const group = modal.getByRole("radiogroup", { name: "Conflict profiles" });
      await expect(group).toBeVisible();
      return { modal, group };
    };

    // Listed, and made the one every new job starts with: it acts at once, so
    // Cancel (which puts back the settings) leaves it chosen.
    let { modal, group } = await transfer();
    await expect(group.getByRole("radio", { name: "None: ask about every clash" })).toBeChecked();
    await group.getByRole("radio", { name: NAME }).check();
    await expect.poll(async () => (await listing()).active).toBe(NAME);
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
    await expect(modal).toBeHidden();
    expect((await listing()).active).toBe(NAME);

    // A copy with "Ask every time" onto a file already there: the profile's
    // rule (*.txt → skip) answers it, and no one is asked.
    const base = paths("conflict-profiles").dest;
    rmSync(base, { recursive: true, force: true });
    const src = join(base, "Ruled");
    const old = join(base, "out", "Ruled");
    mkdirSync(src, { recursive: true });
    mkdirSync(old, { recursive: true });
    writeFileSync(join(src, "r.txt"), "new r.txt\n");
    writeFileSync(join(old, "r.txt"), "old r.txt\n");
    await drop(page, [src]);
    const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
    await expect(dialog).toBeVisible();
    await dialog.getByLabel("If a file already exists:").selectOption("prompt");
    await pickers.answer(join(base, "out"));
    await dialog.getByRole("button", { name: "Pick destination" }).click();
    await dialog.getByRole("button", { name: "Start copying" }).click();
    const job = await ended(page, src, 30_000);
    expect(job.state, job.lastError ?? "").toBe("succeeded");
    await expect(page.getByRole("alertdialog").filter({ hasText: "file conflicts in" })).toBeHidden();
    expect(readFileSync(join(old, "r.txt"), "utf8"), "skipped by the profile's rule").toBe("old r.txt\n");

    // Back to asking, then the profile deleted (asked first).
    ({ modal, group } = await transfer());
    await group.getByRole("radio", { name: "None: ask about every clash" }).check();
    await expect.poll(async () => (await listing()).active).toBeNull();
    await group.getByRole("radio", { name: NAME }).check();
    await expect.poll(async () => (await listing()).active).toBe(NAME);
    await pickers.answer(true);
    await group.getByRole("button", { name: `Delete the profile ${NAME}` }).click();
    await expect(group.getByRole("radio", { name: NAME })).toHaveCount(0);
    const after = await listing();
    expect(after.names).not.toContain(NAME);
    expect(after.active, "deleting the active profile clears it").toBeNull();
    await expect(group.getByRole("radio", { name: "None: ask about every clash" })).toBeChecked();
    await modal.getByRole("button", { name: "Cancel", exact: true }).click();
  } finally {
    await page.keyboard.press("Escape").catch(() => {});
    await invoke(page, "set_active_conflict_profile", { name: "" }).catch(() => {});
    await invoke(page, "delete_conflict_profile", { name: NAME }).catch(() => {});
  }
});

test("conflicts: two versions compared from the conflict dialog: an image blended and its changes lit, two waveforms, a PDF's pages @copy.compare", async ({
  page,
  pickers,
}) => {
  test.setTimeout(120_000);
  const base = paths("conflicts-compare").dest;
  rmSync(base, { recursive: true, force: true });
  const src = join(base, "Media");
  const old = join(base, "out", "Media");
  mkdirSync(src, { recursive: true });
  mkdirSync(old, { recursive: true });
  // The image: a quarter of it repainted. The tone: louder. The PDF: a page more.
  writeFileSync(join(old, "photo.png"), png(64, 48, () => [40, 90, 160]));
  writeFileSync(join(src, "photo.png"), png(64, 48, (x, y) => (x < 32 && y < 24 ? [220, 60, 40] : [40, 90, 160])));
  writeFileSync(join(old, "tone.wav"), wav(440, 0.3, 1));
  writeFileSync(join(src, "tone.wav"), wav(440, 0.8, 1.5));
  writeFileSync(join(old, "doc.pdf"), pdf(1));
  writeFileSync(join(src, "doc.pdf"), pdf(2));

  await drop(page, [src]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel("If a file already exists:").selectOption("prompt");
  await pickers.answer(join(base, "out"));
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  const clash = page.getByRole("alertdialog").filter({ hasText: "file conflicts in" });
  await expect(clash).toBeVisible({ timeout: 30_000 });
  const row = (name: string) => clash.getByRole("option").filter({ hasText: name });
  const compare = page.getByTestId("merge-compare");

  // The image: blended, then its changes; a quarter of the pixels changed.
  await expect(row("photo.png")).toBeVisible({ timeout: 30_000 });
  await row("photo.png").getByRole("button").click();
  await clash.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(compare).toBeVisible();
  await expect(compare.getByTestId("merge-image-stats")).toContainText("25.0% of the pixels changed (64 × 48)");
  await expect(compare.getByTestId("merge-blend")).toBeVisible();
  await compare.getByRole("slider").fill("1");
  await compare.getByRole("button", { name: "Changes" }).click();
  await expect(compare.getByTestId("merge-heatmap")).toHaveAttribute("src", /^data:image\/png;base64,/);
  await compare.getByRole("button", { name: "Close" }).click();
  await expect(compare).toBeHidden();

  // The tone: two waveforms, half a second apart in length.
  await row("tone.wav").getByRole("button").click();
  await clash.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(compare.getByTestId("merge-wave-a")).toBeVisible();
  await expect(compare.getByTestId("merge-wave-b")).toBeVisible();
  await expect(compare.getByTestId("merge-audio-diff")).toContainText("0.50 s apart in length");
  await compare.getByRole("button", { name: "Close" }).click();

  // The PDF: a page added.
  await row("doc.pdf").getByRole("button").click();
  await clash.getByRole("button", { name: "Compare", exact: true }).click();
  await expect(compare.getByTestId("merge-pdf")).toContainText("Pages: +1");
  await compare.getByRole("button", { name: "Close" }).click();

  // The clash itself, answered where it was asked: all skipped.
  await clash.getByLabel("Apply to all remaining").selectOption("skip");
  const job = await ended(page, src);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  if (await clash.isVisible()) await clash.getByRole("button", { name: "Close" }).click();
  expect(readFileSync(join(old, "doc.pdf")).equals(pdf(1)), "nothing written by comparing").toBe(true);
});
