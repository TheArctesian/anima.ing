<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { loadBooks, places } from './api';
  import {
    blank,
    catalogue,
    chronology,
    orders,
    period,
    proposed,
    year,
    type Book,
    type Candidate,
    type Order,
    type Shelf,
  } from './catalogue';
  import Import from './imports/Import.svelte';
  import Editor from './Editor.svelte';
  import Scan from './Scan.svelte';
  import Detail from './Detail.svelte';
  import Cover from './Cover.svelte';
  import './library.css';

  const hub = useHub();
  let books = $state<Book[]>([]);
  let shelves = $state<Shelf[]>([]);
  let order = $state<Order>('written');
  let search = $state('');
  let timeline = $state(false);
  let status = $state('');
  let ownership = $state('');
  let author = $state('');
  const authors = $derived([...new Set(books.map((b) => b.author).filter(Boolean))].sort());
  let shelf = $state('');
  let error = $state('');
  let loading = $state(true);
  let dialog: HTMLDialogElement;
  let selected = $state<Book>();
  let editing = $state<Book>();
  let importing = $state(false);
  let scanning = $state(false);
  let proposal = $state<string>();
  let pending = $state<Candidate[]>([]);
  const jackets = $derived(
    new Map([...new Set(catalogue(books, 'written', '', []).map((book) => book.workId))].map((id, index) => [id, index])),
  );
  const results = $derived(
    catalogue(
      books.filter(
        (b) =>
          (!shelf || shelf === b.placeId) &&
          (!status || b.status === status) &&
          (!ownership || b.ownership === ownership) &&
          (!author || b.author === author),
      ),
      order,
      search,
      shelves,
    ),
  );
  let fetching = false;
  async function refresh() {
    if (fetching) return;
    fetching = true;
    try {
      const [rows, locations] = await Promise.all([loadBooks(hub), hub.request(places, {})]);
      if (!locations.ok) throw new Error(locations.error.message);
      shelves = locations.value.places;
      books = rows;
      error = '';
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
      fetching = false;
    }
  }
  onMount(() => {
    void refresh();
    const timer = setInterval(() => {
      if (!document.hidden && !dialog.open) void refresh();
    }, 60000);
    return () => clearInterval(timer);
  });
  function show(book?: Book) {
    selected = book;
    editing = undefined;
    proposal = undefined;
    scanning = !book;
    dialog.showModal();
  }
  function edit(book: Book, id?: string) {
    editing = { ...book };
    proposal = id;
    if (!dialog.open) dialog.showModal();
  }
  function close() {
    editing = selected = undefined;
    importing = scanning = false;
    proposal = undefined;
    dialog.close();
  }
  function saved(book: Book) {
    books = [...books.filter((b) => b.id !== book.id), book];
    pending = pending.filter((row) => row.proposalId !== proposal);
    if (scanning && pending.length) editing = undefined;
    else close();
    void refresh();
  }
</script>

<svelte:window
  onfocus={() => {
    if (dialog && !dialog.open) void refresh();
  }}
/>
<section class="library">
  <header>
    <h1>Library</h1>
    <button
      onclick={() => {
        importing = true;
        dialog.showModal();
      }}
    >
      <Icon name="carbon:upload" /> Import
    </button>
    <button onclick={() => edit(blank())}><Icon name="carbon:add" /> Add book</button>
    <button class="primary" onclick={() => show()}>
      <Icon name="carbon:camera" /> Scan {pending.length ? '(' + pending.length + ')' : ''}
    </button>
  </header>
  <div class="bar">
    <input type="search" placeholder="Search books, notes and shelves" aria-label="Search library" bind:value={search} />
    <select aria-label="Place" bind:value={shelf}>
      <option value="">All places</option>
      {#each shelves as place (place.id)}<option value={place.id}>{place.title}</option>{/each}
    </select>
    <select aria-label="Status" bind:value={status}>
      <option value="">All reading states</option>
      {#each ['unread', 'reading', 'finished', 'stopped'] as state (state)}<option>{state}</option>{/each}
    </select>
    <select aria-label="Ownership" bind:value={ownership}>
      <option value="">All ownership</option>
      {#each ['owned', 'borrowed', 'lent', 'wanted'] as state (state)}<option>{state}</option>{/each}
    </select>
    <select aria-label="Author" bind:value={author}>
      <option value="">All authors</option>
      {#each authors as name (name)}<option>{name}</option>{/each}
    </select>
    {#if !timeline}<label>
        Order by <select bind:value={order}>
          {#each Object.entries(orders) as [key, value] (key)}<option value={key}>{value}</option>{/each}
        </select>
      </label>{/if}
  </div>
  {#if error}<p role="alert">{error}</p>
    <button onclick={refresh}>Retry</button>
  {:else if loading}<p>Loading books…</p>
  {:else if !books.length}<h2>Start with your shelf</h2>
    <p>Photograph several spines, scan a cover or add a book by ISBN. Review each book before saving.</p>
  {:else if !results.length}<p>No books match your search.</p>
  {:else}
    <div class="views">
      <p>{results.length} of {books.length} copies</p>
      <button aria-pressed={timeline} onclick={() => (timeline = !timeline)}>
        <Icon name={timeline ? 'carbon:grid' : 'carbon:time'} />{timeline ? 'Show covers' : 'Historical timeline'}
      </button>
    </div>
    {#if timeline}
      <div class="chronology">
        {#each chronology(results) as event (event.key)}
          <button onclick={() => show(event.book)}>
            <strong>{event.label === 'Written' ? period(event.book) : year(event.date)}</strong>
            <span>{event.label}</span>
            <span>
              {event.book.title} · {event.label === 'Translated'
                ? event.book.translator || event.book.language || event.book.author
                : event.book.author}
            </span>
          </button>
        {:else}<p>Add dates to see when these works appeared.</p>{/each}
      </div>
    {:else}
      <div class="collection">
        {#each results as b (b.id)}
          <button class="volume" onclick={() => show(b)}>
            <Cover book={b} number={jackets.get(b.workId) ?? 0} />
            <strong>{b.title}</strong>
            <span>{b.author}</span>
            <small>
              {order === 'written'
                ? period(b)
                : order === 'title' || order === 'author'
                  ? b.status
                  : order === 'spot'
                    ? [shelves.find((s) => s.id === b.placeId)?.title, b.spot].join(' ')
                    : year(b[order])} · {b.format}
            </small>
            {#if b.pages && b.page}<progress value={b.page} max={b.pages} aria-label="Reading progress"></progress>{/if}
          </button>
        {/each}
      </div>
    {/if}
  {/if}
  <dialog bind:this={dialog} oncancel={close} aria-label="Library">
    <header>
      <h2>
        {importing
          ? 'Import books'
          : editing
            ? editing.revision
              ? 'Edit book'
              : 'Add book'
            : scanning
              ? 'Scan books'
              : 'Book details'}
      </h2>
      <button aria-label="Close" onclick={close}><Icon name="carbon:close" size="lg" /></button>
    </header>
    {#if importing}
      <Import
        {books}
        {shelves}
        update={(book) => {
          books = [...books.filter((b) => b.id !== book.id), book];
          void refresh();
        }}
      />
    {/if}
    {#if scanning}
      <div hidden={!!editing}><Scan bind:pending review={(row) => edit(proposed(row), row.proposalId)} /></div>
    {/if}
    {#if editing}
      <Editor
        book={editing}
        {shelves}
        {books}
        {proposal}
        {saved}
        cancel={() => {
          if (selected || scanning) editing = undefined;
          else close();
        }}
      />
    {:else if selected}
      {#key selected.id}<Detail number={jackets.get(selected.workId) ?? 0} book={selected} {books} {shelves} {edit} {show} />{/key}
    {/if}
  </dialog>
</section>
