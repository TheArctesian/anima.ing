<script lang="ts">
  import Switch from '$lib/forms/switch/Switch.svelte';
  import type { HubStore } from './store.svelte';

  const { store }: { store: HubStore } = $props();
  const id = $props.id();

  function change(next: boolean): false {
    void store.setCommunity(next);
    return false;
  }
</script>

<section class="policy" aria-labelledby="{id}-label">
  <h3 id="{id}-label">Community search policy</h3>
  <Switch
    checked={store.settings.community}
    labelledby="{id}-label"
    describedby="{id}-note"
    disabled={store.communityUpdating}
    onchange={change}
  />
  <p id="{id}-note">Allow searches across public owners on this hub. Only a signed-in operator can change this setting. Search words are sent to Hugging Face.</p>
  {#if store.communityProblem !== ''}<p class="error" role="alert">{store.communityProblem}</p>{/if}
</section>

<style>
  .policy {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-2);
    align-items: center;
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  h3 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  p {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down-text);
  }

  @media (max-width: 767.98px) {
    .policy { overflow-wrap: anywhere; }
    .policy :global([role="switch"]::before) {
      content: '';
      position: absolute;
      inset: 50% auto auto 50%;
      translate: -50% -50%;
      min-block-size: max(100%, var(--target-min-touch));
      min-inline-size: max(100%, var(--target-min-touch));
    }
  }
</style>
