<script lang="ts">
  import { tick } from 'svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import type { HubStore } from './store.svelte';

  const { store }: { store: HubStore } = $props();
  const id = $props.id();

  async function update(next: boolean) {
    const refresh = !next && store.scope === 'COMMUNITY';
    if (!(await store.setCommunity(next)) || !refresh) return;
    // The shorter approved list can move the focused switch above the viewport.
    await tick();
    const control = document.getElementById(id);
    if (control && control === document.activeElement) {
      control.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
    }
  }

  function change(next: boolean): false {
    void update(next);
    return false;
  }
</script>

<section class="policy" aria-labelledby="{id}-label">
  <h3 id="{id}-label">Community search policy</h3>
  <Switch
    {id}
    checked={store.settings.community}
    labelledby="{id}-label"
    describedby="{id}-note"
    disabled={store.communityUpdating}
    onchange={change}
  />
  {#if store.communityProblem !== ''}<p class="error" role="alert">{store.communityProblem}</p>{/if}
  <p id="{id}-note">Allow searches across public owners on this hub. Only a signed-in operator can change this setting. Search words are sent to Hugging Face.</p>
</section>

<style>
  .policy {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .policy :global([role="switch"]) {
    scroll-margin-block: var(--space-4);
  }

  h3 {
    flex: 1 1 10em;
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  p {
    flex-basis: 100%;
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
