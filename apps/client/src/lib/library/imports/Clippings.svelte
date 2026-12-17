<script lang="ts">
  import { clippings } from './clippings';
  let { choose }: { choose: (page: string, passage: string, note: string) => void } = $props();
  let entries = $state<ReturnType<typeof clippings>>([]);
  let message = $state('');
  async function load(file?: File) {
    if (!file) return;
    entries = [];
    message = '';
    try {
      if (file.size > 10000000) throw new Error('Choose a file under 10 MB.');
      entries = clippings(await file.text());
      if (!entries.length) message = 'No English highlights or notes found.';
    } catch (e) {
      message = String(e);
    }
  }
</script>

<details>
  <summary>Import a Kindle clipping</summary>
  <label>My Clippings.txt<input type="file" accept=".txt" onchange={(e) => load(e.currentTarget.files?.[0])} /></label>
  {#if message}<p role="status">{message}</p>{/if}
  {#each entries as e, i (i)}
    <article>
      <strong>{e.source}</strong>
      <p>{e.location} · {e.text}</p>
      <button onclick={() => choose(e.location, e.note ? '' : e.text, e.note ? e.text : '')}>Review for this copy</button>
    </article>
  {/each}
</details>
