<script lang="ts">
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Shown } from './installs.svelte';

  /**
   * Task H288 (OD-HOST-127): the values that the hub showed one time after the install, each with its label and Copy, under
   * the address of the application and its Open link where the machine gave one. Each value is text, never an attribute, a
   * live region or a log line (LOG-007); Hide drops it from the page.
   */
  const { shown, onhide }: { shown: Shown; onhide: () => void } = $props();
</script>

<section class="shown" aria-label="Values shown once">
  <p class="note" role="note">Shown once. Copy it now.</p>
  {#each shown.addresses as address (address.id)}
    <div class="address">
      <span>Address</span>
      <code>{address.url}</code>
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the address of the application on the machine, outside Anima -->
      <a href={address.url} target="_blank" rel="noopener noreferrer" aria-label="Open {address.label}">Open</a>
    </div>
  {/each}
  {#each shown.values as value (value.variable)}
    <CopyText label={value.label} text={value.value} />
  {/each}
  <div><FormButton reflow size="sm" tone="secondary" onclick={onhide}>Hide</FormButton></div>
</section>

<style>
  .shown {
    container: shown-once / inline-size;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    flex: 1 1 100%;
    gap: var(--space-3);
    min-inline-size: 0;
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-inline-start: var(--border-focus) solid var(--accent);
    border-radius: var(--radius-md);
  }

  .note {
    margin: 0;
    font-weight: var(--weight-medium);
  }

  .address {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  .address span {
    color: var(--text-secondary);
  }

  .address code {
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
  }

  .address a {
    color: var(--accent);
    text-underline-offset: var(--space-1);
  }

  @container shown-once (max-width: 20rem) {
    .shown :global(.copy .row) {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
    }

    .shown :global(.copy button) { justify-self: start; }
  }

  @media (max-width: 767.98px) {
    .shown :global(.copy button), .address a {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
    }
  }
</style>
