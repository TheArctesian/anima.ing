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
    {@const scheme = banner.origin.indexOf('://')}
    <span>{#if online}{banner.advice}.{:else}We’ll try to reconnect automatically.{/if}</span>
    <span class="source">
      <span>{#if scheme >= 0}{banner.origin.slice(0, scheme + 3)}<wbr />{banner.origin.slice(scheme + 3)}{:else}{banner.origin}{/if}</span>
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
    scroll-margin-block: var(--space-1);
    position: relative;
  }

  .age::before {
    content: '·';
    position: absolute;
    inset-inline-end: 100%;
    inline-size: var(--space-4);
    text-align: center;
  }

  /* Keep the address and its age together on enlarged phone layouts. */
  @container notice (width < 11rem) {
    :global(.toasts .toast):has(.source) {
      padding: var(--space-1) var(--space-2);
      line-height: var(--leading-tight);
      text-wrap: balance;
    }

    :global(.toasts .body):has(.source) :global(p:first-child) {
      line-height: var(--leading-tight);
    }

    :global(.toasts .toast):has(.source) :global(.close) {
      margin-block-start: calc(-1 * var(--space-1));
    }
  }
</style>
