// PeerJS data-channel wrapper with reconnect + typed message
// dispatch.

import type { DataConnection } from "peerjs";
import Peer from "peerjs";

import type { RemoteCommand, RemoteResponse } from "./protocol";

export type PeerStatus =
  | { kind: "idle" }
  | { kind: "connecting"; desktopPeerId: string }
  | { kind: "connected"; desktopPeerId: string }
  | { kind: "error"; message: string }
  | { kind: "disconnected" };

export type PeerEventListener = (event: RemoteResponse) => void;

/// Manages the PeerJS lifecycle from the phone side.
///
/// - `connect(desktopPeerId)` opens a data channel against the
///   given peer-id (looked up via the PeerJS broker).
/// - `send(cmd)` writes a typed `RemoteCommand`; resolves with the
///   matching `RemoteResponse` paired by request id.
/// - Streaming `RemoteResponse`s the desktop pushes (job_progress,
///   globals_tick, etc.) flow through the listener registered via
///   `onEvent`.
/// - `disconnect()` closes the data channel + the PeerJS client.
///   The phone-side Exit button calls this.
export class PeerLink {
  private peer: Peer | null = null;
  private conn: DataConnection | null = null;
  private status: PeerStatus = { kind: "idle" };
  private statusListeners: Array<(status: PeerStatus) => void> = [];
  private eventListeners: PeerEventListener[] = [];
  private pendingRequests: Map<
    number,
    {
      resolve: (resp: RemoteResponse) => void;
      reject: (err: unknown) => void;
      timer: ReturnType<typeof setTimeout>;
    }
  > = new Map();
  private nextRequestId = 1;
  private connectTimer: ReturnType<typeof setTimeout> | null = null;

  /// How long to sit on "connecting" before calling it a failure.
  /// Generous: broker lookup plus ICE against a desktop on another
  /// network is slow. But not unbounded — an attempt that stalled with
  /// no error left the phone on "Connecting to …" with no way out but
  /// reloading the app, which is what "it said it was connecting, but
  /// never was able to reconnect" looks like from the outside.
  private static readonly CONNECT_TIMEOUT_MS = 20_000;

  connect(desktopPeerId: string, brokerHost?: string): void {
    // Synchronous teardown, not `disconnect()`. That one is async, and
    // when it ran while still connected it awaited a `goodbye` — so the
    // rest of it (`peer.destroy()`, nulling the fields, status to idle)
    // resumed *after* this method had already built the replacement
    // peer, and destroyed it. Reconnecting then hung forever.
    this.teardown();
    this.setStatus({ kind: "connecting", desktopPeerId });
    this.connectTimer = setTimeout(() => {
      if (this.status.kind !== "connecting") return;
      this.teardown();
      this.setStatus({
        kind: "error",
        message:
          "Could not reach the desktop. Check Freally File Manager is running on it, then try again.",
      });
    }, PeerLink.CONNECT_TIMEOUT_MS);
    // STUN only, never a relay (the owner's choice, 2026-12-05: "Direct only,
    // no relay"; Microsoft's US 9,265,079): the broker only introduces the
    // phone and the PC, and their traffic runs directly between them.
    const config = { iceServers: [{ urls: "stun:stun.l.google.com:19302" }] };
    const opts = brokerHost
      ? { host: brokerHost, secure: true, path: "/", config }
      : { config };
    const peer = new Peer(undefined as unknown as string, opts);
    this.peer = peer;
    // Each handler acts only while its peer and channel are the current
    // ones: an old peer's events, fired after a new connect(), set the new
    // attempt's status (Gemini's review, B-109).
    const current = () => this.peer === peer;

    peer.on("open", () => {
      if (!current()) return;
      const conn = peer.connect(desktopPeerId, {
        serialization: "json",
      });
      this.conn = conn;
      const live = () => this.conn === conn;
      conn.on("open", () => {
        if (!live()) return;
        this.clearConnectTimer();
        this.setStatus({ kind: "connected", desktopPeerId });
      });
      conn.on("data", (data: unknown) => {
        if (live()) this.handleIncoming(data);
      });
      conn.on("close", () => {
        if (live()) this.setStatus({ kind: "disconnected" });
      });
      conn.on("error", (err) => {
        if (live()) this.setStatus({ kind: "error", message: String(err) });
      });
    });

    peer.on("error", (err) => {
      if (!current()) return;
      const message = err && (err as { type?: string }).type === "peer-unavailable"
        ? "Desktop is not online — start Freally File Manager on your computer."
        : `${err}`;
      this.setStatus({ kind: "error", message });
    });

    // "disconnected" is the broker going, not the data channel: an open
    // channel keeps working, so the phone stays connected while the broker
    // is found again. Read as the session's end, it left a working phone on
    // "unreachable" (B-109).
    peer.on("disconnected", () => {
      if (!current()) return;
      if (this.conn?.open) {
        peer.reconnect();
        return;
      }
      this.setStatus({ kind: "disconnected" });
    });
  }

  /// Send a typed RemoteCommand and resolve with the matching
  /// RemoteResponse. The desktop replies inline by including the
  /// same `req_id` field on the response object — matched by the
  /// `pendingRequests` map below.
  async send(cmd: RemoteCommand, timeoutMs = 10_000): Promise<RemoteResponse> {
    if (!this.conn || this.status.kind !== "connected") {
      throw new Error("not connected");
    }
    const reqId = this.nextRequestId++;
    const wire = { req_id: reqId, ...cmd };
    return new Promise<RemoteResponse>((resolve, reject) => {
      // Cleared once answered: it ran its full ten seconds after every
      // answer (B-109).
      const timer = setTimeout(() => {
        if (this.pendingRequests.delete(reqId)) reject(new Error("timeout"));
      }, timeoutMs);
      this.pendingRequests.set(reqId, { resolve, reject, timer });
      try {
        this.conn!.send(wire);
      } catch (e) {
        clearTimeout(timer);
        this.pendingRequests.delete(reqId);
        reject(e);
      }
    });
  }

  onEvent(listener: PeerEventListener): () => void {
    this.eventListeners.push(listener);
    return () => {
      this.eventListeners = this.eventListeners.filter((l) => l !== listener);
    };
  }

  onStatus(listener: (status: PeerStatus) => void): () => void {
    this.statusListeners.push(listener);
    listener(this.status);
    return () => {
      this.statusListeners = this.statusListeners.filter((l) => l !== listener);
    };
  }

  getStatus(): PeerStatus {
    return this.status;
  }

  /// Phone-side Exit. Sends a `Goodbye`, then closes both the data
  /// channel and the PeerJS client so the next session has to
  /// rehandshake from scratch.
  async disconnect(): Promise<void> {
    if (this.conn && this.status.kind === "connected") {
      try {
        await this.send({ kind: "goodbye" }, 1000);
      } catch {
        // best-effort
      }
    }
    this.teardown();
    this.setStatus({ kind: "idle" });
  }

  /// Release the client without the courtesy `goodbye`. Synchronous on
  /// purpose — see `connect()`.
  private teardown(): void {
    this.clearConnectTimer();
    // Let go first, so what closing them fires is an old peer's (B-109).
    const { conn, peer } = this;
    this.conn = null;
    this.peer = null;
    conn?.close();
    peer?.destroy();
    this.pendingRequests.forEach((p) => {
      clearTimeout(p.timer);
      p.reject(new Error("disconnected"));
    });
    this.pendingRequests.clear();
  }

  private clearConnectTimer(): void {
    if (this.connectTimer != null) {
      clearTimeout(this.connectTimer);
      this.connectTimer = null;
    }
  }

  private setStatus(status: PeerStatus): void {
    this.status = status;
    this.statusListeners.forEach((l) => l(status));
  }

  private handleIncoming(data: unknown): void {
    if (!data || typeof data !== "object") return;
    const obj = data as Record<string, unknown>;
    const reqId = typeof obj.req_id === "number" ? obj.req_id : undefined;
    const resp = obj as RemoteResponse;
    if (reqId !== undefined && this.pendingRequests.has(reqId)) {
      const handler = this.pendingRequests.get(reqId)!;
      this.pendingRequests.delete(reqId);
      clearTimeout(handler.timer);
      handler.resolve(resp);
    } else {
      // Streaming event (no matching request) — fire onEvent.
      this.eventListeners.forEach((l) => l(resp));
    }
  }
}
