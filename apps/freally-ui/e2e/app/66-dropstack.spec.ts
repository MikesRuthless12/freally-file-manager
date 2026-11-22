/**
 * The Drop Stack: paths staged, one removed, the rest copied to a folder, one
 * more moved, and the stack cleared, through the real bridge and real files.
 *
 * Its window opens only from the tray icon's menu, which no page can press:
 * here the main window asks the same commands the Drop Stack's own page does
 * (`DropStack.svelte`), and the WebKit leg works that page's buttons
 * (`dropstack.stack`). Opening it from the tray is a Live-To-Do row.
 */
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, invoke, paths, test } from "./fixtures";

type Entry = { path: string; addedAtMs: number };

test("drop stack: paths staged, one removed, the rest copied, one moved, the stack cleared @dropstack.stack", async ({ page }) => {
  const base = paths("dropstack").dest;
  rmSync(base, { recursive: true, force: true });
  const from = join(base, "from");
  const copied = join(base, "copied");
  const moved = join(base, "moved");
  for (const dir of [from, copied, moved]) mkdirSync(dir, { recursive: true });
  const [a, b, c] = ["a.txt", "b.txt", "c.txt"].map((n) => join(from, n));
  writeFileSync(a, "alpha\n".repeat(100));
  writeFileSync(b, "bravo\n".repeat(200));
  writeFileSync(c, "charlie\n".repeat(300));
  const list = async () => (await invoke<Entry[]>(page, "dropstack_list")).map((e) => e.path);

  await invoke(page, "dropstack_clear");
  await invoke(page, "dropstack_add", { paths: [a, b, c] });
  // Staging is idempotent: the same path twice is one entry.
  await invoke(page, "dropstack_add", { paths: [a] });
  expect(await list()).toEqual([a, b, c]);
  await invoke(page, "dropstack_remove", { path: c });
  expect(await list()).toEqual([a, b]);

  // Copy all to: both land whole, and what was sent leaves the stack.
  expect(await invoke<string[]>(page, "dropstack_copy_all_to", { destination: copied })).toEqual([a, b]);
  for (const f of ["a.txt", "b.txt"])
    await expect.poll(() => existsSync(join(copied, f)) && readFileSync(join(copied, f), "utf8"), { timeout: 30_000 }).toBe(readFileSync(join(from, f), "utf8"));
  expect(await list()).toEqual([]);

  // Move all to: the file is there and gone from where it was.
  await invoke(page, "dropstack_add", { paths: [c] });
  expect(await invoke<string[]>(page, "dropstack_move_all_to", { destination: moved })).toEqual([c]);
  await expect.poll(() => existsSync(join(moved, "c.txt")) && !existsSync(c), { timeout: 30_000 }).toBe(true);
  expect(readFileSync(join(moved, "c.txt"), "utf8")).toBe("charlie\n".repeat(300));

  // Clear: whatever is staged, gone; the files themselves untouched.
  await invoke(page, "dropstack_add", { paths: [a, b] });
  await invoke(page, "dropstack_clear");
  expect(await list()).toEqual([]);
  expect(existsSync(a) && existsSync(b)).toBe(true);
});
