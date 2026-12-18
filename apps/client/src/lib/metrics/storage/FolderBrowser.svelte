<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { BROWSE } from './api';

  interface Folder { id: string; path: string }
  const { deviceId, selected, add }: {
    deviceId: string;
    selected: string[];
    add: (folder: Folder) => void;
  } = $props();
  const hub = useHub();
  let trail = $state<Folder[]>([]);
  let rows = $state.raw<Folder[]>([]);
  let busy = $state(false);
  let failed = $state(false);
  let more = $state(false);
  const parent = $derived(trail.at(-1));

  async function load(append = false) {
    if (busy) return;
    if (!append) rows = [];
    busy = true;
    failed = false;
    const result = await hub.request(BROWSE, {
      id: deviceId, parent: parent?.id ?? null, offset: rows.length,
    }, 25000).catch(() => null);
    const page = result?.ok ? result.value.device?.storageDirectory : null;
    busy = false;
    if (!page || page.path !== (parent?.path ?? '/')) {
      failed = true;
      return;
    }
    more = page.more;
    rows = [...new Map([...rows, ...page.children].map(row => [row.id, row])).values()];
  }

  function navigate(next: Folder[]) {
    trail = next;
    void load();
  }
  onMount(() => { void load(); });
</script>

<section aria-label="Device folders">
  <nav aria-label="Folder path">
    <button type="button" disabled={busy} onclick={() => navigate([])}>Root</button>
    {#each trail as item, i (item.id)}
      <span>/</span>
      <button type="button" disabled={busy} onclick={() => navigate(trail.slice(0, i + 1))}>{item.path.split('/').at(-1)}</button>
    {/each}
  </nav>
  <div class="entries">
    {#each rows as row (row.id)}
      <div class="entry">
        <button type="button" disabled={busy} aria-label={'Open ' + row.path} onclick={() => navigate([...trail, row])}>{row.path.split('/').at(-1)} ›</button>
        <button type="button" disabled={selected.includes(row.id)} aria-label={'Add ' + row.path} onclick={() => add(row)}>
          {selected.includes(row.id) ? 'Selected' : '+ Add'}
        </button>
      </div>
    {/each}
    {#if busy}
      <p role="status">Waiting for the device…</p>
    {:else if failed}
      <p role="alert">Couldn’t read this folder. Check that the device is online and up to date, or try a different folder.</p>
      <button type="button" onclick={() => load(rows.length > 0)}>Retry</button>
    {:else if more}
      <button type="button" onclick={() => load(true)}>Load more folders</button>
    {:else if !rows.length}
      <p>No subfolders available.</p>
    {/if}
  </div>
</section>

<style>
  nav, .entry { display: flex; align-items: center; gap: var(--space-2); }
  nav { flex-wrap: wrap; background: var(--surface-raised); }
  .entry { justify-content: space-between; border-block-end: var(--border-thin) solid var(--border-subtle); }
  .entries { max-block-size: 18rem; overflow-y: auto; }
  button { font: inherit; cursor: pointer; border: none; background: transparent; color: var(--accent); padding: var(--space-2); text-align: start; }
  button:disabled { cursor: default; color: var(--text-secondary); }
  .entry button:first-child { flex: 1; color: var(--text); }
  button:enabled:hover { background: var(--surface-selected); }
</style>
