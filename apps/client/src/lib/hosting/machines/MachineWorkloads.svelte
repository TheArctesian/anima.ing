<script lang="ts">
  import { resolve } from '$app/paths';
  import { memberships } from '../applications/membership';
  import type { ReadStatus } from '../store.svelte';
  import type { MachinePageStore } from './page.svelte';

  const { store, sections }: { store: MachinePageStore; sections: readonly ('Applications' | 'Models' | 'Volumes' | 'Routes')[] } = $props();
  const applications = $derived(store.applications.places.find((place) => place.id === store.id));
  const volumes = $derived(store.volumes.places.find((place) => place.id === store.id));
  const observations = $derived({
    Applications: label(applications?.status, applications === undefined ? 0 : memberships(applications.containers).length, store.dockerSetupProblem !== null),
    Models: label(store.models.status, store.models.copies.length),
    Volumes: label(volumes?.status, volumes?.volumes.length ?? 0, store.dockerSetupProblem !== null),
    Routes: label(store.routes.status, store.routes.routes.length),
  });

  function label(status: ReadStatus | undefined, count: number, skipped = false): string {
    if (skipped || status === 'failed') return 'Unavailable';
    if (status === 'ready') return String(count);
    return 'Reading…';
  }
</script>

<nav aria-labelledby="machine-workloads">
  <header>
    <h3 id="machine-workloads">Workloads</h3>
    <a href="{resolve('/hosting/library')}?device={encodeURIComponent(store.id)}">Check model fit here</a>
  </header>
  <ul>
    {#each sections as title (title)}
      <li><a class="section" href="#machine-{title.toLowerCase()}"><span>{title}</span><strong>{observations[title]}</strong></a></li>
    {/each}
  </ul>
</nav>

<style>
  nav {
    margin-block: var(--space-5);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-2);
    margin-block-end: var(--space-3);
  }

  h3 { margin: 0; font-size: var(--text-lg); font-weight: var(--weight-medium); }

  a { color: var(--accent); }

  ul {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-2);
    padding: 0;
    margin: 0;
    list-style: none;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    text-decoration: none;
  }

  .section:hover { border-color: var(--accent); }
  .section span { color: var(--text-secondary); font-size: var(--text-sm); }
  .section strong { font-size: var(--text-md); font-weight: var(--weight-medium); overflow-wrap: anywhere; }

  @media (max-width: 48rem) {
    ul { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
</style>
