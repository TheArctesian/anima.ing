<script lang="ts">
  import type { Snippet } from 'svelte';

  const { children }: { children: Snippet } = $props();

  function reveal(message: HTMLElement): void {
    // Leave focus on the retry action. A late answer must not pull another row back into view.
    const active = document.activeElement;
    if (active !== document.body && !message.parentElement?.contains(active)) return;
    if (message.getBoundingClientRect().top < innerHeight) message.scrollIntoView?.({ block: 'nearest' });
  }
</script>

<p role="alert" {@attach reveal}>{@render children()}</p>

<style>
  p {
    overflow-wrap: anywhere;
    scroll-margin-block-end: calc(var(--phone-bar-block-size, 0px) + var(--space-2));
  }
</style>
