<script lang="ts">
  import type { RoutesStore } from '$lib/application-routes/store.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import StateMark from '$lib/states/StateMark.svelte';
  import type { HostingStore } from '../store.svelte';
  import type { Section } from './overview';

  const { hosting, routes, onrecovered }: {
    hosting: HostingStore;
    routes: RoutesStore;
    onrecovered: (section: Section) => void;
  } = $props();
  let notice = $state<HTMLDetailsElement>();
  const machines = $derived(hosting.status === 'ready'
    ? hosting.places.filter((place) => place.status === 'failed' && place.olderHub)
    : []);
  const fleet = $derived(hosting.status === 'failed' && hosting.olderHub);
  const routing = $derived(routes.status === 'failed' && routes.olderHub);
  const count = $derived(machines.length);
  let retrying = $state(false);

  async function retry(): Promise<void> {
    if (retrying) return;
    const section = fleet ? 'machines' : count ? 'applications' : 'routes';
    retrying = true;
    try {
      await Promise.all([
        ...(fleet ? [hosting.load()] : machines.map((machine) => hosting.refreshMachine(machine.id))),
        ...(routing ? [routes.load()] : []),
      ]);
    } finally {
      // Only return focus when the control that still owns it is about to disappear.
      if (!fleet && !count && !routing && notice?.contains(document.activeElement)) onrecovered(section);
      retrying = false;
    }
  }
</script>

{#if count || fleet || routing || retrying}
  <details bind:this={notice}>
    <summary>
      <StateMark icon="carbon:warning" tone="warning" compact />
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
      <FormButton size="sm" icon="carbon:renew" busy={retrying} onclick={() => void retry()}>Try again</FormButton>
    </div>
  </details>
{/if}

<style>
  details {
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    color: var(--text);
    font-size: var(--text-md);
    overflow-wrap: anywhere;
  }

  details[open] {
    flex: 1 0 100%;
    min-inline-size: 0;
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
  .toggle { margin-inline-start: auto; color: var(--accent); text-decoration: underline; }
  details[open] .toggle span:first-child, details:not([open]) .toggle span:last-child { display: none; }
  summary:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  div { padding: var(--space-2) var(--space-4) var(--space-3); }
  p, ul { margin: 0 0 var(--space-2); }

  @media (max-width: 767.98px) {
    summary {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr) auto;
      min-block-size: var(--target-min-touch);
      padding-block: var(--space-2);
    }
    @container (width < 25rem) {
      summary { grid-template-columns: auto minmax(0, 1fr); row-gap: var(--space-1); }
      .toggle { grid-column: 2; margin-inline-start: 0; }
    }
    @container (width < 17rem) {
      summary { grid-template-columns: minmax(0, 1fr); }
      .toggle { grid-column: 1; }
      div { padding-inline: var(--space-3); }
      ul { padding-inline-start: var(--space-4); }
    }
  }
</style>
