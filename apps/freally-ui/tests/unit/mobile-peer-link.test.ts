import { readFileSync } from "node:fs";
import { join } from "node:path";

import ts from "typescript";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

/**
 * The phone's PeerLink (apps/freally-mobile/src/peer.ts), against a stand-in
 * for PeerJS (Gemini's review, B-109):
 * - PeerJS's "disconnected" is the broker going, not the phone's data
 *   channel, which keeps working; it was read as the session ending;
 * - an old peer's "close", fired by the teardown of a new connect(), set
 *   the new attempt to "disconnected";
 * - an answered send() left its 10 s timer running.
 */
type Handler = (...args: unknown[]) => void;

class Emitter {
  handlers = new Map<string, Handler[]>();
  on(event: string, handler: Handler): void {
    this.handlers.set(event, [...(this.handlers.get(event) ?? []), handler]);
  }
  emit(event: string, ...args: unknown[]): void {
    for (const handler of this.handlers.get(event) ?? []) handler(...args);
  }
}

class FakeConn extends Emitter {
  open = false;
  sent: unknown[] = [];
  send(data: unknown): void {
    this.sent.push(data);
  }
  close(): void {
    this.open = false;
  }
}

class FakePeer extends Emitter {
  static made: FakePeer[] = [];
  conn: FakeConn | null = null;
  reconnects = 0;
  destroyed = false;
  args: unknown[];
  constructor(...args: unknown[]) {
    super();
    this.args = args;
    FakePeer.made.push(this);
  }
  connect(): FakeConn {
    this.conn = new FakeConn();
    return this.conn;
  }
  reconnect(): void {
    this.reconnects++;
  }
  destroy(): void {
    this.destroyed = true;
  }
}

// The mobile app installs nothing of its own here, so its peer.ts is
// compiled with this app's TypeScript and run with the stand-in for PeerJS.
type Link = {
  connect(id: string): void;
  send(cmd: unknown): Promise<unknown>;
  getStatus(): { kind: string };
};
const PeerLink = (() => {
  const src = readFileSync(join(__dirname, "..", "..", "..", "freally-mobile", "src", "peer.ts"), "utf8");
  const js = ts.transpileModule(src, {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true },
  }).outputText;
  const module = { exports: {} as Record<string, unknown> };
  const load = (id: string) => {
    if (id === "peerjs") return { __esModule: true, default: FakePeer };
    throw new Error(`peer.ts needs ${id}`);
  };
  new Function("require", "module", "exports", js)(load, module, module.exports);
  return module.exports.PeerLink as new () => Link;
})();

function connected(): { link: Link; peer: FakePeer; conn: FakeConn } {
  const link = new PeerLink();
  link.connect("desktop");
  const peer = FakePeer.made.at(-1)!;
  peer.emit("open");
  const conn = peer.conn!;
  conn.open = true;
  conn.emit("open");
  return { link, peer, conn };
}

describe("the phone's link to the desktop", () => {
  beforeEach(() => {
    FakePeer.made = [];
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  // The owner's choice (2026-12-05, Microsoft US 9,265,079): the phone and
  // the PC talk directly, never through a relay. Its peer is given STUN
  // servers only, so PeerJS's own TURN relays are never used.
  it("asks for STUN only, never a relay", () => {
    connected();
    const opts = FakePeer.made.at(-1)!.args[1] as { config?: { iceServers?: { urls: string | string[] }[] } };
    const servers = opts?.config?.iceServers ?? [];
    expect(servers.length).toBeGreaterThan(0);
    for (const s of servers) {
      for (const url of [s.urls].flat()) expect(url).toMatch(/^stun:/);
    }
  });

  it("stays connected when only the broker goes, and finds the broker again", () => {
    const { link, peer } = connected();
    peer.emit("disconnected");
    expect(link.getStatus().kind).toBe("connected");
    expect(peer.reconnects).toBe(1);
  });

  it("is disconnected when the broker goes with no channel open", () => {
    const { link, peer, conn } = connected();
    conn.open = false;
    peer.emit("disconnected");
    expect(link.getStatus().kind).toBe("disconnected");
  });

  it("an old connection's close does not end a new attempt", () => {
    const { link, peer, conn } = connected();
    link.connect("desktop");
    expect(link.getStatus().kind).toBe("connecting");
    conn.emit("close");
    peer.emit("disconnected");
    peer.emit("error", new Error("old"));
    expect(link.getStatus().kind).toBe("connecting");
  });

  it("an answered send leaves no timer behind", async () => {
    const { link, conn } = connected();
    expect(vi.getTimerCount()).toBe(0);
    const answer = link.send({ kind: "list_jobs" } as never);
    const sent = conn.sent[0] as { req_id: number };
    conn.emit("data", { req_id: sent.req_id, kind: "jobs", jobs: [] });
    await answer;
    expect(vi.getTimerCount()).toBe(0);
  });
});

describe("the phone's dashboard", () => {
  const src = readFileSync(
    join(__dirname, "..", "..", "..", "freally-mobile", "src", "views", "Dashboard.svelte"),
    "utf8",
  );
  it("keys its live files by their own number", () => {
    expect(src).toMatch(/\{#each liveFiles as f \(f\.seq\)\}/);
    expect(src).toMatch(/seq: nextLiveFile\+\+/);
  });
  it("says hello before it asks for anything", () => {
    expect(src).toMatch(/await hello\(\);\s*if \(gone\) return;\s*void refresh\(\);/);
  });
  it("says hello with the name it was paired under", () => {
    expect(src).toMatch(/device_label: deviceLabel,/);
    expect(src).not.toMatch(/device_label: "phone"/);
    const app = readFileSync(join(__dirname, "..", "..", "..", "freally-mobile", "src", "App.svelte"), "utf8");
    expect(app).toMatch(/<Dashboard \{link\} deviceLabel=\{pair\.deviceLabel\} \/>/);
  });
});

describe("the phone's wait for the desktop", () => {
  const src = readFileSync(join(__dirname, "..", "..", "..", "freally-mobile", "src", "App.svelte"), "utf8");
  it("clears its timer once settled", () => {
    expect(src).toMatch(/const timer = setTimeout\(/);
    expect(src).toMatch(/clearTimeout\(timer\);/);
  });
});
