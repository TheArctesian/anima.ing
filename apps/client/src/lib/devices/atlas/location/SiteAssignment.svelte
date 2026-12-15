<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { SiteLocations } from './sources.svelte';
  import type { CardDevice } from '../../api';

  let { sites, site }: { sites: SiteLocations; site: CardDevice['site'] } = $props();
  const assigned = $derived(sites.records.find((place) => place.siteIds.includes(site.id))?.id ?? '');
  let choice = $derived(assigned);
</script>

{#if sites.records.length}
  <label>Shared place for {site.name}
    <select bind:value={choice}>
      <option value="">No place</option>
      {#each sites.records as place (place.id)}
        <option value={place.id}>{place.title}</option>
      {/each}
    </select>
  </label>
  <div class="atlas-form-actions">
    <FormButton size="sm" tone="secondary" aria-disabled={sites.busy || choice === assigned}
      onclick={() => { void sites.assign(site.id, choice); }}>Update site on hub</FormButton>
    <span>Applies to all devices at {site.name}. Local overrides take priority.</span>
  </div>
{:else if !sites.busy && !sites.message}
  <p>No shared places yet. Create a place on the hub to map a whole site.</p>
{/if}
{#if sites.message}<p role="status">{sites.message}</p>{/if}
