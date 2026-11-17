import { describe, expect, it } from "vitest";

import { osOf, systemCopyKeys } from "../../src/lib/os";

describe("the system the window runs on", () => {
  it("is read from the WebView's user agent", () => {
    expect(osOf("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/131")).toBe("windows");
    expect(osOf("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5) AppleWebKit/605.1.15")).toBe("macos");
    expect(osOf("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15")).toBe("linux");
  });

  it("names the system's own copy: Windows Explorer, Finder, the file manager", () => {
    expect(systemCopyKeys("windows").name).toBe("paste-chooser-system-copy");
    expect(systemCopyKeys("macos").name).toBe("paste-chooser-system-mac");
    expect(systemCopyKeys("linux").name).toBe("paste-chooser-system-linux");
  });
});
