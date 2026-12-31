<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { regions, correct } from '../imports/api';
  import { coverFiles } from '../api';
  import type { Book } from '../catalogue';
  let { book }: { book: Book } = $props();
  const hub = useHub();
  interface Photo {
    url: string;
    box: number[];
    moved: boolean;
    batchId: string;
    ordinal: number;
    captured: string;
    previous: number[];
  }
  let photos = $state<Photo[]>([]);
  let message = $state('');
  let busy = $state(false);
  async function save(photo: Photo) {
    busy = true;
    const { batchId, ordinal, box, previous } = photo;
    const result = await hub.request(correct, { input: { batchId, ordinal, bounds: box, previous, copyId: book.id } });
    if (result.ok) photo.previous = [...box];
    message = result.ok ? 'Position saved.' : result.error.message;
    busy = false;
  }
  $effect(() => {
    let active = true;
    const urls: string[] = [];
    const copyId = book.id;
    async function load() {
      if (!hub.attachment) return;
      const result = await hub.request(regions, { copyId });
      if (!result.ok) return;
      for (const row of result.value.libraryRegions) {
        if (!active) return;
        const files = await hub.request(coverFiles, { owner: 'library_scan:' + row.batchId });
        if (!files.ok) continue;
        const file = files.value.attachments.find(
          (f) => f.name === 'shelf.jpg' && f.key === 'library' && f.mediaType === 'image/jpeg' && f.size <= 800000,
        );
        if (!file) continue;
        const blob = await hub.attachment({ id: file.id });
        if (!active) return;
        const url = URL.createObjectURL(blob);
        urls.push(url);
        photos.push({ ...row, url, previous: [...row.bounds], box: row.bounds, moved: book.placeId !== row.placeId });
      }
    }
    void load().catch(() => {
      /* Files may be offline. */
    });
    return () => {
      active = false;
      urls.forEach((url) => URL.revokeObjectURL(url));
    };
  });
</script>

{#each photos as photo (photo.url)}
  {@const box = photo.box}
  <details>
    <summary>{photo.moved ? 'Previous shelf' : 'Find on shelf'} · {new Date(photo.captured).toLocaleDateString()}</summary>
    <div class="photograph">
      <img src={photo.url} alt="Shelf at the time of scanning" />
      <span
        class="region"
        style:left={box[0] / 10 + '%'}
        style:top={box[1] / 10 + '%'}
        style:width={(box[2] - box[0]) / 10 + '%'}
        style:height={(box[3] - box[1]) / 10 + '%'}
      ></span>
    </div>
    <details>
      <summary>Adjust spine boundary</summary>
      {#each ['Left', 'Top', 'Right', 'Bottom'] as label, i (label)}
        <label>{label}<input type="range" min="0" max="1000" bind:value={box[i]} disabled={busy} /></label>
      {/each}
      <button onclick={() => save(photo)} disabled={busy || box[0] >= box[2] || box[1] >= box[3]}>Save position</button>
      <button onclick={() => (photo.box = [...photo.previous])} disabled={busy}>Reset</button>
      <p role="status">{message}</p>
    </details>
  </details>
{/each}

<style>
  /* The details text preserves whitespace. An extra line below the image would stretch the spine coordinates. */
  .photograph {
    white-space: normal;
  }

  .region {
    position: absolute;
    pointer-events: none;
    outline: var(--border-focus) solid var(--accent);
    box-shadow: inset 0 0 0 var(--border-thin) var(--on-accent);
  }
</style>
