<script lang="ts">
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { unreachableBanner } from '../nav';
  import Toast from './Toast.svelte';

  const { now }: { now: Date } = $props();
  const hub = useHub();
  const banner = $derived(unreachableBanner(hub.status.current, hub.address.origin, now, hubIsHosted(hub.address.origin)));
  let dismissed = $state(false);

  $effect(() => {
    if (hub.status.current.connection !== 'unreachable') dismissed = false;
  });
</script>

<Toast tone="warning" title={dismissed ? null : banner?.title ?? null} dismiss={() => (dismissed = true)}>
  {#if banner}
    <span>{banner.advice}</span>
    <span>{banner.origin} · {banner.age}</span>
  {/if}
</Toast>
