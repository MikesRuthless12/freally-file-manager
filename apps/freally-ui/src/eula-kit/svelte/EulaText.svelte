<!--
  ⛔⛔ THE FREALLY EULA FORM: its Svelte layer. It mirrors the React layer (`../react/eula-react.js`)
  piece for piece: the same names, the same props, the same markup, held equal by the kit's parity
  test. ⛔ Synced, never edited (`check-eula-kit.mjs`).

  THE AGREEMENT IN ITS BOX: its Markdown drawn, keyboard-scrollable. `onEnd` is called once the
  reader reaches the end (or at once, when there is nothing to scroll).
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import { atEnd, eulaBlocks, type EulaSpan } from '../core/eula.js';

  let {
    text,
    label,
    onEnd,
  }: { text: string; label: string; onEnd?: (() => void) | undefined } = $props();

  let box: HTMLDivElement | null = $state(null);
  let told = false;
  const blocks = $derived(eulaBlocks(text));

  function check() {
    if (told || !atEnd(box)) return;
    told = true;
    onEnd?.();
  }

  onMount(() => {
    const frame = requestAnimationFrame(check);
    globalThis.addEventListener?.('resize', check);
    return () => {
      cancelAnimationFrame(frame);
      globalThis.removeEventListener?.('resize', check);
    };
  });
</script>

{#snippet spans(parts: readonly EulaSpan[])}{#each parts as part, at (at)}{#if part.kind === 'strong'}<strong
        >{part.text}</strong
      >{:else if part.kind === 'em'}<em>{part.text}</em>{:else if part.kind === 'code'}<code
        >{part.text}</code
      >{:else}{part.text}{/if}{/each}{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_tabindex -- the agreement must be keyboard-scrollable
     to its end, which is what lets I Agree be pressed. -->
<div
  bind:this={box}
  class="eula-text"
  role="region"
  aria-label={label}
  tabindex="0"
  onscroll={check}
  data-testid="eula-text"
>
  {#each blocks as block, at (at)}
    {#if block.kind === 'h1'}
      <h2>{@render spans(block.parts)}</h2>
    {:else if block.kind === 'h2'}
      <h3>{@render spans(block.parts)}</h3>
    {:else if block.kind === 'quote'}
      <p class="eula-quote">{@render spans(block.parts)}</p>
    {:else if block.kind === 'ul'}
      <ul>
        {#each block.items as parts, item (item)}
          <li>{@render spans(parts)}</li>
        {/each}
      </ul>
    {:else if block.kind === 'ol'}
      <ol start={block.start !== 1 ? block.start : undefined}>
        {#each block.items as parts, item (item)}
          <li>{@render spans(parts)}</li>
        {/each}
      </ol>
    {:else if block.kind === 'rule'}
      <hr />
    {:else}
      <p>{@render spans(block.parts)}</p>
    {/if}
  {/each}
</div>
