<!--
  First-run EULA acceptance gate. Rendered by App instead of the main
  UI until the current EULA version is accepted. The user must scroll
  to the end before "I Agree" enables; "Decline & Quit" exits the app.
  Acceptance is persisted, so the gate appears once (and again only
  when the embedded EULA version changes).

  The form is the fleet's (`Freally Bugs/eula-kit`, synced into
  `src/eula-kit/`, never edited here): the same form in every Freally
  app, its I Agree in Freally green (owner, 2026-11-17: "ensure that my
  EULA form for this app has the same green buttons as the "Freally Bugs"
  kit does"). What stays File Manager's: the agreement text (embedded at
  build time), its words in each locale, what Agree and Decline do, and
  the focus kept inside the form.
-->
<script lang="ts">
  import { modalIn, modalOut } from "../fx/transitions";
  import { onMount } from "svelte";
  import { EulaForm } from "../../eula-kit/svelte/index.js";
  import { t } from "../i18n";
  import { eulaAccept, eulaDeclineQuit } from "../ipc";
  import type { EulaStatus } from "../types";

  type Props = {
    status: EulaStatus;
    onAccepted: () => void;
  };

  let { status, onAccepted }: Props = $props();

  let busy = $state(false);
  let error = $state<string | null>(null);
  let panel = $state<HTMLDivElement | null>(null);

  const words = $derived({
    title: t("eula-title"),
    version: status.version ? t("eula-version", { version: status.version }) : undefined,
    intro: t("eula-intro"),
    scrollHint: t("eula-scroll-hint"),
    thanks: t("eula-thanks"),
    agree: t("eula-agree"),
    decline: t("eula-decline"),
  });

  onMount(() => {
    panel?.focus();
  });

  async function agree() {
    if (busy) return;
    busy = true;
    error = null;
    try {
      await eulaAccept();
      onAccepted();
    } catch (e) {
      busy = false;
      error = t("eula-error", { error: String(e) });
    }
  }

  function decline() {
    void eulaDeclineQuit();
  }

  // The first-run form has no Escape and no close: focus stays inside it.
  function trapFocus(event: KeyboardEvent) {
    if (event.key !== "Tab" || !panel) return;
    const stops = [...panel.querySelectorAll<HTMLElement>("button, [tabindex='0']")].filter(
      (el) => !el.hasAttribute("disabled"),
    );
    const first = stops[0];
    const last = stops[stops.length - 1];
    if (!first || !last) return;
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<div class="eula-host" in:modalIn out:modalOut>
  <EulaForm
    {words}
    text={status.text}
    onAgree={agree}
    onDecline={decline}
    {busy}
    {error}
    bind:panel
    onkeydown={trapFocus}
  />
</div>

<style>
  .eula-host {
    position: fixed;
    inset: 0;
    z-index: 200;
  }
</style>
