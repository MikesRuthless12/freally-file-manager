/**
 * The queue's own controls on the release app (roadmap 17.5k, the queue
 * area): F2 queue mode switched on and off from the keyboard. The backend
 * keeps no readable state for it (a transient flag), so the request each
 * press sends is read, with its answer, and the footer's pill.
 */

import type { Request } from "@playwright/test";

import { expect, test } from "./fixtures";

test("queue: F2 turns queue mode on and off, the backend told each time and the footer saying so @queue.f2-mode", async ({ page }) => {
  const told: boolean[] = [];
  const onRequest = (r: Request) => {
    if (/ipc\.localhost\/queue_set_f2_mode/.test(r.url())) told.push(Boolean(JSON.parse(r.postData() ?? "{}").enabled));
  };
  page.on("request", onRequest);
  try {
    await page.keyboard.press("Escape");
    await page.locator("main").first().click({ position: { x: 5, y: 5 } }).catch(() => {});
    const pill = page.locator("footer .f2-pill");
    await page.keyboard.press("F2");
    await expect.poll(() => told.at(-1)).toBe(true);
    await expect(pill).toHaveText("F2 queue mode: ON");
    await expect(page.locator(".toast").filter({ hasText: "F2 queue mode ON" })).toBeVisible();
    await page.keyboard.press("F2");
    await expect.poll(() => told.at(-1)).toBe(false);
    await expect(pill).toHaveCount(0);
  } finally {
    page.off("request", onRequest);
  }
});
