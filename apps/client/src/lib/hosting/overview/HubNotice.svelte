<script lang="ts">
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { HostingStore } from '../store.svelte';

  const { hosting, routes }: { hosting: HostingStore; routes: RoutesStore } = $props();
  const machines = $derived(hosting.status === 'ready'
    ? hosting.places.filter((place) => place.status === 'failed' && place.olderHub)
    : []);
  const fleet = $derived(hosting.status === 'failed' && hosting.olderHub);
  const routing = $derived(routes.status === 'failed' && routes.olderHub);
  const count = $derived(machines.length);
  let retrying = $state(false);

  async function retry(): Promise<void> {
    if (retrying) return;
    retrying = true;
    try {
      await Promise.all([
        ...(fleet ? [hosting.load()] : machines.map((machine) => hosting.refreshMachine(machine.id))),
        ...(routing ? [routes.load()] : []),
      ]);
    } finally {
      retrying = false;
    }
  }
</script>

{#if count || fleet || routing || retrying}
  <details>
    <summary>
      <Icon name="carbon:warning" />
      <span role="status">
        {#if retrying}Checking the Hub…
        {:else if count}Hub update required for {count} {count === 1 ? 'machine' : 'machines'}
        {:else}Hub update required{/if}
      </span>
      <span class="toggle"><span>View details</span><span>Hide details</span></span>
    </summary>
    <div>
      <p>Update the Hub to read the following information, then retry.</p>
      <ul>
        {#if fleet}<li>Machine list</li>{/if}
        {#each machines as machine (machine.id)}
          <li>Container inventory on {machine.name}
            {#if hosting.places.some((place) => place.name === machine.name && place.id !== machine.id)}
              <code>{machine.id}</code>
            {/if}
          </li>
        {/each}
        {#if routing}<li>Application routes</li>{/if}
      </ul>
      <FormButton size="sm" icon="carbon:renew" busy={retrying} onclick={() => void retry()}>Retry</FormButton>
    </div>
  </details>
{/if}

<style>
  details {
    background: var(--status-warning-tint);
    border: var(--border-thin) solid var(--status-warning-tint);
    border-radius: var(--radius-md);
    color: var(--text);
    font-size: var(--text-md);
    overflow-wrap: anywhere;
  }

  summary {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-md);
    padding: var(--space-1) var(--space-3);
    list-style: none;
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  summary::-webkit-details-marker { display: none; }
  summary :global(.icon) { color: var(--status-warning-text); }
  .toggle { margin-inline-start: auto; color: var(--accent); text-decoration: underline; }
  details[open] .toggle span:first-child, details:not([open]) .toggle span:last-child { display: none; }
  summary:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  div { padding: var(--space-2) var(--space-4) var(--space-3); }
  p, ul { margin: 0 0 var(--space-2); }
</style>
