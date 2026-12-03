import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Settings saves nothing until Apply or OK, and Cancel puts everything back
 * (the fleet's rule). The "start with the OS" box changed the OS the moment
 * it was clicked, so Cancel left it changed (Gemini's review, B-107).
 */
describe("start with the OS waits for Apply", () => {
  const src = readFileSync(
    join(__dirname, "..", "..", "src", "lib", "components", "SettingsModal.svelte"),
    "utf8",
  );
  const handler = src.slice(
    src.indexOf("function onAutostartToggle("),
    src.indexOf("\n  }\n", src.indexOf("function onAutostartToggle(")),
  );

  it("the box only records what is wanted", () => {
    expect(handler).toContain("autostartWanted =");
    expect(handler).not.toContain("autostartSet(");
  });

  it("Apply and OK set it; Cancel drops it", () => {
    expect(src).toMatch(/if \(autostartDirty && !\(await saveAutostart\(\)\)\) return false;/);
    expect(src).toMatch(/function cancel\(\) \{[\s\S]*?autostartWanted = null;[\s\S]*?closeSettings\(\);/);
    expect(src).toMatch(/const dirty = \$derived\([\s\S]*?autostartDirty/);
  });
});
