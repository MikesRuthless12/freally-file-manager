/**
 * Settings → Collaboration on the release app: a key made for a new member
 * (its secret shown once, its public key filled in), the member added, the
 * verification code two people read to each other, a file sealed for the
 * team and opened again with that member's secret (byte for byte), and the
 * member removed (listed as removed). The scratch profile's own roster; the
 * leg's portable credential file is unlocked with a passphrase of its own.
 */

import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { expect, invoke, paths, test } from "./fixtures";

test("settings: a team member's key made and added, the code read, a file sealed for the team and opened with their secret, the member removed @settings.collab", async ({
  page,
  pickers,
  guard,
}) => {
  // The admin key lives in the portable credential file: unlocked for this run.
  await invoke(page, "portable_credentials_unlock", { passphrase: "leg-collab-passphrase" });

  await page.locator("footer").getByRole("button", { name: /settings/i }).click();
  const modal = page.getByRole("dialog").filter({ hasText: "Settings" }).first();
  await expect(modal).toBeVisible();
  await modal.locator(".tabs button").filter({ hasText: /^\s*Collaboration\s*$/ }).click();

  // A key for someone new: the secret shown once, their public key filled in.
  await modal.getByRole("button", { name: "Generate a key for someone" }).click();
  const secret = (await modal.locator("pre.collab-secret").innerText()).trim();
  expect(secret.length, "the secret shown once").toBeGreaterThan(20);
  const recipient = modal.getByLabel("Their public key");
  await expect(recipient).not.toHaveValue("");
  const publicKey = await recipient.inputValue();
  await modal.getByLabel("Name").fill("Leg member");
  await modal.getByRole("button", { name: "Add", exact: true }).click();
  const member = modal.locator(".collab-members li").filter({ hasText: "Leg member" });
  await expect(member).toBeVisible();

  // The verification code: the same for both orders.
  await modal.getByLabel("A", { exact: true }).fill(publicKey);
  await modal.getByLabel("B", { exact: true }).fill(secret);
  await modal.getByRole("button", { name: "Verification code" }).click();
  const code = (await modal.locator("pre.collab-sas").innerText()).trim();
  expect(code.length).toBeGreaterThan(3);
  expect(await invoke<string>(page, "collab_sas", { a: secret, b: publicKey })).toBe(code);

  // A file sealed for the team, then opened with the member's secret.
  const dir = paths("collab").dest;
  const plain = join(dir, "notes.txt");
  const sealed = `${plain}.team`;
  const opened = join(dir, "notes-opened.txt");
  for (const f of [sealed, opened]) rmSync(f, { force: true });
  writeFileSync(plain, "for the team only\n");
  await pickers.answer(plain, sealed);
  await modal.getByRole("button", { name: "Encrypt a file for the team…" }).click();
  await expect(page.locator(".toast").filter({ hasText: "File encrypted for the team" })).toBeVisible();
  await expect.poll(() => existsSync(sealed)).toBe(true);
  expect(readFileSync(sealed).includes(Buffer.from("for the team only")), "sealed, not plain").toBe(false);

  const decrypt = modal.getByRole("button", { name: "Decrypt a file…" });
  await expect(decrypt, "asks for the secret first").toBeDisabled();
  await modal.getByLabel("Your identity secret").fill(secret);
  await pickers.answer(sealed, opened);
  await decrypt.click();
  await expect(page.locator(".toast").filter({ hasText: "File decrypted" })).toBeVisible();
  await expect.poll(() => existsSync(opened)).toBe(true);
  expect(readFileSync(opened, "utf8")).toBe("for the team only\n");

  // Removed (asked first), but never the last member: the roster could no
  // longer be read. Refused, and said.
  const lastOne = /refusing to remove the last member/;
  guard.expect(lastOne);
  guard.allowToast(lastOne);
  await pickers.answer(true);
  await member.getByRole("button", { name: "Remove" }).click();
  await expect(page.locator(".toast").filter({ hasText: lastOne })).toBeVisible();
  await expect(member).toHaveCount(1);

  // A second member added, then removed: listed as removed, no longer a member.
  await modal.getByRole("button", { name: "Generate a key for someone" }).click();
  await expect(recipient).not.toHaveValue(publicKey);
  await modal.getByLabel("Name").fill("Leg second");
  await modal.getByRole("button", { name: "Add", exact: true }).click();
  const second = modal.locator(".collab-members li").filter({ hasText: "Leg second" });
  await expect(second).toBeVisible();
  await pickers.answer(true);
  await second.getByRole("button", { name: "Remove" }).click();
  await expect(second).toHaveCount(0);
  await expect(modal).toContainText("Removed: Leg second");
  await modal.getByRole("button", { name: "Cancel", exact: true }).click();
});
