<!--
  Phase 37 — Settings → Mobile.
  Pair toggle + PeerJS broker URL + persistent peer-id + "Start
  pairing" button that mints a QR carrying `cthat-pair://<peer-id>?sas=…`
  for the phone PWA to scan. The PWA then connects to the desktop's
  PeerJS peer-id, derives the matching SAS emojis, the user confirms
  the four glyphs match, and the PWA commits the pairing back to the
  desktop via `mobile_pair_commit`.

  The data channel itself runs over WebRTC's DTLS — confidentiality
  + integrity are at the transport layer; no axum / TLS bind on the
  desktop. The Tauri webview hosts the PeerJS client, in
  `lib/mobile-transport.ts` — this comment described that arrangement
  long before anything implemented it, so the peer-id in the QR was
  registered with nobody and no phone could complete a pairing.
-->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy, onMount } from "svelte";

  import { pushToast } from "../stores";
  import { t } from "../i18n";
  import type { SettingsDto } from "../types";
  import {
    ensureMobileTransport,
    activeMobileTransport,
    stopMobileTransport,
    type TransportState,
  } from "../mobile-transport";

  type MobilePairStatus = {
    serverActive: boolean;
    desktopPeerId: string;
    qrUrl: string | null;
    qrPngBase64: string | null;
  };

  /** Persist through the parent's `pushSettings`.
   *
   *  Every other pane in the modal wires `onchange={pushSettings}` on each
   *  control — 72 of them. This pane wired none, and there is no
   *  save-on-close, so the two toggles and the broker address were edited
   *  in memory and never written. That also meant the broker never reached
   *  the backend, so nothing could validate it. */
  let {
    settings = $bindable(),
    save,
    commit,
  }: {
    settings: SettingsDto | null;
    /** A control changed: staged in Settings' draft, saved by Apply / OK. */
    save: () => void;
    /** Pairing starts: the Mobile settings it needs are saved first (an
     *  action in Settings acts at once, saving only what it needs). */
    commit?: () => Promise<void>;
  } = $props();

  /** Reason the stored broker address is unusable, or `null`. Local: the
   *  list cannot produce a bad value, so the only way to see this is a
   *  hand-edited settings file, and there is nothing to block navigation
   *  over — the user cannot type a correction here anyway. */
  let brokerError = $state<string | null>(null);

  /** The two public PeerJS brokers, blank meaning the first. Anything else
   *  found in the settings file is carried as a third option so the
   *  control never shows a broker other than the one in use. */
  let brokerChoice = $state("");
  let legacyBroker = $state<string | null>(null);

  /** Blank and `0.peerjs.com` name the same broker, so a settings file
   *  holding the explicit form still selects the default entry. */
  function normaliseBroker(value: string): string {
    return value === "0.peerjs.com" ? "" : value;
  }

  async function applyBrokerChoice() {
    if (!settings?.mobile) return;
    settings.mobile.peerjsBroker = brokerChoice;
    await checkBroker();
    if (!brokerError) save();
  }

  /** The install QR — the one `pair-no-device-warning` tells the reader to
   *  scan. It is a different code from the pairing QR below: this one
   *  carries the URL for getting the mobile app onto the phone, and the
   *  pairing QR carries `cthat-pair://<peer-id>?sas=…` and only exists
   *  once the pair-server is running. The warning promised this one and
   *  the pane never rendered it, so there was no QR to scan at the point
   *  the instructions said to scan one. */
  type MobileOnboardingDto = { url: string; qrPngBase64: string };

  let status = $state<MobilePairStatus | null>(null);
  let installQr = $state<MobileOnboardingDto | null>(null);
  let busy = $state(false);
  let pollHandle: ReturnType<typeof setInterval> | null = null;
  /** Set when the panel goes: a status, a clock or a subscription that
   *  arrives after an await from then on is not started, where a poll
   *  started after `onDestroy` ran every 2 s for good (Gemini's review,
   *  B-105). */
  let gone = false;

  /** Live state of the broker connection this desktop holds open. */
  let unsubscribeTransport: (() => void) | null = null;
  let transportState = $state<TransportState>({ kind: "idle" });

  /** How long the pair-server has been registered with nobody dialling
   *  it. There is no way to ask a phone whether the app is installed —
   *  the desktop has no channel to it until pairing succeeds — so the
   *  honest signal is this silence. Past the threshold the panel puts
   *  the install step back on screen rather than leaving the user
   *  watching a QR that nothing is going to scan. */
  let waitingSeconds = $state(0);
  let waitTimer: ReturnType<typeof setInterval> | null = null;
  const WAIT_BEFORE_SUGGESTING_INSTALL = 40;

  function beginWaitClock() {
    if (gone) return;
    waitingSeconds = 0;
    if (waitTimer != null) clearInterval(waitTimer);
    waitTimer = setInterval(() => (waitingSeconds += 1), 1000);
  }

  function stopWaitClock() {
    if (waitTimer != null) {
      clearInterval(waitTimer);
      waitTimer = null;
    }
    waitingSeconds = 0;
  }

  onMount(() => {
    void refreshStatus();
    void loadInstallQr();
    const stored = normaliseBroker(settings?.mobile?.peerjsBroker ?? "");
    brokerChoice = stored;
    if (stored !== "" && stored !== "1.peerjs.com") legacyBroker = stored;
    // A value already on disk can be invalid — it predates this check,
    // or arrived through a settings import — so validate what is there
    // rather than assuming the stored value is good.
    void checkBroker();
  });

  /** Ask the backend whether the stored broker address is usable.
   *
   *  Runs once at mount. Nothing in this pane can change the value, so the
   *  only way it is wrong is a hand-edited settings file — worth saying so
   *  rather than letting pairing fail with no explanation. */
  async function checkBroker() {
    const value = settings?.mobile?.peerjsBroker ?? "";
    try {
      await invoke("mobile_validate_broker", { value });
      brokerError = null;
    } catch (e) {
      brokerError = e instanceof Error ? e.message : String(e);
    }
  }

  async function loadInstallQr() {
    try {
      installQr = (await invoke("mobile_onboarding_qr")) as MobileOnboardingDto;
    } catch (e) {
      // Non-fatal: the rest of the pane still pairs a phone that already
      // has the app.
      console.error("mobile_onboarding_qr", e);
    }
  }

  onDestroy(() => {
    gone = true;
    stopPolling();
    stopWaitClock();
    // Drop this pane's subscription, but leave the registration up. It
    // belongs to the app: this component unmounts on every Settings tab
    // switch, and tearing the peer down here is what dropped a paired
    // phone the moment the user looked at another tab.
    unsubscribeTransport?.();
    unsubscribeTransport = null;
  });

  async function refreshStatus() {
    try {
      status = (await invoke("mobile_pair_status")) as MobilePairStatus;
      if (status.serverActive) {
        ensurePolling();
      } else {
        stopPolling();
      }
    } catch (e) {
      console.error("mobile_pair_status", e);
    }
  }

  function ensurePolling() {
    if (gone || pollHandle != null) return;
    pollHandle = setInterval(() => {
      void refreshStatus();
    }, 2000);
  }

  function stopPolling() {
    if (pollHandle != null) {
      clearInterval(pollHandle);
      pollHandle = null;
    }
  }

  async function startPairing() {
    if (busy) return;
    busy = true;
    try {
      // The desktop now mints its own X25519 keypair server-side
      // inside `mobile_pair_start` (Phase 38 follow-up). The IPC
      // takes no arguments; the public key is included in the
      // pairing-token URL the phone scans.
      await commit?.();
      status = (await invoke("mobile_pair_start")) as MobilePairStatus;
      if (gone) return;
      ensurePolling();
      // Minting the token is only half of it — without this the peer-id
      // in the QR is registered with nothing, and the phone dials a
      // number that does not ring.
      unsubscribeTransport?.();
      unsubscribeTransport = ensureMobileTransport({
        peerId: status.desktopPeerId,
        brokerHost: settings?.mobile?.peerjsBroker ?? "",
        onState: (s) => {
          transportState = s;
          if (s.kind === "waiting") beginWaitClock();
          else stopWaitClock();
        },
      });
    } catch (e) {
      pushToast("error", `${e}`);
    } finally {
      busy = false;
    }
  }

  async function confirmSasMatch() {
    if (busy || !activeMobileTransport()) return;
    busy = true;
    try {
      const label =
        transportState.kind === "phone-connected" ? transportState.deviceLabel : "";
      await activeMobileTransport()?.confirmPairing();
      pushToast("success", t("pair-toast-success", { device: label }));
      // Close the pairing *window* — the token stops being redeemable —
      // but keep the channel. The phone has just moved to its dashboard
      // over this very connection; dropping it here handed the user a
      // successful pairing and an immediately dead link.
      await closePairingWindow();
      await refreshStatus();
    } catch (e) {
      pushToast("error", t("pair-toast-failed", { reason: `${e}` }));
    } finally {
      busy = false;
    }
  }

  /** Retire the pairing token without touching the connection. */
  async function closePairingWindow() {
    await invoke("mobile_pair_stop");
    status = null;
    stopPolling();
    stopWaitClock();
  }

  /** The explicit "Stop pairing" button: token *and* channel. */
  async function stopPairing() {
    if (busy) return;
    busy = true;
    try {
      await closePairingWindow();
      stopMobileTransport();
      await refreshStatus();
    } catch (e) {
      pushToast("error", `${e}`);
    } finally {
      busy = false;
    }
  }

  async function revokePairing(pubkeyHex: string) {
    if (busy) return;
    busy = true;
    try {
      await invoke("mobile_revoke", { pubkeyHex });
      if (settings && settings.mobile) {
        settings = {
          ...settings,
          mobile: {
            ...settings.mobile,
            pairings: settings.mobile.pairings.filter(
              (p) => p.phonePublicKeyHex !== pubkeyHex,
            ),
          },
        };
      }
    } catch (e) {
      pushToast("error", `${e}`);
    } finally {
      busy = false;
    }
  }

  async function sendTestPush(pubkeyHex: string) {
    if (busy) return;
    busy = true;
    try {
      const message = (await invoke("mobile_send_test_push", { pubkeyHex })) as string;
      pushToast("success", t("push-toast-sent", { device: message }));
    } catch (e) {
      pushToast(
        "error",
        t("push-toast-failed", {
          device: pubkeyHex.slice(0, 8),
          reason: `${e}`,
        }),
      );
    } finally {
      busy = false;
    }
  }
</script>

<div class="mobile-panel">
  <h4 class="subheading">{t("settings-mobile-heading")}</h4>
  <p class="hint">{t("settings-mobile-hint")}</p>

  {#if settings && settings.mobile}
    <label class="row check">
      <input
        type="checkbox"
                    class="hw-switch"
                    role="switch"
        bind:checked={settings.mobile.pairEnabled}
        onchange={save}
      />
      <span class="label">{t("settings-mobile-pair-toggle")}</span>
    </label>

    <label class="row check">
      <input
        type="checkbox"
                    class="hw-switch"
                    role="switch"
        bind:checked={settings.mobile.autoConnect}
        onchange={save}
      />
      <span class="label">{t("pair-always-connect")}</span>
    </label>

    {#if settings.mobile.autoConnect && settings.mobile.pairings.length === 0}
      <p class="hint warn">{t("pair-no-device-warning")}</p>
    {/if}

    <!-- Gated on `pairEnabled`, not on the warning above: with only
         "Allow new pairings" ticked the warning does not show, but the
         phone still needs the app, so the QR still has to be here.

         Hidden once the pair-server is up. From that point the pairing
         QR renders below, and two unlabelled 200px codes on one screen
         is worse than none — this is the "get the app" step, that one is
         the "connect this phone" step, and they are not interchangeable. -->
    {#if settings.mobile.pairEnabled && settings.mobile.pairings.length === 0 && !status?.serverActive}
      {#if installQr}
        <img
          src={`data:image/png;base64,${installQr.qrPngBase64}`}
          alt="QR code linking to the mobile companion install page"
          class="qr"
        />
        <p class="addr">{installQr.url}</p>
      {:else}
        <p class="hint">{t("pair-onboarding-loading-qr")}</p>
      {/if}
    {/if}

    <p class="addr">
      {t("pair-desktop-peer-id")} {settings.mobile.desktopPeerId || "(minted on first pair)"}
    </p>

    <!-- A two-item list, because there are exactly two public brokers.
         `*.peerjs.com` is a wildcard DNS record, so every `<n>.peerjs.com`
         resolves — but probing 0–100 in Aug 2026, only 0 and 1 answer with
         a PeerJS Server; the rest accept no connection. A free text box or
         a numeric stepper would therefore offer a huge space of addresses
         that look valid, pass the CSP check, resolve, and reach nothing.

         Typing is not possible, so an unusable value cannot be entered
         rather than merely being caught afterwards. Self-hosting still
         works by setting `peerjs_broker` in the settings file, where
         `update_settings` validates it like any other write. -->
    <label class="row">
      <span class="label">{t("pair-broker-url")}</span>
      <select bind:value={brokerChoice} onchange={applyBrokerChoice}>
        <!-- Blank is the stored default and means 0.peerjs.com. -->
        <option value="">0.peerjs.com</option>
        <option value="1.peerjs.com">1.peerjs.com</option>
        {#if legacyBroker}
          <!-- Something hand-edited into the settings file. Offered so the
               control shows what is actually stored instead of silently
               displaying a broker that is not in use; the advisory below
               says why it will not work. -->
          <option value={legacyBroker}>{legacyBroker}</option>
        {/if}
      </select>
    </label>
    {#if brokerError}
      <!-- Only reachable from a hand-edited settings file: advisory rather
           than blocking, because there is no field here to correct it in. -->
      <p class="hint error" id="broker-error" role="alert">{brokerError}</p>
    {/if}
  {/if}

  <div class="actions">
    {#if status?.serverActive}
      <button
        type="button"
        class="secondary"
        onclick={stopPairing}
        disabled={busy}
      >
        {t("settings-mobile-pair-button")} (stop)
      </button>
    {:else}
      <button
        type="button"
        class="primary"
        onclick={startPairing}
        disabled={busy || !settings?.mobile?.pairEnabled}
      >
        {t("settings-mobile-pair-button")}
      </button>
    {/if}
  </div>

  {#if status?.serverActive}
    <div class="pair-active">
      {#if transportState.kind === "phone-connected"}
        <!-- A phone is on the channel. Compare these four glyphs with the
             phone's screen: matching them is what proves neither side is
             talking to something that substituted its own key. -->
        <p class="hint">{t("pair-sas-prompt")}</p>
        <p class="sas">{transportState.sasEmoji}</p>
        <p class="addr">{transportState.deviceLabel}</p>
        <div class="actions">
          <button type="button" class="primary" onclick={confirmSasMatch} disabled={busy}>
            {t("pair-sas-confirm")}
          </button>
          <button type="button" class="secondary" onclick={stopPairing} disabled={busy}>
            {t("pair-sas-reject")}
          </button>
        </div>
      {:else if transportState.kind === "phone-dialling"}
        <!-- The channel is open but the phone has not identified itself
             yet. Getting from here to the glyphs is a couple of seconds of
             ICE plus one round trip; saying so beats leaving the QR up as
             if nothing had happened. -->
        <p class="hint">{t("settings-mobile-pair-connecting")}</p>
      {:else if transportState.kind === "error"}
        <p class="hint error">{transportState.message}</p>
      {:else}
        <p class="hint">{t("settings-mobile-pair-active")}</p>
        {#if status.qrPngBase64}
          <img
            src={`data:image/png;base64,${status.qrPngBase64}`}
            alt="QR pairing code"
            class="qr"
          />
        {/if}
        {#if status.qrUrl}
          <p class="addr">{status.qrUrl}</p>
        {/if}

        {#if waitingSeconds >= WAIT_BEFORE_SUGGESTING_INSTALL}
          <!-- The desktop is registered with the broker and nothing has
               dialled it. It cannot ask the phone whether the app is
               installed — there is no channel until pairing succeeds — so
               this is inference from silence, and it is worded as the most
               likely cause rather than a verdict. A missing app is the
               common one; a strict NAT with no TURN server, or the URL
               pasted into the wrong field, look identical from here. -->
          <div class="reoffer">
            <p class="hint warn">{t("pair-onboarding-title")}</p>
            {#if installQr}
              <img
                src={`data:image/png;base64,${installQr.qrPngBase64}`}
                alt="QR code linking to the mobile companion install page"
                class="qr"
              />
              <p class="addr">{installQr.url}</p>
            {/if}
          </div>
        {/if}
      {/if}
    </div>
  {/if}

  <h4 class="subheading">{t("pair-devices-heading")}</h4>
  {#if !settings || !settings.mobile || settings.mobile.pairings.length === 0}
    <p class="hint">{t("settings-mobile-no-pairings")}</p>
  {:else}
    <ul class="pairings">
      {#each settings.mobile.pairings as entry (entry.phonePublicKeyHex)}
        <li>
          <span class="label">{entry.label}</span>
          <span class="fp">{entry.phonePublicKeyHex.slice(0, 12)}…</span>
          <button
            type="button"
            class="secondary"
            onclick={() => sendTestPush(entry.phonePublicKeyHex)}
            disabled={busy || !entry.pushTarget}
          >
            Test push
          </button>
          <button
            type="button"
            class="secondary destructive"
            onclick={() => revokePairing(entry.phonePublicKeyHex)}
            disabled={busy}
          >
            {t("settings-mobile-revoke-button")}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .mobile-panel {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .qr {
    width: 200px;
    height: 200px;
    margin-top: 0.5rem;
    image-rendering: pixelated;
    border: 1px solid var(--color-border, #888);
  }
  .sas {
    font-size: 2.2rem;
    letter-spacing: 0.35rem;
    text-align: center;
    margin: 0.6rem 0;
  }
  .reoffer {
    margin-top: 0.9rem;
    padding-top: 0.75rem;
    border-top: 1px dashed var(--color-border, #888);
  }
  .pair-active {
    border: 1px dashed var(--color-border, #888);
    padding: 0.75rem;
    border-radius: 6px;
  }
  .pairings {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }
  .pairings li {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.25rem 0.5rem;
    border-bottom: 1px solid var(--color-border, #444);
  }
  .pairings .fp {
    font-family: var(--font-mono, monospace);
    font-size: 0.85em;
    opacity: 0.7;
    flex: 1;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
  .addr {
    font-family: var(--font-mono, monospace);
    font-size: 0.85em;
    opacity: 0.7;
    margin: 0.25rem 0;
    /* The pairing URL is one unbroken ~140-character token — no spaces
       for the browser to break at — so without this it runs straight out
       of the panel and puts a horizontal scrollbar on the whole Settings
       modal. `anywhere` lets it break mid-token; `max-width` stops it
       widening the flex row it sits in. */
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .hint.warn {
    background: rgba(255, 165, 0, 0.12);
    border-left: 3px solid orange;
    padding: 0.5rem 0.75rem;
    margin: 0.5rem 0;
    border-radius: 0 4px 4px 0;
  }
  /* Same shape as the warning above it, in the error colour — this one
     is blocking rather than advisory. */
  .hint.error {
    background: rgba(229, 72, 77, 0.12);
    border-left: 3px solid #e5484d;
    padding: 0.5rem 0.75rem;
    margin: 0.25rem 0 0.5rem;
    border-radius: 0 4px 4px 0;
    opacity: 1;
  }
</style>
