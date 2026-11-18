import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * What a drawer opens over itself must be drawn above it.
 *
 * Found by the app leg (2026-11-17, `@library.backup`): the Library drawer
 * covers the window at z-index 85, but the repository wizard it opens
 * ("Repository") sat at 50/51 and the Task center it opens ("Full compact",
 * "Replicate to…") at 41. Both opened behind the drawer: a click that did
 * nothing anyone could see.
 */

const COMPONENTS = join(__dirname, "..", "..", "src", "lib", "components");

/** The z-index a component's stylesheet gives `selector`. */
function zOf(component: string, selector: string): number {
  const source = readFileSync(join(COMPONENTS, `${component}.svelte`), "utf8");
  const style = source.slice(source.indexOf("<style"));
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const rule = style.match(new RegExp(`(?:^|\\n)\\s*${escaped}\\s*\\{([^}]*)\\}`));
  if (!rule) throw new Error(`${component}: no rule for ${selector}`);
  const z = rule[1].match(/z-index:\s*(\d+)/);
  if (!z) throw new Error(`${component} ${selector}: no z-index`);
  return Number(z[1]);
}

/** Every z-index any component's stylesheet sets, with where. */
function everyZ(): { where: string; z: number }[] {
  const out: { where: string; z: number }[] = [];
  for (const file of readdirSync(COMPONENTS).filter((f) => f.endsWith(".svelte"))) {
    const source = readFileSync(join(COMPONENTS, file), "utf8");
    const style = source.slice(source.indexOf("<style"));
    for (const [, z] of style.matchAll(/z-index:\s*(\d+)/g)) out.push({ where: file, z: Number(z) });
  }
  return out;
}

/**
 * Found by the app leg (2026-11-17, `@copy.conflicts`): the toasts sat at
 * z-index 80, under every drawer (85–88) and dialog (90–1000). "Plan
 * exported", "Profile saved", "Backed up…": each raised while a dialog or
 * a drawer was open, and each drawn behind it, unseen.
 */
describe("a toast is drawn above everything it reports on", () => {
  it("above every drawer and dialog of the app", () => {
    const toast = zOf("Toast", ".stack");
    const above = everyZ().filter((e) => e.where !== "Toast.svelte" && e.z >= toast);
    expect(above, "drawn over the toasts").toEqual([]);
  });

  it("and never catches a click meant for what is under it, but its own", () => {
    const source = readFileSync(join(COMPONENTS, "Toast.svelte"), "utf8");
    expect(source).toMatch(/\.stack\s*\{[^}]*pointer-events:\s*none/);
  });
});

describe("what the Library drawer opens is drawn above it", () => {
  const drawer = zOf("LibraryDrawer", ".drawer");

  it("the repository wizard, its scrim and its panel", () => {
    expect(zOf("RepositoryWizard", ".scrim")).toBeGreaterThan(drawer);
    expect(zOf("RepositoryWizard", ".modal")).toBeGreaterThan(zOf("RepositoryWizard", ".scrim"));
  });

  it("the Task center, which Full compact and Replicate open", () => {
    expect(zOf("TaskCenter", ".drawer")).toBeGreaterThan(drawer);
  });

  it("the restore browser", () => {
    expect(zOf("RestoreModal", ".overlay")).toBeGreaterThan(drawer);
  });
});

/** The merge previews open from the conflict dialog and from the Sync drawer: drawn above both. */
describe("the compare view is drawn above what opens it", () => {
  it("above the conflict dialog and the Sync drawer, under the toasts", () => {
    const compare = zOf("MergeCompare", ".backdrop");
    expect(compare).toBeGreaterThan(zOf("ConflictBatchModal", ".backdrop"));
    expect(compare).toBeGreaterThan(zOf("SyncDrawer", ".backdrop"));
    expect(compare).toBeLessThan(zOf("Toast", ".stack"));
  });
});
