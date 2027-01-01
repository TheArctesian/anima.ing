<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Size } from '../offer';

  interface Props {
    size: Size | undefined;
    byHand: boolean;
    currency: string;
    provider: string;
    count: number;
    busy: boolean;
    ready: boolean;
    oncancel: () => void;
  }

  /** The price of the whole order beside its button, always in view (CVM-035). */
  const { size, byHand, currency, provider, count, busy, ready, oncancel }: Props = $props();
  const total = $derived(size?.monthly == null ? null : `${currency} ${(size.monthly * count).toFixed(2)}`);
  const hourly = $derived(size?.hourly == null ? null : `${currency} ${(size.hourly * count).toFixed(4)} an hour`);
</script>

<div class="bar">
  <FormButton icon="carbon:arrow-left" label="Back" aria-disabled={busy} onclick={oncancel} />
  <div class="price" aria-live="polite">
    {#if byHand}
      <span class="note">On your own hardware</span>
    {:else if size !== undefined}
      {#if total !== null}<span><b>{total}</b> a month{count > 1 ? ` for ${String(count)}` : ''}</span>{:else if hourly === null}<span>{provider} does not say the price here. Look at its price list first.</span>{/if}
      <span class="note">{hourly === null ? '' : `${hourly}, `}before tax, until you delete {count > 1 ? 'each' : 'it'}</span>
    {/if}
  </div>
  <FormButton icon={count > 1 ? 'carbon:list' : 'carbon:add'} type="submit" tone="primary" size="lg" {busy} aria-disabled={!ready}>{count > 1 ? 'See the total' : 'Make server'}</FormButton>
</div>

<style>
  .bar {
    position: sticky;
    /* A page of the phone ends below its tab bar. */
    inset-block-end: calc(var(--phone-bar-block-size, 0px) + var(--space-2));
    z-index: var(--layer-sticky);
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-1);
  }

  .price {
    display: grid;
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
    font-variant-numeric: tabular-nums;
  }

  b {
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
  }

  .note {
    color: var(--text-secondary);
  }

  :global([role='dialog']) .bar {
    inset-block-end: 0;
  }

  @container (max-width: 22rem) {
    .bar {
      grid-template-columns: auto minmax(0, 1fr);
    }

    .price {
      grid-column: 1 / -1;
      grid-row: 1;
    }
  }
</style>
