<!--
  ⛔⛔ A NOTICE IN THE EULA FORM'S FRAME: a title, a line, and one button (an app that leaves
  itself inert on Decline says so here, and offers the agreement again). It mirrors the React
  layer's `EulaNotice`. ⛔ Synced, never edited (`check-eula-kit.mjs`).
-->
<script lang="ts" module>
  let made = 0;
</script>

<script lang="ts">
  let {
    title,
    body,
    action,
    onAction,
    panel = $bindable(null),
    onkeydown,
  }: {
    title: string;
    body: string;
    action: string;
    onAction?: (() => void) | undefined;
    panel?: HTMLDivElement | null;
    onkeydown?: ((event: KeyboardEvent) => void) | undefined;
  } = $props();

  made += 1;
  const titleId = `eula-notice-${made}`;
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
    data-testid="eula-notice"
  >
    <div class="eula-head">
      <h1 id={titleId} class="eula-title">{title}</h1>
    </div>
    <p class="eula-body">{body}</p>
    <div class="eula-foot">
      <div class="eula-actions">
        <button
          type="button"
          class="eula-button"
          data-kind="primary"
          onclick={onAction}
          data-testid="eula-notice-action">{action}</button
        >
      </div>
    </div>
  </div>
</div>
