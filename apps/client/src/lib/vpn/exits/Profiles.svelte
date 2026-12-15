<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { readLink } from '$lib/desktop/link/shell';
  import { changeExit } from '$lib/desktop/link/exit';
  import { write, fastest, latency } from '../runtime/preferences';
  import { requestExit, type LinkDevice } from '$lib/link/api';
  import Select from '$lib/forms/input/Select.svelte';
  import { displayNode, nodeRegion, nodeTypes, nodeType, type Location } from './locations';

  let { inventory, nodes, locations, profiles, save, locked }: {
    inventory: ReadonlyMap<string, string>;
    locked: boolean;
    nodes: readonly LinkDevice[];
    locations: Location[];
    profiles: Record<string, string>;
    save: (profiles: Record<string, string>) => void;
  } = $props();
  const hub = useHub();
  let measuring = $state(false);
  let progress = $state('');
  let closed = false;
  onDestroy(() => { closed = true; });

  async function probe(node: LinkDevice, caller: string): Promise<void> {
    const origin = hub.address.origin;
    progress = 'Measuring ' + displayNode(node.name);
    write(origin, '.rtt.' + node.key, '');
    try {
      const offer = await requestExit(hub, node.key, caller);
      if (closed || locked) return;
      const ms = (await changeExit('measure', offer)).traffic?.latency;
      if (ms) write(origin, '.rtt.' + node.key, Date.now() + '/' + ms);
    } catch { /* An unavailable peer gets no sample. */ }
  }

  async function measure(): Promise<void> {
    if (measuring || locked) return;
    measuring = true;
    const origin = hub.address.origin;
    try {
      const local = await readLink();
      if (!local.ok || !local.value.publicKey) throw new Error();
      for (const node of nodes) {
        if (closed || locked) return;
        await probe(node, local.value.publicKey);
      }
      const best = fastest(origin, nodes);
      progress = best && latency(origin, best.key) ? displayNode(best.name) + ' · ' + latency(origin, best.key) + ' ms' : 'No measurements available.';
      if (!closed && best && latency(origin, best.key)) save({ ...profiles, quick: 'fastest' });
    } catch { progress = 'Connect this computer to Link first.'; }
    finally { measuring = false; }
  }
</script>

<p>Choose your usual node for Quick Connect. If it goes offline, the next available node appears above.</p>
<Select aria-label="Quick Connect preference" value={profiles.quick ?? ''}
  onchange={(event) => save({ ...profiles, quick: event.currentTarget.value })}>
  <option value="">Last used</option>
  <option value="fastest">Fastest measured in the last day</option>
  {#if profiles.quick && profiles.quick !== 'fastest' && !nodes.some((node) => node.fingerprint === profiles.quick)}
    <option value={profiles.quick}>Saved node offline</option>
  {/if}
  {#each nodes as node (node.key)}
    <option value={node.fingerprint}>{displayNode(node.name)} · {node.address}</option>
  {/each}
</Select>
<FormButton aria-disabled={locked || !nodes.length} busy={measuring} pendingLabel="Measuring" onclick={() => void measure()}>Measure and select fastest</FormButton>
{#if progress}<p role="status">{progress}</p>{/if}
<p>Disconnect to measure each running node through Link. Measuring leaves system routes unchanged.</p>
<p>Choose the type and city for each node. These labels stay on this computer.</p>
{#each nodes as node (node.key)}
  <label>
    {displayNode(node.name)}
    <Select aria-label={'Node type for ' + displayNode(node.name)} value={profiles['type.' + node.key] ?? ''}
      onchange={(event) => save({ ...profiles, ['type.' + node.key]: event.currentTarget.value })}>
      <option value="">Automatic · {nodeType(node, {}, inventory)}</option>
      {#each nodeTypes as type (type)}<option value={type}>{type}</option>{/each}
    </Select>
  </label>
  <label>
    <input type="checkbox" checked={profiles['trust.' + node.key] === 'on'}
      onchange={(event) => save({ ...profiles, ['trust.' + node.key]: event.currentTarget.checked ? 'on' : 'off' })} />
    Trust {displayNode(node.name)} as a backup
  </label>
  {#if !nodeRegion(node.name)}
    <label>
      City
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
