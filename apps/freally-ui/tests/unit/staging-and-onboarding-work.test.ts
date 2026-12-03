import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

const components = join(__dirname, "..", "..", "src", "lib", "components");
const read = (name: string) => readFileSync(join(components, name), "utf8");

/**
 * Gemini's review, O-28: the phone-onboarding modal made its QR code over
 * IPC at every launch, open or not; and the drop staging dialog worked
 * out each row's group bounds by scanning the whole list, for every row.
 */
describe("work done only when needed", () => {
  it("makes the onboarding QR only once the modal opens", () => {
    const modal = read("MobileOnboardingModal.svelte");
    expect(modal).not.toMatch(/onMount\(async \(\) => \{\s*await loadQr\(\);/);
    expect(modal).toMatch(/\$effect\(\(\) => \{\s*if \(open && qrPngBase64 === null\)/);
  });

  it("finds the groups' edges in one pass, not one per row", () => {
    const dialog = read("DropStagingDialog.svelte");
    const start = dialog.indexOf("function groupBounds(");
    const body = dialog.slice(start, dialog.indexOf("\n  }\n", start));
    expect(body).not.toMatch(/for \(|findIndex|\.filter\(/);
    expect(dialog).toContain("const groupEdges = $derived.by(");
  });
});
