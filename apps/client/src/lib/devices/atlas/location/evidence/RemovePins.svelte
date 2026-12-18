<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { SharedMap } from '../shared.svelte';
  import Preview from './Preview.svelte';
  import { words } from './words';

  interface Props {
    shared: SharedMap;
    devices?: readonly { id: string; name: string }[];
    device: string;
    cleared?: (ids: string[]) => void;
  }

  let { shared, devices = [], device, cleared }: Props = $props();
  let selected = $state<string[]>([]);
  let busy = $state(false);
  let message = $state('');
  const pins = $derived(shared.overrides);
  const pinned = $derived(devices.filter(({ id }) => Object.hasOwn(pins, id)));
  const ready = $derived(selected.length > 0 && selected.every((id) =>
    pinned.some((row) => row.id === id) && shared.canClear(id, shared.now)));

  async function remove(ids: string[]): Promise<void> {
    busy = true;
    message = '';
    if (await shared.clear(ids)) {
      selected = [];
      cleared?.(ids);
      message = words.cleared;
    } else {
      message = words.rejected;
      await shared.refresh();
    }
    busy = false;
  }
</script>

{#if Object.hasOwn(pins, device)}
  <div class="atlas-form-actions">
    <FormButton size="sm" tone="secondary" {busy} aria-disabled={!shared.canClear(device, shared.now)}
      onclick={() => { void remove([device]); }}>{words.clear}</FormButton>
    {#if !shared.canClear(device, shared.now)}<span>{words.needsPreview}</span>{/if}
  </div>
{/if}
{#if pinned.length > 1}
  <details>
    <summary>{words.review} ({pinned.length.toLocaleString()})</summary>
    <p>{words.needsPreview}</p>
    {#each pinned as row (row.id)}
      <div class="candidate">
        <label><input type="checkbox" value={row.id} bind:group={selected}
          disabled={busy || (!selected.includes(row.id) && !shared.canClear(row.id, shared.now))} />
          {row.name}</label>
        <Preview {shared} device={row.id} />
      </div>
    {/each}
    <FormButton size="sm" {busy} aria-disabled={!ready}
      onclick={() => { void remove(selected); }}>{words.clearSelected} ({selected.length.toLocaleString()})</FormButton>
  </details>
{/if}
{#if message}<p role="status">{message}</p>{/if}

<style>
  details {
    grid-column: 1 / -1;
    min-inline-size: 0;
    font-size: var(--text-sm);
  }

  .candidate label {
    display: flex;
    align-items: center;
    min-block-size: var(--target-min-touch);
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  summary { min-block-size: var(--target-min-touch); cursor: pointer; }

  .candidate {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    gap: var(--space-2);
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }
</style>
