<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { pending } from './api';
  import { useHub } from '$lib/hub/context';
  import { onReturn } from '$lib/code/mobile/live.svelte';

  const hub = useHub();
  let count = $state(0);

  $effect(() => {
    // HTTP can serve the inbox before the subscription socket connects.
    let active = true;
    let busy = false;
    async function refresh(): Promise<void> {
      if (busy || document.visibilityState !== 'visible') return;
      busy = true;
      const answer = await hub.request(pending, {});
      busy = false;
      if (active) count = answer.ok ? answer.value.agentThreads.nodes.length : 0;
    }
    void refresh();
    const stop = onReturn(() => { void refresh(); });
    const timer = setInterval(() => { void refresh(); }, 30_000);
    return () => {
      active = false;
      stop();
      clearInterval(timer);
    };
  });
</script>

{#if count > 0}
  <span class="thread-count" aria-label={count === 1 ? '1 thread needs you' : count > 9 ? '10 or more threads need you' : `${String(count)} threads need you`}>
    <Odometer value={count > 9 ? '9+' : count} />
  </span>
{/if}

<style>
  span {
    position: absolute;
    inset-block-start: var(--space-1);
    inset-inline-end: max(var(--space-1), calc(50% - var(--space-8)));
    min-inline-size: var(--space-4);
    padding-inline: calc(var(--space-1) / 2);
    border-radius: var(--radius-pill);
    background: var(--phone-bar-count);
    color: var(--on-phone-bar-count);
    font-size: var(--text-xs);
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
</style>
