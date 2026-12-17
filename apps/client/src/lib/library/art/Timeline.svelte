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
