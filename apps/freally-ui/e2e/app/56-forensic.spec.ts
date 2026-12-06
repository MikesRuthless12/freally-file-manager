/**
 * Settings → Forensic chain-of-custody, wired (roadmap 17.5t; a Phase 43
 * placeholder until 2026-11-18, its switches forgotten on close and its key
 * buttons a "staged" toast).
 *
 *  - the signing key: none, then made (its fingerprint shown), its public
 *    half written where the save dialog says, then replaced by a PKCS#8 PEM
 *    key imported from a file (a new fingerprint);
 *  - "Sign every new job" and "Show manifest after each job" saved by OK and
 *    read back from the app's store;
 *  - a copy then writes its signed manifest beside its destination, every
 *    file in it, and says so.
 *
 * The timestamp authority is left empty here: the leg reaches no network.
 * The RFC 3161 request is the provenance crate's tests (`timestamp.rs`),
 * once against a public TSA by hand.
 */

import { generateKeyPairSync } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Locator, Page } from "@playwright/test";

import { drop, expect, invoke, paths, test } from "./fixtures";
import { census, ended } from "./tree";

type Provenance = { enableByDefault: boolean; showAfterJob: boolean; tsaUrl: string };
const stored = async (page: Page) =>
  (await invoke<{ provenance?: Provenance }>(page, "get_settings")).provenance;

/**
 * Whatever happens in the test, the next specs' copies are not signed: on
 * 2026-12-05 this test failed before putting the switch back, and every later
 * copy of the run wrote a manifest (the small-files bench ran at a quarter of
 * its speed, 265 files/s against its 400 floor).
 */
test.afterEach(async ({ page }) => {
  const now = await invoke<{ provenance?: Provenance }>(page, "get_settings").catch(() => null);
  if (now?.provenance?.enableByDefault)
    await invoke(page, "update_settings", { dto: { ...now, provenance: { ...now.provenance, enableByDefault: false } } });
});

async function forensicTab(page: Page): Promise<Locator> {
  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await modal.locator(".tabs button").filter({ hasText: /Forensic/ }).click();
  await expect(modal.getByTestId("provenance-keygen")).toBeVisible();
  return modal;
}

test("settings: the forensic tab makes, exports and imports its signing key, and a copy writes its signed manifest @settings.forensic", async ({
  page,
  pickers,
}) => {
  const { photos, dest } = paths("forensic");
  // A portable install keeps the signing key in its credential vault (fce86f7,
  // Gemini's S-48); the leg's earlier specs made that vault, so it is unlocked
  // first with the leg's own passphrase, as the collab and remotes specs do
  // (found 2026-12-05: the pane said "kept in its credential file" instead).
  await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" }).catch(() => {});
  let modal = await forensicTab(page);
  const fingerprint = modal.getByTestId("provenance-fingerprint");
  await expect(fingerprint, "no key on a fresh profile").toHaveText(/No signing key yet/);
  await expect(modal.getByTestId("provenance-export"), "nothing to export yet").toBeDisabled();

  // Made: an ed25519 key, by its fingerprint.
  await modal.getByTestId("provenance-keygen").click();
  await expect(fingerprint).toHaveText(/^ed25519:[0-9a-f]{32}$/);
  const made = (await fingerprint.textContent())?.trim();

  // Its public half, where the save dialog says.
  const exported = join(dest, "public.pem");
  await pickers.answer(exported);
  await modal.getByTestId("provenance-export").click();
  await expect.poll(() => existsSync(exported)).toBe(true);
  expect(readFileSync(exported, "utf8")).toContain("-----BEGIN PUBLIC KEY-----");

  // Replaced by an imported PKCS#8 PEM key: asked first, a new fingerprint.
  const imported = join(dest, "signing.pem");
  writeFileSync(imported, generateKeyPairSync("ed25519").privateKey.export({ type: "pkcs8", format: "pem" }));
  await pickers.answer(imported);
  await modal.getByTestId("provenance-import").click();
  await expect(fingerprint).not.toHaveText(made ?? "");
  await expect(fingerprint).toHaveText(/^ed25519:[0-9a-f]{32}$/);

  // The switches: not saved before OK, saved by it.
  await modal.getByTestId("provenance-enable").check();
  await modal.getByTestId("provenance-show-after").check();
  await modal.getByTestId("provenance-tsa-url").fill("");
  expect((await stored(page))?.enableByDefault ?? false, "not saved before OK").toBe(false);
  await modal.getByRole("button", { name: "OK", exact: true }).click();
  await expect.poll(async () => (await stored(page))?.enableByDefault).toBe(true);
  expect((await stored(page))?.showAfterJob).toBe(true);

  // A copy: its manifest beside the destination, every file in it, signed.
  await drop(page, [photos]);
  const dialog = page.getByRole("dialog").filter({ hasText: "Transfer dropped items" });
  await expect(dialog).toBeVisible();
  await pickers.answer(dest);
  await dialog.getByRole("button", { name: "Pick destination" }).click();
  await dialog.getByRole("button", { name: "Start copying" }).click();
  const job = await ended(page, photos);
  expect(job.state, job.lastError ?? "").toBe("succeeded");
  const manifest = join(dest, "Photos.freally-provenance.cbor");
  await expect.poll(() => existsSync(manifest), { timeout: 20_000, message: "the manifest beside the copy" }).toBe(true);
  const bytes = readFileSync(manifest);
  const files = census(photos).size;
  for (const name of ["IMG_0400.CR3", "Edits/edit-0.tif", "readme.txt"])
    expect(bytes.includes(Buffer.from(name)), `${name} is in the manifest`).toBe(true);
  // CBOR: the "signature" key, then its value: a map, never null (0xf6).
  const at = bytes.indexOf(Buffer.from("signature"));
  expect(at, "the manifest has its signature field").toBeGreaterThan(0);
  expect(bytes[at + "signature".length], "signed").not.toBe(0xf6);
  await expect(page.locator(".toast").filter({ hasText: "Provenance manifest saved" }).first()).toContainText(
    `${files} files signed`,
  );

  // Put back: the jobs after this one are not signed.
  modal = await forensicTab(page);
  await modal.getByTestId("provenance-enable").uncheck();
  await modal.getByRole("button", { name: "OK", exact: true }).click();
  await expect.poll(async () => (await stored(page))?.enableByDefault).toBe(false);
});
