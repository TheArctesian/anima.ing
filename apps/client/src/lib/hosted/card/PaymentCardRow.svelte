<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { CARD_PAGE, paymentRow, type CardOnFile } from './card';

  interface Props {
    card: CardOnFile;
    now: () => Date;
    /** The person is back from the page of the card, so the figures can be old. */
    onreturn: () => void;
  }

  const { card, now, onreturn }: Props = $props();
  const row = $derived(paymentRow(card, now()));
  /** The card when the person left for its page. It stays until a different card shows: a new one can take a moment to arrive. */
  let before: string | null = null;

  function returned(): void {
    if (before === null) return;
    if (JSON.stringify(card) === before) onreturn();
    else before = null;
  }
</script>

<svelte:window onfocus={returned} />

<SettingRow label="Payment method">
  {#snippet hint()}{#if row.hint !== null}<p class="hint">{row.hint}</p>{/if}{/snippet}
  <span class="value">{row.value}</span>
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the billing page on cloud.anima.ing, not a route of this app -->
  <a class="row-link" href={CARD_PAGE} target="_blank" rel="noopener noreferrer" onclick={() => (before = JSON.stringify(card))}>{row.link}<Icon name="carbon:arrow-right" size="sm" /></a>
</SettingRow>

<style>
  .value {
    color: var(--text);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  /* As the links of Plan and billing. */
  .row-link {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    block-size: var(--space-8);
    padding: 0 var(--space-3);
    border-radius: var(--radius-md);
    color: var(--accent);
    font-size: var(--text-md);
    text-decoration: none;
    white-space: nowrap;
  }

  .row-link:hover {
    background: var(--surface-hover);
  }

  .row-link:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
