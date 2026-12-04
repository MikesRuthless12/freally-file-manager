<!--
  Freally File Manager mobile companion — root component.

  States:
  - "unpaired" — show pair-from-QR screen.
  - "connecting" — PeerJS handshake in flight.
  - "unreachable" — desktop offline; offer Retry.
  - "connected" — Dashboard (stats + jobs + history + exit).
-->
<script lang="ts">
  import { onDestroy, onMount } from "svelte";

  import Dashboard from "./views/Dashboard.svelte";
  import Pairing from "./views/Pairing.svelte";
  import Unreachable from "./views/Unreachable.svelte";
  import { getOrMintPhoneIdentity } from "./identity";
  import { PeerLink, type PeerStatus } from "./peer";
  import { takePairFragment } from "./pair-link";

  type StoredPair = {
    desktopPeerId: string;
    deviceLabel: string;
    phonePubkeyHex: string;
    pairedAt: number;
  };

  const STORAGE_KEY = "freally.pair.v1";

  // On every start, paired or not: the token never stays in the address.
  const scannedPairUrl = takePairFragment() ?? "";

  let link = new PeerLink();
  let status = $state<PeerStatus>({ kind: "idle" });
  let pair = $state<StoredPair | null>(loadStoredPair());
  /// Set when the desktop emits a `server_shutting_down` event
  /// just before exiting. Surfaces the explicit "Desktop exited
  /// — reconnect when Freally File Manager is running again" message instead
  /// of the generic disconnect copy.
  let shutdownReason = $state<string | null>(null);

  $effect(() => {
    const off = link.onStatus((s) => {
      status = s;
    });
    return () => {
      off();
    };
  });

  $effect(() => {
    const off = link.onEvent((evt) => {
      if (evt.kind === "server_shutting_down") {
        shutdownReason = evt.reason || "Desktop is exiting.";
      }
    });
    return () => {
      off();
    };
  });

  onMount(() => {
    if (pair) {
      link.connect(pair.desktopPeerId);
    }
  });

  onDestroy(() => {
    void link.disconnect();
  });

  function loadStoredPair(): StoredPair | null {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return null;
      return JSON.parse(raw) as StoredPair;
    } catch {
      return null;
    }
  }

  function persistPair(value: StoredPair | null): void {
    if (value === null) {
      localStorage.removeItem(STORAGE_KEY);
    } else {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(value));
    }
  }

  /** Connect and introduce ourselves while the user is still on the
   *  pairing screen, before anything is committed.
   *
   *  The two sides are supposed to show the same four glyphs at the same
   *  time so the user can compare them. The desktop cannot compute its
   *  half until it has this phone's public key, which arrives with
   *  `hello` — and `hello` used to be sent by the Dashboard, which the
   *  phone only reaches *after* tapping Match. So the desktop stayed
   *  blank, while this screen said "only tap Match when the four glyphs
   *  are identical on both screens". Each side waited for the other and
   *  pairing could not be completed at all.
   *
   *  Connecting here is safe: `hello` announces a key, it does not
   *  enrol it. The desktop still refuses every privileged command until
   *  a pairing exists, and only writes one when the user confirms the
   *  match there. */
  async function handleVerifyReady(peerId: string, deviceLabel: string) {
    link.connect(peerId);
    try {
      await waitForConnection();
      await link.send({
        kind: "hello",
        phone_pubkey_hex: getOrMintPhoneIdentity(),
        device_label: deviceLabel,
      });
    } catch (e) {
      // Non-fatal: the desktop simply will not show its glyphs, and its
      // own timeout explains what to do about it.
      console.error("early hello", e);
    }
  }

  /** Resolve once the data channel is open, or give up. Without this the
   *  `hello` races the connection and is dropped. */
  function waitForConnection(timeoutMs = 15_000): Promise<void> {
    return new Promise((resolve, reject) => {
      if (link.getStatus().kind === "connected") return resolve();
      // Settled once, its timer cleared: it ran its full fifteen seconds
      // after every connection (Gemini's review, B-109).
      let stop: (() => void) | undefined;
      const settle = (err?: Error) => {
        clearTimeout(timer);
        stop?.();
        if (err) reject(err);
        else resolve();
      };
      const timer = setTimeout(() => settle(new Error("timed out waiting for the desktop")), timeoutMs);
      stop = link.onStatus((s) => {
        if (s.kind === "connected") settle();
        else if (s.kind === "error") settle(new Error(s.message));
      });
    });
  }

  /** Cancel on the pairing screen hangs up: the connection its Continue
   *  opened stayed open (Gemini's review, S-24). */
  function handlePairingCancelled() {
    void link.disconnect();
  }

  function handlePaired(stored: StoredPair) {
    pair = stored;
    persistPair(stored);
    // Already connected by `handleVerifyReady`; only reconnect if that
    // did not get through.
    if (link.getStatus().kind !== "connected") {
      link.connect(stored.desktopPeerId);
    }
  }

  async function handleExit() {
    await link.disconnect();
    pair = null;
    persistPair(null);
  }

  function retryConnection() {
    shutdownReason = null;
    if (pair) {
      link.connect(pair.desktopPeerId);
    }
  }
</script>

<header class="header">
  <!-- Base-relative, not root-absolute. Vite rewrites `/icons/…` inside
       index.html but not inside a Svelte template, so the literal path
       survived into the bundle and resolved against the site root — a 404
       for the app's own logo once served from a subpath.
       `BASE_URL` is `/` for the Tauri build and the Pages subpath for the
       web build, so this is right for both. -->
  <img
    src={`${import.meta.env.BASE_URL}icons/icon-128.png`}
    alt="Freally File Manager"
    class="logo"
  />
  <span class="title">Freally File Manager</span>
  {#if pair}
    <button type="button" class="secondary exit" onclick={handleExit}>
      Exit
    </button>
  {/if}
</header>

<main>
  {#if !pair}
    <Pairing
      onPaired={handlePaired}
      onVerifyReady={handleVerifyReady}
      onCancel={handlePairingCancelled}
      initialUrl={scannedPairUrl}
    />
  {:else if status.kind === "connecting" || status.kind === "idle"}
    <p class="muted">Connecting to {pair.desktopPeerId}…</p>
  {:else if status.kind === "connected"}
    <Dashboard {link} deviceLabel={pair.deviceLabel} />
  {:else if status.kind === "error" || status.kind === "disconnected"}
    <Unreachable
      message={shutdownReason
        ? `Desktop exited (${shutdownReason}). Reconnect to your Freally File Manager desktop app to resume control.`
        : status.kind === "error"
          ? status.message
          : "Disconnected from desktop."}
      onRetry={retryConnection}
    />
  {/if}
</main>

<style>
  .header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding-bottom: 0.75rem;
    border-bottom: 1px solid var(--border);
    margin-bottom: 1rem;
  }
  .logo {
    width: 32px;
    height: 32px;
    border-radius: 6px;
  }
  .title {
    font-size: 1.1rem;
    font-weight: 600;
    flex: 1;
  }
  .exit {
    font-size: 0.85rem;
    padding: 0.4rem 0.8rem;
  }
  main {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
</style>
