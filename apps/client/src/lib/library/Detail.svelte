<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { notesBooks, annotateBooks } from './api';
  import type { LibraryNotesQuery } from '$lib/hub/generated/graphql';
  import { another, period, year, field, type Book, type Candidate, type Shelf } from './catalogue';
  import Cover from './Cover.svelte';
  import Scan from './Scan.svelte';
  let {
    book: b,
    number,
    books,
    shelves,
    edit,
    show,
  }: {
    book: Book;
    number: number;
    books: Book[];
    shelves: Shelf[];
    edit: (b: Book) => void;
    show: (b: Book) => void;
  } = $props();
  const hub = useHub();
  let notes = $state<LibraryNotesQuery['libraryNotes']>([]);
  let pending = $state<Candidate[]>([]);
  let proposal = $state<string>();
  let error = $state('');
  let locator = $state('');
  let passage = $state('');
  let handwriting = $state('');
  let busy = $state(false);
  const related = $derived(books.filter((v) => v.workId === b.workId && v.id !== b.id));
  onMount(() => {
    void hub.request(notesBooks, { copyId: b.id }).then((result) => {
      if (result.ok) notes = result.value.libraryNotes;
      else error = result.error.message;
    });
  });
  function review(row: Candidate) {
    locator = field(row, 'locator');
    passage = field(row, 'passage');
    handwriting = field(row, 'handwriting');
    proposal = row.proposalId;
  }
  async function annotate() {
    busy = true;
    const result = await hub.request(annotateBooks, {
      input: { id: crypto.randomUUID(), copyId: b.id, locator, passage, handwriting, proposalId: proposal },
    });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    notes.push(result.value.addLibraryNote);
    pending = pending.filter((row) => row.proposalId !== proposal);
    proposal = undefined;
    locator = passage = handwriting = error = '';
  }
</script>

<div class="summary">
  <Cover book={b} {number} />
  <div>
    <h2>{b.title}</h2>
    <p>{[b.author, b.origin].filter(Boolean).join(' · ')}</p>
    <p>{b.format} · {b.ownership} · {b.status} {b.finished ?? ''}</p>
    {#if b.placeId}<p>{shelves.find((s) => s.id === b.placeId)?.title} {b.spot}</p>{/if}
    {#if b.isbn}<p>ISBN {b.isbn}</p>{/if}
    {#if b.page != null}<p>Page {b.page} of {b.pages ?? '?'}</p>{/if}
    {#if b.rating != null}<p>Rating {b.rating}/5</p>{/if}
    <button class="primary" onclick={() => edit(b)}><Icon name="carbon:edit" /> Edit book</button>
  </div>
</div>
<p>{b.synopsis}</p>
<div class="dates">
  <span>Written <strong>{period(b)}</strong></span>
  <span>First published <strong>{year(b.firstPublished)}</strong></span>
  {#if b.translationId}<span>
      Translation <strong>{year(b.translationYear)}</strong>{[b.translator, b.language].filter(Boolean).join(' · ')}
    </span>{/if}
  <span>Edition <strong>{year(b.editionYear)}</strong></span>
</div>
<h3>Copies and editions</h3>
{#each related as other (other.id)}
  <button onclick={() => show(other)}>
    {other.format} · {other.translator ?? 'Original'} · {year(other.editionYear)} · {other.spot}
    {other.status}
  </button>
{/each}
<div class="bar">
  <button onclick={() => edit(another(b, 'copy'))}>Add copy</button>
  <button onclick={() => edit(another(b, 'edition'))}>New edition</button>
  <button onclick={() => edit(another(b, 'translation'))}>New translation</button>
</div>
<h3>Reading notes</h3>
<p>{b.notes}</p>
{#each notes as note (note.id)}
  <article>
    <strong>{note.locator}</strong>
    <blockquote>{note.passage}</blockquote>
    <p>{note.handwriting}</p>
  </article>
{/each}
<details>
  <summary>Add a passage or margin note</summary>
  {#if !proposal}<Scan margin bind:pending {review} />{/if}
  <label>Page or chapter<input bind:value={locator} /></label>
  <label>Printed passage<textarea bind:value={passage}></textarea></label>
  <label>Handwriting or note<textarea bind:value={handwriting}></textarea></label>
  <button disabled={busy || !(passage.trim() || handwriting.trim())} onclick={annotate}>Save annotation</button>
</details>
{#if error}<p role="alert">{error}</p>{/if}
