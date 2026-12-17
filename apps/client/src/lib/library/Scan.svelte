<script lang="ts">
  import { onMount } from 'svelte';
  import { resume } from './api';
  import { useHub } from '$lib/hub/context';
  import { scanBooks, discard } from './api';
  import { field, type Candidate } from './catalogue';
  let {
    pending = $bindable(),
    review,
    margin = false,
  }: {
    pending: Candidate[];
    review: (row: Candidate) => void;
    margin?: boolean;
  } = $props();
  const hub = useHub();
  let model = $state('gemma4:26b');
  let kind = $state('cover');
  let preview = $state('');
  let busy = $state(false);
  let error = $state('');
  onMount(() => {
    if (margin || pending.length) return;
    void hub.request(resume, {}).then((result) => {
      if (!result.ok || pending.length || preview || busy) return;
      pending = result.value.extractionProposals
        .filter((r) => r.owner.startsWith('library_scan:') && ['library_cover', 'library_shelf'].includes(r.form))
        .map((r) => ({ proposalId: r.id, bounds: [], fields: r.fields }));
    });
  });
  async function photo(file?: File) {
    if (!file) return;
    preview = error = '';
    busy = true;
    try {
      const bitmap = await createImageBitmap(file);
      const canvas = document.createElement('canvas');
      const scale = Math.min(1, 1920 / Math.max(bitmap.width, bitmap.height));
      canvas.width = bitmap.width * scale;
      canvas.height = bitmap.height * scale;
      const context = canvas.getContext('2d');
      if (!context) throw new Error('Cannot resize this photo.');
      context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      bitmap.close();
      for (const q of [0.9, 0.75, 0.6, 0.45]) {
        const url = canvas.toDataURL('image/jpeg', q);
        if (url.length <= 900000) {
          preview = url;
          return;
        }
      }
      error = 'Crop the photo and try again.';
    } catch {
      error = 'Select a readable photo.';
    } finally {
      busy = false;
    }
  }
  async function scan() {
    busy = true;
    error = '';
    const result = await hub.request(scanBooks, { model, kind: margin ? 'margin' : kind, image: preview.split(',')[1] }, 135000);
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    pending = result.value.scanLibrary;
    if (!pending.length) error = 'Nothing legible found. Try better light or a closer crop.';
  }
  async function reject(id: string) {
    busy = true;
    const result = await hub.request(discard, { id });
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    pending = pending.filter((r) => r.proposalId !== id);
  }
</script>

{#if !pending.length}
  <p>The hub sends the photo to its local Ollama model. It keeps the proposed text and positions, and discards the image.</p>
  <div class="bar">
    {#if !margin}<select aria-label="Photo type" bind:value={kind}>
        <option value="cover">One cover</option><option value="shelf">Row of spines</option>
      </select>{/if}
    <label>Vision model<input bind:value={model} /></label>
    <label>
      Take photo<input
        type="file"
        accept="image/*"
        capture="environment"
        disabled={busy}
        onchange={(e) => photo(e.currentTarget.files?.[0])}
      />
    </label>
    <label>
      Choose photo<input type="file" accept="image/*" disabled={busy} onchange={(e) => photo(e.currentTarget.files?.[0])} />
    </label>
    <button class="primary" disabled={!preview || busy || !model} onclick={scan}>{busy ? 'Processing…' : 'Read photo'}</button>
  </div>
{/if}
{#if error}<p role="alert">{error}</p>{/if}
{#if preview}
  <div class="photograph">
    <img src={preview} alt="Selected for review" />
    {#each pending as row, i (row.proposalId)}
      {@const box = row.bounds}
      <button
        aria-label={'Review ' + (i + 1)}
        style:left={box[0] / 10 + '%'}
        style:top={box[1] / 10 + '%'}
        style:width={(box[2] - box[0]) / 10 + '%'}
        style:height={(box[3] - box[1]) / 10 + '%'}
        onclick={() => review(row)}
      >
        {i + 1}
      </button>
    {/each}
  </div>
{/if}
{#each pending as row, i (row.proposalId)}
  <article>
    <h3>{i + 1} · {margin ? 'Annotation' : field(row, 'title') || 'Unidentified'}</h3>
    {#each row.fields as f (f.name)}
      <p>{f.name} · {f.value} {f.confidence === null ? '' : '(' + Math.round(f.confidence * 100) + '%)'}</p>
    {/each}
    <button disabled={busy} onclick={() => review(row)}>Review</button>
    <button disabled={busy} onclick={() => reject(row.proposalId)}>Discard</button>
  </article>
{/each}
