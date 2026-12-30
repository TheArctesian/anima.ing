<script lang="ts">
  import { chronology, period, year, type Book } from '../catalogue';
  let { results, show }: { results: Book[]; show: (b: Book) => void } = $props();
</script>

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

<style>
  .chronology {
    container-type: inline-size;
  }
  .chronology button {
    display: grid;
    width: 100%;
    grid-template-columns: minmax(5rem, 16%) minmax(6rem, 22%) 1fr;
    gap: var(--space-2);
    padding: var(--space-4) var(--space-2);
    text-align: left;
    border: none;
    border-bottom: var(--border-thin) solid var(--border-subtle);
  }
  .chronology strong {
    color: var(--accent);
  }
  .chronology span:first-of-type {
    color: var(--text-secondary);
  }

  @container (max-inline-size: 22rem) {
    .chronology button {
      grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    }
    .chronology span:last-child {
      grid-column: 1 / -1;
    }
  }
</style>
