<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import Select from '$lib/forms/input/Select.svelte';
  import { SECTION_GROUPS, type HostingPath, type HostingSection } from './sections';

  /** HSE-012: on a phone, one full-width choice names the section and opens the others. */
  const { current, sections }: { current: HostingSection; sections: readonly HostingSection[] } = $props();

  // A page below a section chooses nothing, so that the section itself can still be opened from it.
  const inside = $derived(page.url.pathname.replace(/\/+$/, '') !== current.path);
  const groups = $derived(SECTION_GROUPS
    .map((name) => ({ name, entries: sections.filter((entry) => entry.group === name) }))
    .filter((group) => group.entries.length > 0));
</script>

<nav aria-label="Hosting sections">
  <Select aria-label="Hosting section" value={inside ? '' : current.path}
    onchange={(event) => { void goto(resolve(event.currentTarget.value as HostingPath)); }}>
    {#if inside}<option value="" disabled hidden>{current.title}</option>{/if}
    {#each groups as group (group.name)}
      <optgroup label={group.name}>
        {#each group.entries as entry (entry.path)}<option value={entry.path}>{entry.title}</option>{/each}
      </optgroup>
    {/each}
  </Select>
</nav>

<style>
  nav { container-type: inline-size; }
  nav :global(.select) { display: block; block-size: max(var(--target-min-touch), var(--space-8)); }
  nav :global(select) { font-weight: var(--weight-medium); }

  @container (width < 17rem) {
    nav :global(.select select) { padding-inline: var(--space-1) calc(var(--icon-sm) + var(--space-2)); }
    nav :global(.select .chevron) { inset-inline-end: var(--space-1); }
  }
</style>
