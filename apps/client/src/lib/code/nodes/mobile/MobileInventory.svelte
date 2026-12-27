<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import type { Hub } from '$lib/hub/hub';
  import { probeWords, readMobileInventory, type InventoryAnswer } from './inventory';

  const { hub, device, phone = false }: { hub: Hub; device: string; phone?: boolean } = $props();
  let owner = $state('');
  let serial = 0;
  let answer = $state<InventoryAnswer>();
  let loading = $state(false);
  const shown = $derived(owner === device ? answer : undefined);

  async function refresh(): Promise<void> {
    const selected = device;
    if (selected === '' || (owner === selected && loading)) return;
    const ticket = ++serial;
    owner = selected;
    loading = true;
    answer = undefined;
    try {
      const result = await readMobileInventory(hub, selected);
      if (ticket === serial && device === selected) answer = result;
    } catch {
      if (ticket === serial && device === selected) answer = { kind: 'failed' };
    } finally {
      if (ticket === serial) loading = false;
    }
  }
</script>

<details class="inventory" ontoggle={(event) => { if (event.currentTarget.open && shown === undefined) void refresh(); }}>
  <summary class:node-disclosure={phone}>Mobile device inventory{#if phone}<CodeIcon name="chevron-down" />{/if}</summary>
  {#if owner === device && loading}
    <p role="status">Reading simulator and emulator tools…</p>
  {:else if shown?.kind === 'read'}
    {@const apple = shown.inventory.apple}
    {@const android = shown.inventory.android}
    <p>Reported <time datetime={shown.inventory.receivedAt}>{new Date(shown.inventory.receivedAt).toLocaleString()}</time></p>
    <h3>iOS</h3>
    <p>Simulator runtimes · {probeWords(apple.simulatorRuntimes.state)}</p>
    {#if apple.simulatorRuntimes.entries?.length}
      <ul>{#each apple.simulatorRuntimes.entries as runtime (runtime.identifier)}
        <li>{runtime.version} <code>{runtime.identifier}</code>{#if !runtime.available} · unavailable{/if}</li>
      {/each}</ul>
    {/if}
    <p>Device types · {probeWords(apple.deviceTypes.state)}</p>
    {#if apple.deviceTypes.entries?.length}
      <ul>{#each apple.deviceTypes.entries as type (type.identifier)}<li><code>{type.identifier}</code></li>{/each}</ul>
    {/if}
    <h3>Android</h3>
    <p>Emulator · {android.emulator.version ?? probeWords(android.emulator.state)}</p>
    <p>SDK packages · {probeWords(android.sdkPackages.state)}</p>
    {#if android.sdkPackages.entries?.length}
      <ul>{#each android.sdkPackages.entries as sdk (sdk.path)}<li><code>{sdk.path}</code> {sdk.revision}</li>{/each}</ul>
    {/if}
  {:else if shown?.kind === 'empty'}
    <p role="status">This node has not reported mobile tools.</p>
  {:else if shown?.kind === 'failed'}
    <p role="alert">Mobile tool inventory could not be read from this hub.</p>
  {/if}
  <button type="button" class="node-secondary" disabled={owner === device && loading} onclick={() => { void refresh(); }}>Refresh device inventory</button>
</details>

<style>
  .inventory { padding: var(--space-2); border: var(--border-thin) solid var(--code-line); border-radius: var(--radius-md); }
  summary { cursor: pointer; }
  p, ul { margin-block: var(--space-2); color: var(--text-secondary); font-size: var(--code-text-meta); overflow-wrap: anywhere; }
  h3 { margin-block: var(--space-3) var(--space-1); font-size: var(--code-text-body); }
  ul { padding-inline-start: var(--space-4); max-block-size: 8rem; overflow: auto; }
</style>
