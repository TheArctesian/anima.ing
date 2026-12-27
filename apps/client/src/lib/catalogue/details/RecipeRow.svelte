<script lang="ts">
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import type { CatalogueEntry } from '../api';
  import { entryMark, rowLine, SHELL_REASON, TIER_LABELS, unreviewed } from '../entry';
  import { runsOn, type CatalogueMachine } from '../runs';

  const { entry, machines }: { entry: CatalogueEntry; machines: readonly CatalogueMachine[] } = $props();
  const matches = $derived(runsOn(entry, machines));
  const complete = $derived(machines.length > 0 && machines.every((machine) => machine.status === 'ready'));
</script>

<span class="summary">
  <BrandMark mark={entryMark(entry)} />
  <span class="copy">
    <span class="name">{entry.name}{#if entry.class === 'SHELL'}<span>Shell</span>{/if}{#if unreviewed(entry)}<span>Not reviewed</span>{/if}</span>
    <span>{entry.description}</span>
    {#if entry.class === 'SHELL'}<span>{SHELL_REASON}</span>{/if}
  </span>
</span>
<span>{TIER_LABELS[entry.tier]}</span>
<span>{rowLine(entry)}</span>
<span><span class="label">Network ports ·&nbsp;</span>{entry.networkPorts.map((item) => item.port).join(', ') || 'None listed'}</span>
<span class:observed={matches.length > 0}><span class="label">Image match ·&nbsp;</span>{matches.length ? matches.join(', ') : complete ? 'None observed' : 'Unknown'}</span>

<style>
  .summary { display: flex; gap: var(--space-3); align-items: start; }
  .copy { display: grid; gap: var(--space-1); min-inline-size: 0; color: var(--text-secondary); }
  .name {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    font-weight: var(--weight-medium);
    font-size: var(--text-md);
    color: var(--text);
  }
  .name span { font-size: var(--text-sm); color: var(--text-secondary); }
  .observed { color: var(--accent); }
  @container (min-width: 44rem) {
    .label { display: none; }
  }
  @container (max-width: 44rem) {
    .summary { grid-column: 1 / -1; }
  }
  @container (max-width: 19rem) {
    .summary > :global(:first-child) { display: none; }
    .name { line-height: var(--leading-tight); }
  }
</style>
