<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import Connections from './Connections.svelte';
  import { links } from '../api';
  import type { Book, Shelf } from '../catalogue';
  import Editor from '../Editor.svelte';
  import { rows, imported, matches, type Row } from './reader';

  let { books, shelves, update, leave }: { books: Book[]; shelves: Shelf[]; update: (book: Book) => void; leave: () => void } = $props();
  const hub = useHub();
  let account = $state('');
  let label = $state('');
  let provider = $state('Goodreads');
  let queue = $state<Row[]>([]);
  let index = $state(0);
  let ids = $state<Record<string, string>>({});
  let error = $state('');
  let editing = $state<Book>();
  let busy = $state(false);
  const row = $derived(queue[index]);
  const linked = $derived(row && Object.hasOwn(ids, row.externalId) ? ids[row.externalId] : undefined);
  const found = $derived(row ? matches(row, books, linked) : []);
  async function load(file?: File) {
    if (!file) return;
    if (account.trim().startsWith('connected:')) {
      error = 'Choose another account label.';
      return;
    }
    busy = true;
    error = '';
    try {
      if (file.size > 10000000) throw new Error('Choose a file under 10 MB.');
      const parsed = rows(await file.text());
      const result = await hub.request(links, { account, provider });
      if (!result.ok) throw new Error(result.error.message);
      ids = Object.fromEntries(result.value.libraryImportLinks.map((r) => [r.externalId, r.copyId]));
      queue = parsed;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
  function saved(book: Book) {
    ids = { ...ids, [row.externalId]: book.id };
    update(book);
    editing = undefined;
    index++;
  }
</script>

{#if !queue.length}
  <Connections
    {leave}
    review={(source, items) => {
      provider = source.provider;
      account = 'connected:' + source.id;
      label = source.label;
      queue = items;
    }}
  />
  <h3>File import</h3>
  <p>Use the same account label when you import another export. The label identifies a file source on your hub.</p>
  <fieldset disabled={busy}>
    <label>
      Tracker<select bind:value={provider}>
        {#each ['Goodreads', 'Hardcover', 'Audible', 'StoryGraph', 'Texts'] as name (name)}<option>{name}</option>{/each}
      </select>
    </label>
    <label>Account label<input maxlength="100" bind:value={account} /></label>
    <label>
      Library CSV or JSON<input
        disabled={!account.trim()}
        type="file"
        accept=".csv,.tsv,.json"
        onchange={(e) => load(e.currentTarget.files?.[0])}
      />
    </label>
  </fieldset>
  {#if error}<p role="alert">{error}</p>{/if}
{:else if row}
  <p>{provider} · {label || account} · {index + 1} of {queue.length}</p>
  <h3>{row.title}</h3>
  <p>{[row.author, row.isbn, row.status, row.rating, row.finished].filter(Boolean).join(' · ')}</p>
  {#if row.invalidIsbn}<p role="alert">Invalid ISBN {row.invalidIsbn}. Check the number before saving.</p>{/if}
  {#if row.place}<p>Source location · {row.place}</p>{/if}
  {#if editing}
    <Editor
      book={editing}
      {books}
      {shelves}
      {saved}
      cancel={() => (editing = undefined)}
      tracker={{ provider, account, externalId: row.externalId }}
    />
  {:else}
    {#each found as book (book.id)}
      <button onclick={() => (editing = imported(row, provider, book))}>
        Review {linked ? 'linked copy' : 'possible match'} · {book.title} · {book.format}
        {book.editionYear ?? ''}
        {book.spot}
      </button>
    {/each}
    {#if !linked}<button
        onclick={() => (editing = { ...imported(row, provider), placeId: shelves.find((s) => s.title === row.place)?.id ?? null })}
      >
        Review as new book
      </button>{/if}
    <button onclick={() => index++}>Skip</button>
  {/if}
{:else}
  <p>Finished reviewing {queue.length} records.</p>
{/if}
