// A job of several items is named by them in the rail (owner, 2026-12-02,
// after one paste of many items became one job: "the rail name 'N items
// from <folder>'"). It used to show only the folder they share ("Downloads").
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

import { jobTitle } from "../../src/lib/job-title";

const t = (key: string, args?: Record<string, string | number>) => `${key}:${JSON.stringify(args ?? {})}`;

describe("a job's title in the rail", () => {
  it("is its name for a job of one item", () => {
    expect(jobTitle({ name: "Holiday", items: [] }, t)).toBe("Holiday");
    expect(jobTitle({ name: "Holiday", items: ["C:/a/Holiday"] }, t)).toBe("Holiday");
    expect(jobTitle({ name: "Holiday" }, t)).toBe("Holiday");
  });

  it("is 'N items from <folder>' for a job of several", () => {
    expect(jobTitle({ name: "Downloads", items: ["a", "b", "c"] }, t)).toBe('job-items-from:{"count":3,"folder":"Downloads"}');
  });

  it("is said in every language", () => {
    const root = join(__dirname, "..", "..", "..", "..", "locales");
    for (const code of readdirSync(root)) {
      const ftl = readFileSync(join(root, code, "freally.ftl"), "utf8");
      expect(ftl, `${code} has job-items-from`).toMatch(/^job-items-from = /m);
      expect(ftl.split(/^job-items-from = /m)[1].split(/\n(?=\S)/)[0], `${code} uses both values`).toMatch(
        /\{ ?\$count ?[}-][\s\S]*\{ ?\$folder ?\}|\{ ?\$folder ?\}[\s\S]*\{ ?\$count ?[}-]/,
      );
    }
  });
});
