<script lang="ts">
  import { onMount } from 'svelte';
  import { fromLookup } from './art/images';
  import { coverFiles, resume } from './api';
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
  let retain = $state(false);
  let preview = $state('');
  let busy = $state(false);
  let error = $state('');
  let restored = $state('');
  $effect(() => {
    const batch = pending[0]?.batchId;
    if (!batch || preview || margin || !pending[0].bounds.length) return;
    let active = true;
    let url = '';
    async function recover() {
      if (!hub.attachment) return;
      const files = await hub.request(coverFiles, { owner: 'library_scan:' + batch });
      if (!files.ok) return;
      const f = files.value.attachments.find(
        (f) => f.name === 'shelf.jpg' && f.mediaType === 'image/jpeg' && f.key === 'library' && f.size <= 800000,
      );
      if (!f) return;
      const blob = await hub.attachment({ id: f.id });
      if (!active) return;
      url = URL.createObjectURL(blob);
      restored = url;
    }
    void recover().catch(() => {
      /* Text remains available without Files. */
    });
    return () => {
      active = false;
      restored = '';
      if (url) URL.revokeObjectURL(url);
    };
  });
  onMount(() => {
    if (margin || pending.length) return;
    void hub.request(resume, {}).then((result) => {
      if (!result.ok || pending.length || preview || busy) return;
      pending = result.value.extractionProposals
        .filter((r) => r.owner.startsWith('library_scan:') && ['library_cover', 'library_shelf'].includes(r.form))
        .map((r) => ({
          batchId: r.owner.slice('library_scan:'.length),
          proposalId: r.id,
          bounds:
            r.fields
              .find((f) => f.name === 'bounds')
              ?.value.match(/\d+/g)
              ?.map(Number) ?? [],
          fields: r.fields.filter((f) => f.name !== 'bounds'),
        }));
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
    if (pending.length && !margin && kind === 'shelf' && retain && hub.attachment) {
      busy = true;
      try {
        await hub.attachment({
          file: fromLookup(preview.split(',')[1]),
          key: 'library',
          name: 'shelf.jpg',
          owner: 'library_scan:' + pending[0].batchId,
        });
      } catch {
        error = 'Could not save this photo. You can still review each book.';
      } finally {
        busy = false;
      }
    }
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
  <p>
    The hub sends the photo to its local Ollama model. It keeps the proposed text and positions, and discards the image unless you
    choose to save a shelf photo.
  </p>
  <div class="bar">
    {#if !margin}<select disabled={busy} aria-label="Photo type" bind:value={kind}>
        <option value="cover">One cover</option><option value="shelf">Row of spines</option>
      </select>{/if}
    {#if !margin && kind === 'shelf' && hub.attachment}<label>
        <input type="checkbox" bind:checked={retain} disabled={busy} />Save this photo in Files for locating books
      </label>{/if}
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
{#if preview || restored}
  <div class="photograph">
    <img src={preview || restored} alt="Selected for review" />
    {#each pending as row, i (row.proposalId)}
      {#if row.batchId === pending[0].batchId && row.bounds.length === 4}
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
        </button>{/if}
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
