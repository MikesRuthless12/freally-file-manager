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

import Peer, { type DataConnection } from "peerjs";
import { invoke } from "@tauri-apps/api/core";

/** What the panel renders. Deliberately includes the "registered but
 *  nobody has connected" case: that state persisting is the only
 *  evidence the desktop can gather that the phone side is missing. */
export type TransportState =
  | { kind: "idle" }
  | { kind: "registering" }
  | { kind: "waiting" }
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

export function startMobileTransport(opts: {
  /** The persisted desktop peer-id the QR tells the phone to dial. */
  peerId: string;
  /** Broker host, or empty for the PeerJS default. */
  brokerHost: string;
  onState: (state: TransportState) => void;
}): MobileTransport {
  const { peerId, brokerHost, onState } = opts;

  // The phone identifies itself on `hello`; every later command is
  // authorised against this key by the Rust side.
  let phonePubkeyHex: string | null = null;
  let deviceLabel = "";
  let stopped = false;

  onState({ kind: "registering" });

  const peer = brokerHost
    ? new Peer(peerId, { host: brokerHost, secure: true, path: "/" })
    : new Peer(peerId);

  peer.on("open", () => {
    if (!stopped) onState({ kind: "waiting" });
  });

  peer.on("error", (err) => {
    if (!stopped) onState({ kind: "error", message: describe(err) });
  });

  peer.on("connection", (conn: DataConnection) => {
    conn.on("data", (raw: unknown) => {
      void handle(conn, raw);
    });
    conn.on("close", () => {
      // Back to waiting rather than idle: the pair-server is still
      // registered and another attempt can arrive.
      phonePubkeyHex = null;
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
        phonePubkeyHex = String(command.phone_pubkey_hex ?? "");
        deviceLabel = String(command.device_label ?? "");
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
        authPubkeyHex: phonePubkeyHex,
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
      if (!phonePubkeyHex) throw new Error("no phone has connected yet");
      await invoke("mobile_pair_commit", {
        phonePubkeyHex,
        deviceLabel,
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
