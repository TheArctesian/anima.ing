<script lang="ts">
  import type { Book, Shelf } from '../catalogue';
  let {
    books,
    shelves,
    found,
    choose,
    proposal,
  }: { books: Book[]; shelves: Shelf[]; found: Book; choose: (b: Book) => void; proposal?: string } = $props();
</script>

{#each books.filter((v) => v.editionId === found.editionId) as existing (existing.id)}
  <button type="button" onclick={() => choose(existing)}>
    {proposal ? 'Use existing copy' : 'Open existing copy'} · {existing.format}
    {shelves.find((s) => s.id === existing.placeId)?.title ?? ''}
    {existing.spot}
  </button>
{/each}
