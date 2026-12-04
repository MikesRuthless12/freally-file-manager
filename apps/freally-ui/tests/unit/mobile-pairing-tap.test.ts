import { readFileSync } from "node:fs";
import { join } from "node:path";

import ts from "typescript";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

// The mobile app installs nothing of its own here (its tsconfig's base is not
// installed), so its .ts files are compiled with this app's TypeScript, as
// mobile-peer-link.test.ts does, and identity.ts is stood in for.
vi.mock("../../../freally-mobile/src/identity", () => ({
  getOrMintPhoneIdentity: () => "b".repeat(64),
  computeSasEmoji: async () => "🐱🐶🦊🐻",
}));
import Pairing from "../../../freally-mobile/src/views/Pairing.svelte";

function loadTs<T>(...path: string[]): T {
  const src = readFileSync(join(__dirname, "..", "..", "..", "freally-mobile", ...path), "utf8");
  const js = ts.transpileModule(src, {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const module = { exports: {} as Record<string, unknown> };
  new Function("module", "exports", js)(module, module.exports);
  return module.exports as T;
}

/**
 * The phone's pairing screen (Gemini's review, S-24):
 * - a crafted pairing link opened on the phone dialled the peer it named at
 *   once, with no tap, and told it the phone's permanent key;
 * - Cancel left the connection open;
 * - the page had no Content-Security-Policy and no Referrer-Policy.
 */
const MOBILE = join(__dirname, "..", "..", "..", "freally-mobile");
const TOKEN = `cthat-pair://desk-peer?sas=${"0".repeat(52)}&dpk=${"0".repeat(52)}`;
const settle = async () => {
  for (let i = 0; i < 5; i++) await new Promise((r) => setTimeout(r, 0));
  flushSync();
};

let shown: ReturnType<typeof mount> | null = null;
afterEach(() => {
  if (shown) unmount(shown);
  shown = null;
  document.body.innerHTML = "";
  history.replaceState(null, "", "/");
});

function open(props: Record<string, unknown>) {
  const target = document.createElement("div");
  document.body.append(target);
  shown = mount(Pairing, { target, props });
  return target;
}

const button = (root: HTMLElement, label: string) =>
  [...root.querySelectorAll("button")].find((b) => b.textContent?.trim() === label)!;

describe("the phone's pairing screen (S-24)", () => {
  it("a scanned link fills the form but dials nothing until Continue is tapped", async () => {
    history.replaceState(null, "", `/#${TOKEN}`);
    const onVerifyReady = vi.fn();
    const root = open({ onPaired: vi.fn(), onVerifyReady, onCancel: vi.fn(), initialUrl: TOKEN });
    await settle();
    expect(onVerifyReady).not.toHaveBeenCalled();

    button(root, "Continue").click();
    await settle();
    expect(onVerifyReady).toHaveBeenCalledWith("desk-peer", expect.any(String));
  });

  it("Cancel hangs up", async () => {
    const onCancel = vi.fn();
    const root = open({ onPaired: vi.fn(), onVerifyReady: vi.fn(), onCancel, initialUrl: TOKEN });
    await settle();
    button(root, "Continue").click();
    await settle();
    button(root, "Cancel").click();
    expect(onCancel).toHaveBeenCalledOnce();
  });

  it("the link's token leaves the address on every start, paired or not", async () => {
    const { takePairFragment } = loadTs<{ takePairFragment: () => string | null }>("src", "pair-link.ts");
    history.replaceState(null, "", `/app/?v=1#${TOKEN}`);
    expect(takePairFragment()).toBe(TOKEN);
    expect(window.location.hash).toBe("");
    expect(window.location.pathname + window.location.search).toBe("/app/?v=1");
    expect(takePairFragment()).toBeNull();
    const app = readFileSync(join(MOBILE, "src", "App.svelte"), "utf8");
    expect(app).toMatch(/takePairFragment\(\)/);
  });

  it("the page carries a Content-Security-Policy and sends no referrer", () => {
    const html = readFileSync(join(MOBILE, "index.html"), "utf8");
    const csp = html.match(/http-equiv="Content-Security-Policy"\s+content="([^"]+)"/)?.[1] ?? "";
    for (const rule of ["default-src 'self'", "base-uri 'self'", "object-src 'none'", "form-action 'none'"]) {
      expect(csp).toContain(rule);
    }
    expect(html).toMatch(/<meta name="referrer" content="no-referrer"/);
    const conf = JSON.parse(readFileSync(join(MOBILE, "src-tauri", "tauri.conf.json"), "utf8"));
    expect(conf.app.security.csp).toContain("base-uri 'self'");
  });
});
