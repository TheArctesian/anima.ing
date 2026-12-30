<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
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
      <li><a class="section" href="#machine-{title.toLowerCase()}"><span>{title}</span><strong class:unread={observations[title] === 'Unavailable'}>{observations[title]}</strong><Icon name="carbon:chevron-right" size="sm" /></a></li>
    {/each}
  </ul>
</nav>

<style>
  nav {
    container-type: inline-size;
    margin-block-start: var(--space-5);
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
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

  a:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-thin); }

  ul { padding: 0; margin: 0; list-style: none; }
  .section {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--space-2);
    padding-block: var(--space-2);
    align-items: center;
    text-decoration: none;
    color: var(--text-secondary);
  }
  .section:hover, .section:focus-visible { color: var(--accent); text-decoration: underline; }
  strong { color: var(--text); font-weight: var(--weight-medium); font-variant-numeric: tabular-nums; }
  .unread { color: var(--text-secondary); font-weight: var(--weight-regular); }
</style>
