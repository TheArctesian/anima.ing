<script lang="ts">
  import { resolve } from '$app/paths';
  import DockerUsage from './DockerUsage.svelte';
  import type { VolumeGroup, VolumeRow } from './volumes';

  const { group, row, full }: { group: VolumeGroup; row: VolumeRow; full: boolean } = $props();
</script>

<div class="report" class:full>
  <section>
    <h3>{row.image ? 'Image' : 'Volume'} usage</h3>
    <dl>
      <dt>Size</dt><dd>{row.size || 'Not reported'}</dd>
      <dt>Used by</dt><dd>{row.usedBy}</dd>
      {#if row.image}
        <dt>Unique</dt><dd>{row.image.uniqueSize || 'Not reported'}</dd>
        <dt>Shared</dt><dd>{row.image.sharedSize || 'Not reported'}</dd>
        <dt>Image ID</dt><dd>{row.image.id}</dd>
      {:else if row.driver}
        <dt>Driver</dt><dd>{row.driver}</dd>
      {/if}
    </dl>
    <h3>Cleanup</h3>
    {#if row.image}
      <p>Docker checks unused images during cleanup. Shared layers may remain on the machine.</p>
    {:else}
      <p>{row.unused ? 'No container references this volume in the report. ' : ''}Cleanup always keeps volumes and their data.</p>
      <a href="{resolve('/hosting/storage/[machine]/volume', { machine: group.id })}?volume={encodeURIComponent(row.name)}">Open volume details</a>
    {/if}
  </section>
  <section>
    <h3>Machine</h3>
    <a href={resolve('/hosting/machines/[machine]', { machine: group.id })}>{group.name}</a>
    <h3>Docker estimates</h3>
    <dl>
      {#each ['Local Volumes', 'Images'] as category (category)}
        <dt>{category} · reclaimable</dt>
        <dd>{group.usage.find((entry) => entry.type === category)?.reclaimable || 'Not reported'}</dd>
      {/each}
    </dl>
    {#if full}<DockerUsage usage={group.usage} images={group.images} expanded />{/if}
  </section>
</div>

<style>
  .report { display: grid; gap: var(--space-5); color: var(--text-secondary); overflow-wrap: anywhere; font-size: var(--text-sm); }
  .full { grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr)); gap: var(--space-8); }
  h3 { color: var(--text); margin-block: var(--space-5) var(--space-2); font-size: var(--text-md); font-weight: var(--weight-medium); }
  h3:first-child { margin-block-start: 0; }
  dl { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); margin: 0; }
  dt, dd { margin: 0; padding-block: var(--space-2); border-block-end: var(--border-thin) solid var(--border-subtle); }
  dd { color: var(--text); text-align: end; font-variant-numeric: tabular-nums; }
  p { margin-block: var(--space-2); }
  a { color: var(--accent); text-underline-offset: 0.15em; }

  @media (pointer: coarse), (max-width: 767.98px) {
    a {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
      min-inline-size: min(100%, var(--target-min-touch));
      max-inline-size: 100%;
    }
  }
</style>
