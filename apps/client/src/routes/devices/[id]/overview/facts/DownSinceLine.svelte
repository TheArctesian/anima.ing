<script lang="ts">
  import { timeLabel } from '$lib/events/panel/view';
  import type { HubResult } from '$lib/hub/hub';
  import type { DownSince } from './down-since';

  const { read, now }: { read: () => Promise<HubResult<DownSince | null>>; now: () => Date } = $props();
  const answer = $derived(read());
</script>

<!-- The line is kept while the time is on its way, so nothing below it moves (MOT-007). -->
<span class="since">
  {#await answer then result}
    {#if !result.ok}Start time unavailable
    {:else if result.value !== null}
      Down since <time datetime={result.value.at}>{timeLabel(result.value.at, now())}</time>{result.value.orEarlier ? ' or earlier' : ''}
    {/if}
  {/await}
</span>

<style>
  .since {
    flex-basis: 100%;
    min-block-size: calc(var(--text-sm) * var(--leading-normal));
    line-height: var(--leading-normal);
    font-variant-numeric: tabular-nums;
  }
</style>
