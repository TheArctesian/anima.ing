<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { ENDINGS, IDLE_RULE, isIdle, KEEP, type Ending } from './ending';
  import Tile from './order/Tile.svelte';

  interface Props {
    ending: Ending;
  }

  let { ending = $bindable() }: Props = $props();
  const group = $props.id();
</script>

<div class="endings" role="radiogroup" aria-label="Delete it automatically">
  {#each ENDINGS as one (one.key)}
    <Tile {group} value={one.key} chosen={one === ending} onchoose={() => { ending = one; }}><Icon name={one === KEEP ? 'carbon:bare-metal-server' : isIdle(one) ? 'carbon:circle-dash' : 'carbon:timer'} size="sm" />{one.words}</Tile>
  {/each}
</div>
{#if ending !== KEEP}<p><Icon name="carbon:trash-can" size="sm" />Anima deletes the server and its disk without asking again.{isIdle(ending) ? ` ${IDLE_RULE}` : ''}</p>{/if}

<style>
  .endings {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
