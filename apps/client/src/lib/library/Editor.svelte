<script lang="ts">
  import { untrack } from 'svelte';
  import Existing from './art/Existing.svelte';
  import Picker from './art/Picker.svelte';
  import { fromLookup, storeCover } from './art/images';
  import { readBarcode } from './barcode';
  import { useHub } from '$lib/hub/context';
  import { createShelf, lookupBooks, saveBooks } from './api';
  import { reuseEdition, canonical, prepare, type Book, type Shelf } from './catalogue';
  import type { LibraryImportInput } from '$lib/hub/generated/graphql';
  let {
    tracker,
    book,
    shelves,
    books,
    proposal,
    show,
    saved,
    cancel,
  }: {
    tracker?: LibraryImportInput;
    book: Book;
    shelves: Shelf[];
    books: Book[];
    proposal?: string;
    show?: (b: Book) => void;
    saved: (b: Book) => void;
    cancel: () => void;
  } = $props();
  const hub = useHub();
  let b = $state<Book>(untrack(() => ({ ...book })));
  let extra = $state<Shelf[]>([]);
  let name = $state('');
  let error = $state('');
  let busy = $state(false);
  let photo = $state<Blob>();
  let committed = $state<Book>();
  let lookupCode = $state('');
  const shared = $derived(!b.revision && books.some((v) => v.workId === b.workId));
  const linked = $derived(!b.revision && books.some((v) => v.editionId === b.editionId));
  const translation = $derived(!b.revision && b.translationId && books.some((v) => v.translationId === b.translationId));
  const match = $derived(!b.revision && books.find((v) => v.editionId !== b.editionId && v.isbn && v.isbn === canonical(b.isbn)));
  const similar = $derived(
    !b.revision &&
      !shared &&
      !match &&
      b.title &&
      b.author &&
      books.find(
        (v) =>
          v.title.trim().toLowerCase() === b.title.trim().toLowerCase() &&
          v.author.trim().toLowerCase() === b.author.trim().toLowerCase(),
      ),
  );
  function reuse(existing: Book) {
    b = reuseEdition(existing, b);
  }
  async function addShelf() {
    busy = true;
    const result = await hub.request(createShelf, { input: { name, category: 'storage', icon: 'pin' } });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    extra.push(result.value.createPlace);
    b.placeId = result.value.createPlace.id;
    name = error = '';
  }
  async function barcode(file?: File) {
    if (!file) return;
    busy = true;
    try {
      b.isbn = await readBarcode(file);
      error = '';
    } catch {
      error = 'Center the ISBN barcode in the photo or enter it manually.';
    } finally {
      busy = false;
    }
  }
  async function lookup() {
    if (!b.isbn) return;
    busy = true;
    const result = await hub.request(lookupBooks, { isbn: b.isbn }, 22000);
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    const row = result.value.libraryLookup;
    if (!row) {
      error = 'No result. Enter the details manually.';
      return;
    }
    error = '';
    if (row.coverJpeg && (!photo || lookupCode)) {
      photo = fromLookup(row.coverJpeg);
      lookupCode = row.isbn;
    }
    b.isbn = row.isbn;
    b.title ||= row.title;
    b.author ||= row.author;
    b.pages ??= row.pages;
    b.editionYear ??= row.editionYear;
  }
  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || match) return;
    busy = true;
    const result = await hub.request(saveBooks, { input: prepare(b), proposalId: proposal, tracker });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    const stored = result.value.saveLibraryBook;
    if (!photo || (lookupCode && stored.isbn !== lookupCode)) {
      saved(stored);
      return;
    }
    committed = stored;
    await upload(stored);
  }
  async function upload(stored: Book) {
    if (!photo || busy) return;
    busy = true;
    try {
      await storeCover(hub, stored.editionId, photo);
      saved(stored);
    } catch {
      error = 'Book saved. The cover could not be stored. Check the hub Files configuration.';
    } finally {
      busy = false;
    }
  }
</script>

{#if committed}
  {#if busy}<p>Saving cover…</p>{:else}
    <p role="alert">{error}</p>
    <button
      onclick={() => {
        if (committed) void upload(committed);
      }}
    >
      Retry cover
    </button>
    <button
      onclick={() => {
        if (committed) saved(committed);
      }}
    >
      Keep book without new cover
    </button>
  {/if}
{:else}
  <form onsubmit={submit}>
    <fieldset disabled={!!linked}>
      <legend>Edition</legend>
      <label>
        Scan barcode<input
          type="file"
          accept="image/*"
          capture="environment"
          disabled={busy}
          onchange={(e) => barcode(e.currentTarget.files?.[0])}
        />
      </label>
      <label>ISBN<input bind:value={b.isbn} /></label>
      <button type="button" onclick={lookup} disabled={busy || !b.isbn}>Look up on Open Library</button>
      <label>
        Format<select disabled={!!b.revision} bind:value={b.format}>
          <option value="physical">Print</option><option value="ebook">Ebook</option><option value="audio">Audio</option>
        </select>
      </label>
      <label>Edition year<input type="number" bind:value={b.editionYear} /></label>
    </fieldset>
    <Picker bind:photo bind:lookupCode bind:busy bind:error isbn={b.isbn} />
    {#if (show || proposal) && (match || similar)}
      {@const found = match || similar}
      {#if found}<Existing
          {books}
          {shelves}
          {proposal}
          {found}
          choose={(existing) => {
            if (!proposal && show) show(existing);
            else {
              b = { ...existing, placeId: b.placeId || existing.placeId };
              photo = undefined;
            }
          }}
        />{/if}
    {/if}
    {#if match}
      <p>Already catalogued as {match.title}.</p>
      <button
        type="button"
        onclick={() => {
          if (match) reuse(match);
        }}
      >
        Use this edition for another copy
      </button>
    {/if}
    {#if similar}
      <p>Possible match · {similar.title} · {similar.format} · {similar.editionYear ?? 'Undated'} {similar.isbn ?? ''}</p>
      <button
        type="button"
        onclick={() => {
          if (similar) reuse(similar);
        }}
      >
        Another copy of this edition
      </button>
      <button
        type="button"
        onclick={() => {
          if (similar)
            b = {
              ...b,
              workId: similar.workId,
              title: similar.title,
              author: similar.author,
              origin: similar.origin,
              synopsis: similar.synopsis,
              written: similar.written,
              writtenUntil: similar.writtenUntil,
              firstPublished: similar.firstPublished,
              approximate: similar.approximate,
            };
        }}
      >
        Link to work as a different edition
      </button>
    {/if}
    <fieldset disabled={shared}>
      <legend>Original work</legend>
      <label>Title<input required bind:value={b.title} /></label>
      <label>Author<input bind:value={b.author} /></label>
      <label>Written · negative for BCE<input type="number" bind:value={b.written} /></label>
      <label>Written through<input type="number" bind:value={b.writtenUntil} /></label>
      <label><input type="checkbox" bind:checked={b.approximate} /> Approximate</label>
      <label>First published<input type="number" bind:value={b.firstPublished} /></label>
      <label>Origin<input bind:value={b.origin} /></label>
      <label>Synopsis<textarea bind:value={b.synopsis}></textarea></label>
    </fieldset>
    {#if b.translationId || (!b.revision && !linked)}
      <fieldset disabled={!!translation}>
        <legend>Translation</legend>
        <label>Translator<input bind:value={b.translator} /></label>
        <label>Language<input bind:value={b.language} /></label>
        <label>Translation year<input type="number" bind:value={b.translationYear} /></label>
      </fieldset>
    {/if}
    <fieldset>
      <legend>Your copy</legend>
      {#if b.format === 'physical'}
        <label>
          Place<select required bind:value={b.placeId}>
            <option value="">Choose a place</option>
            {#each [...shelves, ...extra] as s (s.id)}<option value={s.id}>{s.title}</option>{/each}
          </select>
        </label>
        <label>Shelf position<input bind:value={b.spot} /></label>
        <label>New place<input bind:value={name} /></label>
        <button type="button" disabled={!name.trim() || busy} onclick={addShelf}>Create place</button>
      {/if}
      <label>
        Ownership<select bind:value={b.ownership}>
          {#each ['owned', 'borrowed', 'wanted', 'lent'] as value (value)}<option>{value}</option>{/each}
        </select>
      </label>
      {#if b.ownership === 'lent'}
        <label>Person ID<input required bind:value={b.personId} /></label>
        <label>Lent on<input required type="date" bind:value={b.lentOn} /></label>
      {/if}
      <label>
        Status<select bind:value={b.status}>
          {#each ['unread', 'reading', 'finished', 'stopped'] as value (value)}<option>{value}</option>{/each}
        </select>
      </label>
      {#if b.status === 'finished'}<label>Finished<input type="date" bind:value={b.finished} /></label>{/if}
      <label>Current page<input type="number" min="0" bind:value={b.page} /></label>
      <label>Pages<input type="number" min="1" bind:value={b.pages} /></label>
      <label>Rating out of 5<input type="number" min="0" max="5" step="any" bind:value={b.rating} /></label>
      <label>Reading notes<textarea bind:value={b.notes}></textarea></label>
    </fieldset>
    {#if b.revision}<p>Changes to the work, translation or edition apply to every copy that shares it.</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="bar">
      <button type="button" onclick={cancel}>Cancel</button>
      <button disabled={busy || !!match} class="primary">{proposal ? 'Confirm and save' : 'Save book'}</button>
    </div>
  </form>
{/if}
