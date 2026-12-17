<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { search } from '../imports/api';
  import type { LibrarySearchQuery } from '$lib/hub/generated/graphql';
  import type { Book } from '../catalogue';
  let { books, show }: { books: Book[]; show: (book: Book) => void } = $props();
  const hub = useHub();
  let model = $state('gemma4:26b');
  let query = $state('');
  let busy = $state(false);
  let message = $state('');
  let hits = $state<LibrarySearchQuery['librarySearch']>([]);
  async function run(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    message = '';
    hits = [];
    const result = await hub.request(search, { query, model }, 300000);
    busy = false;
    if (!result.ok) {
      message = result.error.message;
      return;
    }
    hits = result.value.librarySearch;
    if (!hits.length) message = 'No matching passages or books.';
  }
</script>

<details>
  <summary>Search by idea</summary>
  <p>Rank the collection with a local model on the hub. Results quote saved text.</p>
  <form class="bar" onsubmit={run}>
    <input type="search" aria-label="Concept" placeholder="e.g. ethics of friendship" bind:value={query} required maxlength="400" />
    <label>Local model<input bind:value={model} required /></label>
    <button class="primary" disabled={busy}>{busy ? 'Reading…' : 'Search by meaning'}</button>
  </form>
  {#if message}<p role="status">{message}</p>{/if}
  {#each hits as hit, i (i)}
    {@const book = books.find((b) => b.id === hit.copyId)}
    {#if book}<article>
        <button onclick={() => show(book)}>{book.title} {hit.locator}</button>
        <p>{hit.excerpt}</p>
      </article>{/if}
  {/each}
</details>
