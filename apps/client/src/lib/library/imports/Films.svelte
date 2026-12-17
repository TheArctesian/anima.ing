<script lang="ts">
  import Diary from './Diary.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import type { LibraryFilmsQuery, LibraryFilmInput } from '$lib/hub/generated/graphql';
  import type { Shelf } from '../catalogue';
  import { films, film } from './api';
  let { shelves }: { shelves: Shelf[] } = $props();
  const hub = useHub();
  let list = $state<LibraryFilmsQuery['libraryFilms']>([]);
  let edit = $state<LibraryFilmInput>();
  let busy = $state(false);
  let error = $state('');
  async function refresh() {
    const result = await hub.request(films, {});
    if (!result.ok) error = result.error.message;
    else list = result.value.libraryFilms;
  }
  onMount(() => {
    void refresh();
  });
  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!edit || busy) return;
    busy = true;
    const input = { ...edit, placeId: edit.format === 'digital' ? null : edit.placeId || null, watched: edit.watched || null };
    const result = await hub.request(film, { input });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    edit = undefined;
    error = '';
    await refresh();
  }
</script>

<div class="bar">
  <button class="primary" onclick={() => (edit = { id: crypto.randomUUID(), title: '', revision: 0, format: 'digital' })}>
    Add film
  </button>
  <button onclick={refresh}>Refresh</button>
</div>
<div hidden={!!edit}><Diary {list} choose={(input) => (edit = input)} /></div>
{#if edit}
  <form onsubmit={save}>
    <fieldset>
      <legend>Film</legend>
      <label>Title<input bind:value={edit.title} required /></label>
      <label>Release year<input type="number" min="1" max="9999" bind:value={edit.released} /></label>
      <label>
        Format<select bind:value={edit.format}>
          <option value="digital">Digital</option><option value="dvd">DVD</option><option value="bluray">Blu-ray</option>
        </select>
      </label>
      {#if edit.format !== 'digital'}
        <label>
          Place<select bind:value={edit.placeId}>
            <option value="">Unknown</option>
            {#each shelves as place (place.id)}<option value={place.id}>{place.title}</option>{/each}
          </select>
        </label>
      {/if}
      <label>Add a viewing date<input type="date" bind:value={edit.watched} /></label>
    </fieldset>
    <button disabled={busy}>Save film</button><button type="button" onclick={() => (edit = undefined)}>Cancel</button>
  </form>
{/if}
{#if error}<p role="alert">{error}</p>{/if}
{#each list as item (item.id)}
  <article>
    <h3>{item.title} {item.released ?? ''}</h3>
    <p>{item.format} {shelves.find((s) => s.id === item.placeId)?.title ?? ''}</p>
    <p>{item.watched.length ? 'Watched ' + item.watched.join(' · ') : 'No viewing recorded'}</p>
    <button onclick={() => (edit = { ...item, watched: null })}>Edit or record another viewing</button>
  </article>
{:else}<p>Add a film to track viewings. Letterboxd updates films that match by title and release year.</p>{/each}
