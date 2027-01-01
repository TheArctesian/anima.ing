<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { Account } from '../api';
  import Tile from './Tile.svelte';

  interface Props {
    accounts: readonly Account[];
    chosen: string | undefined;
    onchoose: (id: string) => void;
  }

  const { accounts, chosen, onchoose }: Props = $props();
  const group = $props.id();
</script>

{#if accounts.length > 1}
  <div role="radiogroup" aria-label="Account">
    {#each accounts as one (one.id)}
      <Tile {group} value={one.id} chosen={one.id === chosen} onchoose={() => { onchoose(one.id); }}><Icon name="carbon:connect" size="sm" />{one.label}</Tile>
    {/each}
  </div>
{/if}

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
