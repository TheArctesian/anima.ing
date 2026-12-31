<script lang="ts">
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import type { Provider } from '$lib/devices/own-cloud/api';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import type { Integration } from '../list';
  import { startsAtOnce, wayOf } from './ways';

  interface Props {
    row: Integration;
    providers: readonly Provider[];
    onpick: (row: Integration) => void;
  }

  const { row, providers, onpick }: Props = $props();
  const added = $derived(row.standing === 'connected' || (row.standing === 'attention' && row.kind !== 'agent'));
</script>

<button type="button" data-service={row.id} onclick={() => { onpick(row); }} {@attach press()}>
  <BrandMark mark={row.mark} size="sm" />
  <span class="words"><span>{row.name}</span><small>{wayOf(row, providers)}</small></span>
  {#if added}<span class="added">Added</span>{:else if startsAtOnce(row)}<span class="leaves"><Icon name="carbon:launch" size="sm" /></span>{/if}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-inline-size: 0;
    min-block-size: calc(var(--space-12) + var(--space-2));
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--duration-fast) var(--ease-enter), border-color var(--duration-fast) var(--ease-enter);
  }

  button:hover {
    border-color: var(--accent);
    background: var(--surface-hover);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    line-height: var(--leading-tight);
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .added,
  .leaves {
    flex: none;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
