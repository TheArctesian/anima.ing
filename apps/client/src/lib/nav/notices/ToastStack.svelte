<script lang="ts">
  import { press } from '$lib/motion/roles/press';
  import InstalledLine from '$lib/desktop/daemon/installed/InstalledLine.svelte';
  import UpdateNotices from '$lib/updates/UpdateNotices.svelte';
  import NetworkNotice from './NetworkNotice.svelte';
  import { stack } from './stack';

  const { now }: { now: Date } = $props();
  let hidden = $state(0);
  let expanded = $state(false);
  const id = $props.id();

  function observe(node: HTMLElement) {
    const limit = node.querySelector<HTMLElement>('.limit');
    const cards = node.querySelector<HTMLElement>('.cards');
    if (!limit || !cards) return;
    return stack(cards, limit, (count) => {
      hidden = count;
      if (!count) expanded = false;
    });
  }
</script>

<!-- Stable priority keeps connectivity closest to the bottom, even as update offers arrive. -->
<div class="toasts" {@attach observe}>
  <div class="limit" aria-hidden="true"></div>
  {#if hidden > 0}
    <button
      type="button"
      aria-expanded={expanded}
      aria-controls={id}
      onclick={() => (expanded = !expanded)}
      {@attach press()}
    >
      {expanded ? 'Show fewer' : `Show ${String(hidden)} more`}
    </button>
  {/if}
  <div class="window" class:expanded {id}>
    <div class="cards">
      <UpdateNotices />
      <InstalledLine />
      <NetworkNotice {now} />
    </div>
  </div>
</div>

<style>
  .toasts {
    --gutter: var(--space-6);
    position: fixed;
    z-index: var(--layer-toast);
    inset-inline-start: calc(var(--nav-inline-size) + var(--gutter));
    inset-block-end: var(--gutter);
    inline-size: min(calc(var(--space-16) * 6), calc(100vw - var(--nav-inline-size) - var(--gutter) * 2));
    pointer-events: none;
    --room: 45dvh;
  }

  button {
    position: relative;
    z-index: var(--layer-sticky);
    pointer-events: auto;
    min-block-size: var(--space-8);
    margin-block-end: var(--space-2);
    padding-inline: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
  }

  button:hover { background: var(--surface-hover); }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  .window {
    display: flex;
    flex-direction: column;
    max-block-size: var(--room);
    overflow: visible;
    overscroll-behavior: contain;
    padding: var(--space-3);
    margin: calc(-1 * var(--space-3));
  }

  .window.expanded, .window:has(:global([data-scroll])) {
    overflow-y: auto;
    pointer-events: auto;
  }

  .window.expanded {
    max-block-size: calc(var(--visual-block-size, 100dvh) - var(--phone-bar-block-size, 0px) - var(--space-16) * 2);
  }

  .window:not(.expanded) :global([data-folded]) {
    position: absolute;
    inset-inline: 0;
    inset-block-end: 0;
    visibility: hidden;
  }

  .limit {
    position: absolute;
    inset-block-end: 0;
    block-size: var(--room);
  }

  .cards {
    position: relative;
    flex: none;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }

  .cards > :global([role='status']:not(:has(.toast))) {
    position: absolute;
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    button { min-block-size: var(--target-min-touch); }
  }

  @media (max-width: 767.98px) {
    .toasts {
      --gutter: var(--space-4);
      inset-inline: calc(var(--safe-inline-start) + var(--gutter)) calc(var(--safe-inline-end) + var(--gutter));
      inline-size: auto;
      inset-block-end: calc(var(--phone-bar-block-size) + var(--gutter));
      --room: calc((var(--visual-block-size, 100dvh) - var(--phone-bar-block-size)) * 0.45);
    }
  }
</style>
