<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import SetupNotice from '$lib/desktop/applications/SetupNotice.svelte';
  import InstalledLine from '$lib/desktop/daemon/installed/InstalledLine.svelte';
  import UpdateNotices from '$lib/updates/UpdateNotices.svelte';
  import NoticeToast from '$lib/sessions/view/pane/NoticeToast.svelte';
  import QualityNotice from '$lib/sessions/view/remote/quality/QualityNotice.svelte';
  import NetworkNotice from './NetworkNotice.svelte';
  import { stack } from './stack';

  const { now }: { now: Date } = $props();
  let hidden = $state(0);
  let expanded = $state(false);
  const id = $props.id();
  let viewport: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (!expanded && viewport) viewport.scrollTop = 0;
  });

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
      <span><Icon name="carbon:chevron-down" size="sm" /></span>
    </button>
  {/if}
  <div class="window" class:expanded {id} bind:this={viewport}>
    <div class="cards">
      <UpdateNotices />
      <InstalledLine />
      <SetupNotice />
      <QualityNotice />
      <NoticeToast />
      <NetworkNotice {now} />
    </div>
  </div>
</div>

<style>
  .toasts {
    --gutter: var(--space-6);
    position: fixed;
    z-index: var(--layer-toast);
    inset-inline-end: calc(var(--safe-inline-end) + var(--gutter));
    inset-block-end: calc(var(--safe-block-end) + var(--gutter));
    inline-size: min(calc(var(--space-16) * 6 + var(--space-6)), calc(100vw - var(--safe-inline-start) - var(--safe-inline-end) - var(--nav-inline-size) - var(--gutter) * 2));
    pointer-events: none;
    display: flex;
    flex-direction: column;
    --room: 45dvh;
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-exit);
  }

  /* A remote display on a touch screen has its bar at the bottom; a toast never covers it. */
  @media (min-width: 768px) {
    :global(:root:has([data-touch-remote])) .toasts {
      inset-block-end: calc(var(--safe-block-end) + var(--space-12) + var(--gutter));
    }
  }

  /* Svelte makes a leaving row inert when its fade begins. */
  .toasts:has(:global(.toast:not([inert]))) {
    opacity: 1;
    transition: opacity var(--duration-base) var(--ease-enter);
  }

  .toasts:has(:global(.toast)) {
    --notice-rule: var(--border-subtle);
    pointer-events: auto;
    border-radius: var(--radius-panel);
    background: linear-gradient(var(--status-degraded-wash), transparent) var(--surface-raised);
    box-shadow: inset 0 0 0 var(--border-thin) var(--notice-rule);
  }

  .toasts:has(:global(.toast))::before {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: inherit;
    box-shadow: var(--elevation-2);
    opacity: var(--opacity-disabled);
    pointer-events: none;
  }

  button {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    inline-size: 100%;
    min-block-size: var(--space-8);
    pointer-events: auto;
    padding: 0 var(--space-4);
    border: 0;
    border-start-start-radius: inherit;
    border-start-end-radius: inherit;
    border-block-end: var(--border-thin) solid var(--notice-rule);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-sm);
  }

  button span { display: flex; }
  button[aria-expanded='true'] span { rotate: 180deg; }
  button:hover {
    color: var(--text);
    background: var(--notice-rule);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(-1 * var(--border-focus));
  }

  .window {
    min-block-size: 0;
    display: flex;
    flex-direction: column;
    max-block-size: var(--room);
    overflow: clip;
    overscroll-behavior: contain;
    padding-block: var(--space-1);
    border-radius: inherit;
  }

  .window.expanded, .window:has(:global([data-scroll])) {
    overflow-y: auto;
    pointer-events: auto;
  }

  .window.expanded {
    max-block-size: calc(var(--visual-block-size, 100dvh) - var(--safe-block-start) - var(--safe-block-end) - var(--space-16) * 2);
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
    .window.expanded { max-block-size: none; }
    .toasts {
      --gutter: min(var(--space-4), 6.25vw);
      inset-inline: calc(var(--safe-inline-start) + var(--gutter)) calc(var(--safe-inline-end) + var(--gutter));
      inline-size: auto;
      --visible: var(--visual-block-size, 100dvh);
      --below: max(0px, 100dvh - var(--visible) - var(--visual-block-start, 0px));
      inset-block-end: calc(var(--below) + var(--phone-bar-block-size) + var(--gutter));
      max-block-size: calc(var(--visible) - var(--phone-bar-block-size) - var(--safe-block-start) - 2 * var(--gutter));
      --room: calc((var(--visual-block-size, 100dvh) - var(--phone-bar-block-size)) * 0.45);
    }
  }
</style>
