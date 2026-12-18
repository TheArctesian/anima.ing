<script lang="ts">
  import { capabilities } from '$lib/platform/platform';
</script>

<!-- The iOS app only; the web and the desktop never load the notice (UPD-017, MOB-007). -->
{#if capabilities().storeUpdates}
  {#await import('./StoreUpdateNotice.svelte') then { default: StoreUpdateNotice }}
    <StoreUpdateNotice />
  {/await}
{/if}
