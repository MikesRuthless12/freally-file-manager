/** Desktop half of the phone pairing channel.
 *
 *  Everything around this existed already — pairing tokens, the SAS
 *  fingerprint, the challenge-response handshake, the whole
 *  `RemoteCommand` / `RemoteResponse` vocabulary, and a
 *  `mobile_pair_commit` command registered with Tauri. What was missing
 *  was anything that actually joined the broker: no `peerjs` dependency
 *  on the desktop, no `RTCPeerConnection`, and nothing invoking
 *  `mobile_pair_commit`. "Start pairing" minted a peer-id and a QR, and
 *  then nothing listened — so a phone had nowhere to connect, whether or
 *  not the app was installed.
 *
 *  This registers the persisted peer-id with the broker and answers the
 *  phone. The phone is the caller (`peer.connect(desktopPeerId)`); the
 *  desktop only ever accepts.
 *
 *  Wire shape, fixed by `apps/freally-mobile/src/peer.ts`: each request
 *  is `{ req_id, ...RemoteCommand }` and each reply must carry the same
 *  `req_id` alongside the `RemoteResponse` fields, because the phone
 *  matches them through a pending-request map. `serialization: "json"`
 *  is the phone's choice and PeerJS requires both ends to agree.
 *
 *  Commands are not interpreted here. They go straight to
 *  `mobile_handle_remote_command`, which owns path validation and the
 *  per-command authorisation check against the paired-device list. The
 *  one thing this file inspects is `hello`, because that is where a
 *  phone announces its public key and the desktop has to show the user a
 *  SAS to compare.
 */

import Peer, { type DataConnection, type PeerOptions } from "peerjs";

/**
 * STUN only, never a relay (the owner's choice, 2026-12-05: *"Direct only, no
 * relay"*). Microsoft's US 9,265,079 claims pairing a phone over a channel
 * through a remote system, which PeerJS's own TURN relays made true on some
 * networks. With STUN only, the broker just introduces the two peers and their
 * traffic runs directly between them; a network that blocks that says so.
 * Google's public STUN server needs no account (the rule *Nothing to pay for*).
 */
export const DIRECT_ONLY_ICE = { iceServers: [{ urls: "stun:stun.l.google.com:19302" }] };

/** The peer's options: the person's own broker when set, and never a relay. */
export function peerOptions(brokerHost: string | null | undefined): PeerOptions {
  return brokerHost
    ? { host: brokerHost, secure: true, path: "/", config: DIRECT_ONLY_ICE }
    : { config: DIRECT_ONLY_ICE };
}
import { invoke } from "@tauri-apps/api/core";

/** What the panel renders. Deliberately includes the "registered but
 *  nobody has connected" case: that state persisting is the only
 *  evidence the desktop can gather that the phone side is missing. */
export type TransportState =
  | { kind: "idle" }
  | { kind: "registering" }
  | { kind: "waiting" }
  /** A phone has opened the channel but has not identified itself yet.
   *  Reaching the point where the glyphs can be shown takes a few seconds
   *  — broker registration, then ICE, then the `hello` round trip — and
   *  without this the panel sits on the QR the whole time looking like
   *  nothing happened. */
  | { kind: "phone-dialling" }
  | {
      kind: "phone-connected";
      deviceLabel: string;
      phonePubkeyHex: string;
      sasEmoji: string;
    }
  | { kind: "error"; message: string };

export interface MobileTransport {
  /** Commit the pairing the connected phone is waiting on. Called after
   *  the user confirms the emoji match — `mobile_pair_commit` refuses
   *  without that explicit confirmation and recomputes the SAS itself. */
  confirmPairing(): Promise<void>;
  stop(): void;
}

/** Map PeerJS's error vocabulary onto something a user can act on. */
function describe(err: unknown): string {
  const type = (err as { type?: string } | null)?.type;
  switch (type) {
    case "unavailable-id":
      // Another instance of this desktop still holds the id, or the
      // broker has not yet expired a previous registration.
      return "This desktop's peer-id is already registered with the broker — stop pairing, wait a moment, and start again.";
    case "network":
    case "server-error":
    case "socket-error":
    case "socket-closed":
      return "Could not reach the PeerJS broker. Check the connection, or try the other broker in the list.";
    case "browser-incompatible":
      return "This build's webview does not support WebRTC.";
    default:
      return String(err);
  }
}

/** The one live registration for this process.
 *
 *  It used to be owned by `MobilePanel`, which sits behind
 *  `{:else if activeTab === "mobile"}` and therefore unmounts the instant
 *  you switch Settings tabs. Its `onDestroy` destroyed the peer, so the
 *  desktop stopped listening as soon as you looked at anything else — a
 *  paired phone dropped mid-session and "Retry connection" then dialled a
 *  peer-id nobody was registered under, forever.
 *
 *  The registration belongs to the app, not to a tab. Nothing tears it
 *  down but an explicit Stop pairing or the window closing. */
let live: { transport: MobileTransport; peerId: string; broker: string } | null = null;
const listeners = new Set<(s: TransportState) => void>();
let lastState: TransportState = { kind: "idle" };

/** Start the registration if it is not already up for this peer-id and
 *  broker, and subscribe to its state. Returns an unsubscribe. */
export function ensureMobileTransport(opts: {
  peerId: string;
  brokerHost: string;
  onState: (state: TransportState) => void;
}): () => void {
  const { peerId, brokerHost, onState } = opts;
  listeners.add(onState);
  onState(lastState);

  const stale = live && (live.peerId !== peerId || live.broker !== brokerHost);
  if (stale) {
    live!.transport.stop();
    live = null;
  }
  if (!live) {
    const transport = startMobileTransport({
      peerId,
      brokerHost,
      onState: (s) => {
        lastState = s;
        for (const l of listeners) l(s);
      },
    });
    live = { transport, peerId, broker: brokerHost };
  }
  return () => listeners.delete(onState);
}

/** The live registration, for committing a pairing. */
export function activeMobileTransport(): MobileTransport | null {
  return live?.transport ?? null;
}

/** Tear the registration down. Only an explicit Stop pairing, or the app
 *  shutting down, should call this — not a component unmounting. */
export function stopMobileTransport(): void {
  live?.transport.stop();
  live = null;
  lastState = { kind: "idle" };
  for (const l of listeners) l(lastState);
}

export function startMobileTransport(opts: {
  /** The persisted desktop peer-id the QR tells the phone to dial. */
  peerId: string;
  /** Broker host, or empty for the PeerJS default. */
  brokerHost: string;
  onState: (state: TransportState) => void;
}): MobileTransport {
  const { peerId, brokerHost, onState } = opts;

  // The phone identifies itself on `hello`; every later command is
  // authorised against this key by the Rust side. Kept per connection: one
  // shared key let a second peer's commands run as the phone that had said
  // `hello`, and that peer's closing wiped the phone's key (Gemini's
  // review, S-23). `pairing` is the phone the panel shows for confirming.
  const identities = new Map<DataConnection, string>();
  let pairing: { conn: DataConnection; phonePubkeyHex: string; deviceLabel: string } | null =
    null;
  let stopped = false;

  onState({ kind: "registering" });

  const peer = new Peer(peerId, peerOptions(brokerHost));

  peer.on("open", () => {
    if (!stopped) onState({ kind: "waiting" });
  });

  peer.on("error", (err) => {
    if (!stopped) onState({ kind: "error", message: describe(err) });
  });

  peer.on("connection", (conn: DataConnection) => {
    // Something is dialling. Say so immediately rather than after the
    // `hello` round trip, which is seconds away.
    if (!stopped) onState({ kind: "phone-dialling" });
    conn.on("data", (raw: unknown) => {
      void handle(conn, raw);
    });
    conn.on("close", () => {
      identities.delete(conn);
      // Another peer going leaves the phone being paired as it is.
      if (pairing && pairing.conn !== conn) return;
      pairing = null;
      // Back to waiting rather than idle: the pair-server is still
      // registered and another attempt can arrive.
      if (!stopped) onState({ kind: "waiting" });
    });
  });

  async function handle(conn: DataConnection, raw: unknown): Promise<void> {
    if (!raw || typeof raw !== "object") return;
    const wire = raw as Record<string, unknown> & { req_id?: number };
    const reqId = wire.req_id;
    const { req_id: _drop, ...command } = wire;

    try {
      if (command.kind === "hello") {
        const phonePubkeyHex = String(command.phone_pubkey_hex ?? "");
        const deviceLabel = String(command.device_label ?? "");
        identities.set(conn, phonePubkeyHex);
        pairing = { conn, phonePubkeyHex, deviceLabel };
        // Derived in Rust against the pending token's seed — the same
        // function `mobile_pair_commit` will recompute, so the emoji the
        // user compares cannot disagree with the emoji that gates the
        // commit.
        const sasEmoji = await invoke<string>("mobile_pair_sas", {
          phonePubkeyHex,
        });
        onState({ kind: "phone-connected", deviceLabel, phonePubkeyHex, sasEmoji });
      }

      const responseJson = await invoke<string>("mobile_handle_remote_command", {
        commandJson: JSON.stringify(command),
        authPubkeyHex: identities.get(conn) ?? null,
      });
      reply(conn, reqId, JSON.parse(responseJson) as Record<string, unknown>);
    } catch (e) {
      // The phone is waiting on this `req_id`; failing silently would
      // hang it until its own 10 s timeout.
      reply(conn, reqId, { kind: "error", message: String(e) });
    }
  }

  function reply(conn: DataConnection, reqId: unknown, body: Record<string, unknown>): void {
    conn.send(reqId === undefined ? body : { req_id: reqId, ...body });
  }

  return {
    async confirmPairing() {
      if (!pairing) throw new Error("no phone has connected yet");
      await invoke("mobile_pair_commit", {
        phonePubkeyHex: pairing.phonePubkeyHex,
        deviceLabel: pairing.deviceLabel,
        pushTarget: null,
        // The phone does not send its own emoji back — there is no such
        // command in the wire vocabulary — so the comparison is the
        // user's, and `user_confirmed_match` is what carries it.
        phoneSasEmoji: null,
        userConfirmedMatch: true,
      });
    },
    stop() {
      stopped = true;
      try {
        peer.destroy();
      } catch {
        // Already torn down; nothing to release.
      }
      onState({ kind: "idle" });
    },
  };
}
