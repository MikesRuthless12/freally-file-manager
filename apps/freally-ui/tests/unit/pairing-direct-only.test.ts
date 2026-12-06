import { describe, expect, it } from "vitest";

import { DIRECT_ONLY_ICE, peerOptions } from "../../src/lib/mobile-transport";

/**
 * The owner's choice (2026-12-05: "Direct only, no relay"; Microsoft's
 * US 9,265,079 claims pairing over a channel through a remote system): the
 * desktop's peer is given STUN servers only, with or without its own broker,
 * so its traffic with the phone is never relayed through a server.
 */
describe("the desktop's peer", () => {
  it("uses STUN only, never a relay", () => {
    const urls = DIRECT_ONLY_ICE.iceServers.flatMap((s) => [s.urls].flat());
    expect(urls.length).toBeGreaterThan(0);
    for (const url of urls) expect(url).toMatch(/^stun:/);
  });

  it("passes it on with the public broker and with the person's own", () => {
    expect(peerOptions(null).config).toBe(DIRECT_ONLY_ICE);
    const own = peerOptions("peer.example.org");
    expect(own).toMatchObject({ host: "peer.example.org", secure: true, path: "/" });
    expect(own.config).toBe(DIRECT_ONLY_ICE);
  });
});
