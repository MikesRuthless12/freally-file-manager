import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * The error drawer's fold button collapses and expands the drawer. Until
 * 2026-11-21 (the RC mark's `/simplify`) its accessible name was "Close" in
 * both states (`collapsed ? t("action-close") : t("action-close")`), so a
 * screen reader announced a close that closes nothing. It is named for what
 * it does, as its tooltip already was.
 */
const DRAWER = join(__dirname, "..", "..", "src", "lib", "components", "ErrorPromptDrawer.svelte");

describe("the error drawer's fold button", () => {
  const source = readFileSync(DRAWER, "utf8");
  const button = /<button\s+class="collapse"[\s\S]*?>/.exec(source)?.[0] ?? "";

  it("is found", () => {
    expect(button).not.toBe("");
  });

  it("is named for collapsing and expanding, never Close", () => {
    expect(button).toContain('aria-label={t("error-drawer-toggle")}');
    expect(button).not.toContain("action-close");
  });
});
