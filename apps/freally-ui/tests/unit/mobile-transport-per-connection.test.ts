import { beforeEach, describe, expect, it, vi } from "vitest";

/**
 * The desktop's pairing server, one identity per phone connection (Gemini's
 * review, S-23). One `phonePubkeyHex` was shared by every PeerJS connection:
 * a second peer that never said `hello` had its commands run as the phone
 * that had, and its connection closing wiped that phone's identity.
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
  sent: unknown[] = [];
  send(data: unknown): void {
    this.sent.push(data);
  }
}

const made = vi.hoisted(() => ({ peers: [] as unknown[] }));
const calls = vi.hoisted(() => [] as { cmd: string; args: Record<string, unknown> }[]);

vi.mock("peerjs", () => ({
  default: class extends (class {
    handlers = new Map<string, ((...a: unknown[]) => void)[]>();
    on(event: string, handler: (...a: unknown[]) => void): void {
      this.handlers.set(event, [...(this.handlers.get(event) ?? []), handler]);
    }
    emit(event: string, ...args: unknown[]): void {
      for (const handler of this.handlers.get(event) ?? []) handler(...args);
    }
    destroy(): void {}
  }) {
    constructor() {
      super();
      made.peers.push(this);
    }
  },
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args: Record<string, unknown>) => {
    calls.push({ cmd, args });
    if (cmd === "mobile_pair_sas") return "🐱🐶🦊🐻";
    if (cmd === "mobile_handle_remote_command") return JSON.stringify({ kind: "ok" });
    return null;
  }),
}));

import { startMobileTransport } from "../../src/lib/mobile-transport";

const PHONE = "a".repeat(64);
const settle = () => new Promise((r) => setTimeout(r, 0));

function start() {
  const transport = startMobileTransport({ peerId: "desk", brokerHost: "", onState: () => {} });
  const peer = made.peers[made.peers.length - 1] as Emitter;
  const dial = () => {
    const conn = new FakeConn();
    peer.emit("connection", conn);
    return conn;
  };
  return { transport, dial };
}

const remoteAuth = () =>
  calls.filter((c) => c.cmd === "mobile_handle_remote_command").map((c) => c.args.authPubkeyHex);

beforeEach(() => {
  calls.length = 0;
});

describe("one identity per phone connection (S-23)", () => {
  it("a second peer's commands are never run as the phone that said hello", async () => {
    const { dial } = start();
    const phone = dial();
    phone.emit("data", { kind: "hello", phone_pubkey_hex: PHONE, device_label: "Phone", req_id: 1 });
    await settle();
    const stranger = dial();
    stranger.emit("data", { kind: "list_jobs", req_id: 2 });
    await settle();
    expect(remoteAuth()).toEqual([PHONE, null]);
  });

  it("another connection closing leaves the paired phone's identity alone", async () => {
    const { transport, dial } = start();
    const phone = dial();
    phone.emit("data", { kind: "hello", phone_pubkey_hex: PHONE, device_label: "Phone", req_id: 1 });
    await settle();
    const stranger = dial();
    stranger.emit("close");
    phone.emit("data", { kind: "list_jobs", req_id: 2 });
    await settle();
    expect(remoteAuth()).toEqual([PHONE, PHONE]);
    await transport.confirmPairing();
    const commit = calls.find((c) => c.cmd === "mobile_pair_commit");
    expect(commit?.args.phonePubkeyHex).toBe(PHONE);
  });

  it("the phone whose connection closed can no longer be confirmed", async () => {
    const { transport, dial } = start();
    const phone = dial();
    phone.emit("data", { kind: "hello", phone_pubkey_hex: PHONE, device_label: "Phone", req_id: 1 });
    await settle();
    phone.emit("close");
    await expect(transport.confirmPairing()).rejects.toThrow(/no phone/);
  });
});
