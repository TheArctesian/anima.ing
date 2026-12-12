<script lang="ts">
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
  <p>Docker reports rounded sizes and estimates how much can be reclaimed.</p>
  <dl class="categories">
    {#each categories as category (category)}
      {@const usageRow = byType.get(category)}
      <div>
        <dt>{category}</dt>
        {#if usageRow === undefined}
          <dd>Not reported</dd>
        {:else}
          <dd class="value">{size(usageRow.size)}</dd>
          <dd>Reclaimable {size(usageRow.reclaimable)}</dd>
          <dd>{usageRow.totalCount} total, {usageRow.activeCount} active</dd>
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
            <dd>Size {size(image.size)}</dd>
            <dd>Shared {size(image.sharedSize)}</dd>
            <dd>Unique {size(image.uniqueSize)}</dd>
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
    color: var(--text);
    cursor: pointer;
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

  dt {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  dd {
    margin-inline-start: 0;
  }

  .value {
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
