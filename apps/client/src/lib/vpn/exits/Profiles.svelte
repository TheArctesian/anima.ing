<script lang="ts">
  import type { LinkDevice } from '$lib/link/api';
  import Select from '$lib/forms/input/Select.svelte';
  import { displayNode, nodeRegion, type Location } from './locations';

  let { nodes, locations, profiles, save }: {
    nodes: readonly LinkDevice[];
    locations: Location[];
    profiles: Record<string, string>;
    save: (profiles: Record<string, string>) => void;
  } = $props();
</script>

<p>Choose your usual node for Quick Connect. If it goes offline, the next available node appears above.</p>
<Select aria-label="Quick Connect preference" value={profiles.quick ?? ''}
  onchange={(event) => save({ ...profiles, quick: event.currentTarget.value })}>
  <option value="">Last used</option>
  {#if profiles.quick && !nodes.some((node) => node.fingerprint === profiles.quick)}
    <option value={profiles.quick}>Saved node offline</option>
  {/if}
  {#each nodes as node (node.key)}
    <option value={node.fingerprint}>{displayNode(node.name)} · {node.address}</option>
  {/each}
</Select>
<p>Place your nodes on the globe by choosing a nearby city. These labels stay on this computer.</p>
{#each nodes as node (node.key)}
  {#if !nodeRegion(node.name)}
    <label>
      {node.name}
      <Select value={profiles[node.fingerprint] ?? ''} aria-label={'City for ' + node.name}
        onchange={(event) => save({ ...profiles, [node.fingerprint]: event.currentTarget.value })}>
        <option value="">No location</option>
        {#each locations as city (city.id)}
          <option value={city.id}>{city.flag} {city.city}, {city.nation}</option>
        {/each}
      </Select>
    </label>
  {/if}
{/each}

<style>
  label { margin-block-end: var(--space-3); display: grid; gap: var(--space-1); font-size: var(--text-sm); }
</style>
