<!--
  ⛔⛔ THE FREALLY EULA FORM (the owner, 2026-11-17: every app's EULA form looks like Freally File
  Manager's). It mirrors the React layer's `EulaForm`: the same props, the same markup.
  ⛔ Synced, never edited (`check-eula-kit.mjs`).

  `review` reads the agreement again (from About): no hint, one Close, nothing to accept.
  Otherwise I Agree is pressed only once the reader has reached the end. What stays the app's:
  where the text comes from, what Agree and Decline do, its words in its own locales, and its
  focus trap (`panel` is bindable and `onkeydown` is handed to the panel for it).
-->
<script lang="ts" module>
  let made = 0;
</script>

<script lang="ts">
  import type { EulaWords } from '../core/eula.js';
  import EulaText from './EulaText.svelte';

  let {
    words,
    text,
    onAgree,
    onDecline,
    busy = false,
    error = null,
    review = false,
    onClose,
    panel = $bindable(null),
    onkeydown,
  }: {
    words: EulaWords;
    text: string;
    onAgree?: (() => void) | undefined;
    onDecline?: (() => void) | undefined;
    busy?: boolean;
    error?: string | null;
    review?: boolean;
    onClose?: (() => void) | undefined;
    panel?: HTMLDivElement | null;
    onkeydown?: ((event: KeyboardEvent) => void) | undefined;
  } = $props();

  made += 1;
  const titleId = `eula-title-${made}`;
  let read = $state(false);

  function agree() {
    if (read && !busy) onAgree?.();
  }
</script>

<div class="eula-gate" data-testid="eula-gate">
  <div
    bind:this={panel}
    class="eula-panel"
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    tabindex="-1"
    {onkeydown}
    data-testid="eula"
  >
    <div class="eula-head">
      <h1 id={titleId} class="eula-title">{words.title}</h1>
      {#if words.version}
        <span class="eula-version" data-testid="eula-version">{words.version}</span>
      {/if}
    </div>
    {#if !review && words.intro}
      <p class="eula-intro">{words.intro}</p>
    {/if}
    <EulaText {text} label={words.title} onEnd={() => (read = true)} />
    {#if error}
      <p class="eula-error" role="alert" data-testid="eula-error">{error}</p>
    {/if}
    <div class="eula-foot">
      {#if !review}
        <span class="eula-hint" aria-live="polite" data-testid="eula-hint"
          >{read ? words.thanks : words.scrollHint}</span
        >
      {/if}
      <div class="eula-actions">
        {#if review}
          <button
            type="button"
            class="eula-button"
            data-kind="primary"
            onclick={onClose}
            data-testid="eula-close">{words.close}</button
          >
        {:else}
          <button
            type="button"
            class="eula-button"
            data-kind="secondary"
            onclick={onDecline}
            data-testid="eula-decline">{words.decline}</button
          >
          <button
            type="button"
            class="eula-button"
            data-kind="primary"
            disabled={!read || busy}
            onclick={agree}
            data-testid="eula-agree">{words.agree}</button
          >
        {/if}
      </div>
    </div>
  </div>
</div>
