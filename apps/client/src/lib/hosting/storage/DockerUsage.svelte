<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { ContainerImage, ContainerStorage } from '$lib/containers/api';
  import { imageName } from '$lib/containers/storage/rows';

  interface Props {
    usage: readonly ContainerStorage['usage'][number][];
    images: readonly ContainerImage[];
    expanded?: boolean;
  }

  const { usage, images, expanded = false }: Props = $props();
  const standard = ['Images', 'Containers', 'Local Volumes', 'Build Cache'];
  const byType = $derived(new Map(usage.map((row) => [row.type, row])));
  const categories = $derived([...new Set([...standard, ...byType.keys()])]);

  function size(text: string): string {
    const value = text.trim();
    return value === '' || value.toLowerCase() === 'n/a' ? 'Not reported' : text;
  }
</script>

<details class="usage" open={expanded}>
  <summary>Docker disk usage</summary>
  <p>Docker reports rounded sizes. Its reclaimable estimate includes resources the machine may retain.</p>
  <dl class="categories">
    {#each categories as category (category)}
      {@const usageRow = byType.get(category)}
      <div>
        <dt>{category}</dt>
        {#if usageRow === undefined}
          <dd>Not reported</dd>
        {:else}
          <dd class="value"><Odometer value={size(usageRow.size)} /></dd>
          <dd>Reclaimable <span class="estimate"><Odometer value={size(usageRow.reclaimable)} /></span></dd>
          <dd><Odometer value={usageRow.totalCount} /> total, <Odometer value={usageRow.activeCount} /> active</dd>
        {/if}
      </div>
    {/each}
  </dl>
  {#if images.length > 0}
    <details class="layers">
      <summary>Image layers</summary>
      <dl>
        {#each images as image (`${image.id}/${image.repository ?? ''}/${image.tag ?? ''}`)}
          <div>
            <dt>{imageName(image)}</dt>
            <dd>Size <Odometer value={size(image.size)} /></dd>
            <dd>Shared <Odometer value={size(image.sharedSize)} /></dd>
            <dd>Unique <Odometer value={size(image.uniqueSize)} /></dd>
          </div>
        {/each}
      </dl>
    </details>
  {/if}
</details>

<style>
  .usage {
    margin-block-start: var(--space-2);
    font-weight: var(--weight-regular);
  }

  summary {
    inline-size: fit-content;
    cursor: pointer;
    color: var(--accent);
  }

  p {
    margin-block: var(--space-2);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
    gap: var(--space-3);
    margin: 0;
  }

  .categories > div {
    border-block-start: var(--border-thin) solid var(--border-subtle);
    padding-block: var(--space-3);
  }

  dt {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  dd {
    margin-inline-start: 0;
  }

  .estimate {
    display: inline-block;
    max-inline-size: 100%;
    overflow-wrap: anywhere;
  }

  .value {
    margin-block: var(--space-1);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .layers {
    margin-block-start: var(--space-3);
  }

  .layers dl {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr));
    margin-block-start: var(--space-2);
  }
</style>
