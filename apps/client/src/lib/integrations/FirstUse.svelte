<script lang="ts">
  import type { Provider } from '$lib/devices/own-cloud/api';
  import Tile from './add/Tile.svelte';
  import { grouped, type Group, type Integration } from './list';

  interface Props {
    rows: readonly Integration[];
    providers: readonly Provider[];
    onpick: (row: Integration) => void;
  }

  const { rows, providers, onpick }: Props = $props();
  const id = $props.id();
  /** A group of one or two tiles stands with the next one, so that no row is almost empty. */
  const PARTS: readonly { readonly title: string; readonly groups: readonly Group[] }[] = [
    { title: 'Coding agents and code', groups: ['Coding agents', 'Code'] },
    { title: 'Models', groups: ['Models'] },
    { title: 'Clouds', groups: ['Clouds'] },
    { title: 'Books, films and location', groups: ['Books and films', 'Location', 'Other'] },
  ];
  const parts = $derived(PARTS.map(({ title, groups }) => ({ title, rows: grouped(rows).filter(({ group }) => groups.includes(group)).flatMap((each) => each.rows) })).filter((part) => part.rows.length > 0));
</script>

<!-- Nothing is connected: each service is one click away (IT-9). -->
<div class="first">
  <div class="lead">
    <h3>Connect the services that you use</h3>
    <p>The hub keeps each sign-in and key encrypted. Your bots, sessions and servers use them from there.</p>
  </div>
  {#each parts as part, index (part.title)}
    <section aria-labelledby="{id}-{index}">
      <h4 id="{id}-{index}">{part.title}</h4>
      <div class="tiles">{#each part.rows as row (row.id)}<Tile {row} {providers} {onpick} />{/each}</div>
    </section>
  {/each}
</div>

<style>
  .first {
    display: grid;
    align-content: start;
    gap: var(--space-5);
    padding: var(--space-6);
  }

  .lead {
    display: grid;
    gap: var(--space-1);
  }

  section {
    display: grid;
    gap: var(--space-2);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, calc(var(--space-16) * 3.5)), 1fr));
    gap: var(--space-2);
  }

  h3,
  h4,
  p {
    margin: 0;
  }

  h3 {
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  h4 {
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  @container integrations (max-inline-size: 44rem) {
    .first { padding: var(--space-4); }
  }
</style>
