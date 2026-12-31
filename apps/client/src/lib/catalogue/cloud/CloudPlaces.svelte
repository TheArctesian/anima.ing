<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CatalogueEntry } from '../api';
  import { cloudPlaces } from '$lib/desktop/cloud/apps';
  import { ORDER_REASON, availability, cloudNeeds, place, price, shape, type CloudPage } from './places';

  /** HOST-061, task H196: where an entry that no machine can run can run in the cloud. It orders nothing. */
  const { entry }: { entry: Pick<CatalogueEntry, 'needs' | 'paidHosting'> } = $props();
  let page = $state.raw<CloudPage | null>(null);
  let checking = $state(false);
  let message = $state('');
  let disposed = false;
  const placed = $derived(page === null ? null : place(entry, page.offers));

  async function check(): Promise<void> {
    if (checking) return;
    checking = true;
    page = null;
    try {
      const read = await cloudPlaces(cloudNeeds(entry));
      if (disposed) return;
      if (read.version !== 1 || read.can_order) throw new Error('The answer is not a discovery page.');
      message = availability(read.reason);
      page = read;
    } catch {
      message = 'Could not read cloud places. Check your Anima account sign-in.';
    } finally {
      checking = false;
    }
  }

  onMount(() => {
    void check();
    return () => { disposed = true; };
  });
</script>

<section class="cloud" aria-label="Run in the cloud">
  <div class="head">
    <h4>Run in the cloud</h4>
    <FormButton size="sm" tone="ghost" busy={checking} onclick={() => void check()}>Refresh</FormButton>
  </div>
  <p class="why" role="status">
    {#if checking}Checking cloud places…{:else if message}{message}{:else if placed?.groups.length === 0}No cloud place can take this application.{/if}
  </p>
  {#each placed?.groups ?? [] as group (group.model)}
    <h5>{group.label}</h5>
    <ul class="places">
      {#each group.offers as offer (offer.id)}
        <li><span class="mono">{shape(offer)}</span><span class="price">{price(offer)}</span></li>
      {/each}
    </ul>
  {/each}
  {#if placed && placed.leftOut.length > 0}
    <details>
      <summary>{placed.leftOut.length} left out</summary>
      <ul class="places">
        {#each placed.leftOut as out (out.id)}
          <li><span>{out.label}</span><span class="why">{out.reason}</span></li>
        {/each}
      </ul>
    </details>
  {/if}
  <div class="order">
    <FormButton size="sm" tone="secondary" aria-disabled="true" aria-describedby="cloud-order-reason">Order</FormButton>
    <span id="cloud-order-reason" class="why">{ORDER_REASON}</span>
  </div>
</section>

<style>
  .cloud {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    /* The catalogue inspector clips both edges of focus outlines. */
    padding-inline: calc(2 * var(--border-focus));
  }
  .head, .order { display: flex; align-items: center; justify-content: space-between; gap: var(--space-2); }
  .order { justify-content: flex-start; }
  h4, h5, p { margin: 0; }
  h5 { font-size: var(--text-sm); color: var(--text-secondary); }
  .places { display: grid; gap: var(--space-1); margin: 0; padding: 0; list-style: none; }
  .places li { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); font-size: var(--text-sm); }
  .why { font-size: var(--text-sm); color: var(--text-secondary); }
  .price { color: var(--text-primary); }
  summary { cursor: pointer; font-size: var(--text-sm); color: var(--text-secondary); }
</style>
