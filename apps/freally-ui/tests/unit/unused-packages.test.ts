import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

/**
 * Gemini's review, O-25: the app is Svelte, and nothing in it imports
 * React or Fluent, yet `react`, `react-dom` and `@fluent/bundle` were
 * production dependencies (with React's test and type packages beside
 * them): installed, locked and audited for nothing.
 */
describe("package.json", () => {
  it("lists no React or Fluent package the app never imports", () => {
    const pkg = JSON.parse(readFileSync(join(__dirname, "..", "..", "package.json"), "utf8"));
    const listed = { ...pkg.dependencies, ...pkg.devDependencies };
    for (const name of [
      "react",
      "react-dom",
      "@fluent/bundle",
      "@testing-library/react",
      "@types/react",
      "@types/react-dom",
    ]) {
      expect(listed, name).not.toHaveProperty(name);
    }
  });
});
