<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import type { LibraryFilmsQuery, LibraryFilmInput } from '$lib/hub/generated/graphql';
  import { connections, incoming } from './api';
  import { diary, same, type Viewing } from './diary';
  let { list, choose }: { list: LibraryFilmsQuery['libraryFilms']; choose: (item: LibraryFilmInput) => void } = $props();
  const hub = useHub();
  let feed = $state<Viewing[]>([]);
  let imported = $state<Viewing[]>([]);
  let message = $state('');
  const queue = $derived([...imported, ...feed].filter((r) => !list.some((f) => same(f, r) && f.watched.includes(r.finished ?? ''))));
  async function refresh() {
    const accounts = await hub.request(connections, {});
    if (!accounts.ok) {
      message = accounts.error.message;
      return;
    }
    for (const a of accounts.value.libraryConnections.filter((a) => a.provider === 'Letterboxd')) {
      const result = await hub.request(incoming, { account: a.id });
      if (result.ok) feed.push(...result.value.libraryIncoming);
      else message = result.error.message;
    }
  }
  onMount(() => {
    void refresh();
  });
  async function load(file?: File) {
    if (!file) return;
    message = '';
    try {
      if (file.size > 10000000) throw new Error('Choose a file under 10 MB.');
      imported = diary(await file.text());
    } catch (e) {
      message = String(e);
    }
  }
</script>

<details>
  <summary>Letterboxd diary · {queue.length} to review</summary>
  <label>Import diary.csv<input type="file" accept=".csv" onchange={(e) => load(e.currentTarget.files?.[0])} /></label>
  {#if message}<p role="status">{message}</p>{/if}
  {#each queue as row, i (i)}
    <article>
      <p>{row.title} · {row.released ?? 'Unknown release'} · Watched {row.finished}</p>
      {#each list.filter((f) => same(f, row)) as existing (existing.id)}
        <button onclick={() => choose({ ...existing, watched: row.finished })}>Add viewing to {existing.format}</button>
      {:else}
        <button
          onclick={() =>
            choose({
              id: crypto.randomUUID(),
              revision: 0,
              title: row.title,
              released: row.released,
              format: 'digital',
              watched: row.finished,
            })}
        >
          Review new film
        </button>
      {/each}
    </article>
  {/each}
</details>
