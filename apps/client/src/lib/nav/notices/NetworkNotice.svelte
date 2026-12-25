<script lang="ts">
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { unreachableBanner } from '../nav';
  import Toast from './Toast.svelte';

  const { now }: { now: Date } = $props();
  const hub = useHub();
  const banner = $derived(unreachableBanner(hub.status.current, hub.address.origin, now, hubIsHosted(hub.address.origin)));
  let online = $state(navigator.onLine);
  let dismissed = $state(false);

  $effect(() => {
    if (hub.status.current.connection !== 'unreachable') dismissed = false;
  });
</script>

<svelte:window ononline={() => (online = true)} onoffline={() => (online = false)} />

<Toast tone="warning" title={dismissed || !banner ? null : online ? banner.title : 'You’re offline'} dismiss={() => (dismissed = true)}>
  {#if banner}
    <span>{#if online}{banner.advice}.{:else}We’ll try to reconnect automatically.{/if}</span>
    <span class="source">
      <span>{banner.origin}</span>
      <span class="age">{banner.age}</span>
    </span>
  {/if}
</Toast>

<style>
  .source {
    margin-block-start: var(--space-1);
    font-size: var(--text-xs);
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-4);
    overflow: clip;
  }

  /* When the age wraps, the separator falls outside the line. */
  .age {
    position: relative;
  }

  .age::before {
    content: '·';
    position: absolute;
    inset-inline-end: 100%;
    inline-size: var(--space-4);
    text-align: center;
  }
</style>
