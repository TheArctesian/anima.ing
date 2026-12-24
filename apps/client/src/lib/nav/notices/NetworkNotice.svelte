<script lang="ts">
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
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

<!-- Keep the live region mounted between outages (NET-004). -->
<div class="notice" role="status">
  {#if banner && !dismissed}
    <Toast dismiss={() => (dismissed = true)}>
      <div class="banner">
        <Icon name="carbon:warning-alt" />
        <strong>{banner.title}</strong>
        <span>{banner.origin}</span>
        <span>{banner.advice}</span>
        <span>{banner.age}</span>
      </div>
    </Toast>
  {/if}
</div>

<style>
  .banner {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-1) var(--space-2);
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  span {
    grid-column: 2;
  }
</style>
