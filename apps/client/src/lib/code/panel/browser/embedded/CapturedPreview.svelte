<script lang="ts">
  import { MOST_IMAGE_BYTES } from '$lib/agent-threads/live/attachments';
  import RegionCrop from '../../../timeline/visual/crop/RegionCrop.svelte';
  import type { CroppedRegion } from '../../../timeline/visual/crop/region';
  import type { ReplyImage } from '../../../timeline/visual/images';
  import { onMount } from 'svelte';
  import type { LocalCapture } from './capture';
  import { suggestRegion } from './element';
  import type { PreviewCapture, PreviewRecipient, SendPreview } from '../../../composer/context/preview-evidence';

  const { tabId, thread, capture, capturedSide, sideThread, onAdd, onCancel }: {
    tabId: string;
    thread: string;
    capture: LocalCapture;
    capturedSide: string | undefined;
    sideThread: string | undefined;
    onAdd: SendPreview;
    onCancel: () => void;
  } = $props();

  let image = $state<string>();
  let fullImage = $state<ReplyImage>();
  let cropping = $state(false);
  let region = $state<CroppedRegion>();
  let note = $state('');
  let failed = $state(false);
  const capturedAt = performance.now();
  const sideChanged = $derived(capturedSide !== sideThread);

  function suggest(x: number, y: number, width: number, height: number) {
    const ticket = capture.pickTicket;
    if (ticket === undefined || performance.now() - capturedAt > 30_000) {
      throw new Error('Take a new capture to pick an element.');
    }
    return suggestRegion(tabId, { url: capture.provenance.url, ticket }, { x, y }, { width, height });
  }

  onMount(() => {
    const url = URL.createObjectURL(capture.file);
    image = url;
    return () => URL.revokeObjectURL(url);
  });

  function add(recipient: PreviewRecipient): void {
    const evidence = region === undefined ? capture : cropEvidence(region);
    failed = !onAdd(evidence, note.trim(), recipient);
    if (!failed) onCancel();
  }
  function cropEvidence(chosen: CroppedRegion): PreviewCapture {
    const png = chosen.dataUrl.slice('data:image/png;base64,'.length);
    const bytes = Uint8Array.from(atob(png), (value) => value.charCodeAt(0));
    return {
      file: new File([bytes], 'Local preview region.png', { type: 'image/png' }),
      provenance: { ...capture.provenance, region: chosen.region },
    };
  }

  function readSize(event: Event): void {
    if (image === undefined || fullImage !== undefined || region !== undefined || !(event.currentTarget instanceof HTMLImageElement)) return;
    const { naturalWidth, naturalHeight } = event.currentTarget;
    fullImage = { src: image, alt: 'Captured local preview', width: naturalWidth, height: naturalHeight };
  }

  function useRegion(chosen: CroppedRegion): boolean {
    region = chosen;
    cropping = false;
    return true;
  }
</script>

<div class="capture">
  {#if cropping && fullImage !== undefined}
    <RegionCrop image={fullImage} onCrop={useRegion} onCancel={() => (cropping = false)} actionLabel="Use selected region" maxPngBytes={MOST_IMAGE_BYTES} onSuggest={capture.pickTicket === undefined ? undefined : suggest} />
  {:else}
  {#if image !== undefined}<img src={region?.dataUrl ?? image} alt="Captured local preview" onload={readSize} />{/if}
  <p>{capture.provenance.url} · {capture.provenance.width} × {capture.provenance.height}</p>
  {#if fullImage !== undefined}
    <div class="actions">
      <button type="button" onclick={() => (cropping = true)}>Select region</button>
      {#if region !== undefined}<button type="button" onclick={() => (region = undefined)}>Use full image</button>{/if}
    </div>
  {/if}
  <label>Note <input type="text" maxlength="500" bind:value={note} /></label>
  <div class="actions">
    <button type="button" onclick={() => add({ kind: 'main', thread })}>Add to Code draft</button>
    {#if capturedSide !== undefined && !sideChanged}
      <button type="button" onclick={() => add({ kind: 'side', thread: capturedSide })}>Add to Side Chat draft</button>
    {/if}
    <button type="button" onclick={onCancel}>Cancel</button>
  </div>
  {#if sideChanged}<p role="status">Side Chat changed. Take a new capture to use that draft.</p>{/if}
  {#if failed}<p role="alert">This draft could not accept the capture. Check the thread and its attachment support.</p>{/if}
  {/if}
</div>

<style>
  .capture { display: grid; gap: var(--space-2); align-content: start; block-size: 100%; overflow: auto; padding: var(--space-2); }
  img { display: block; max-inline-size: 100%; max-block-size: 12rem; object-fit: contain; }
  p { margin: 0; overflow-wrap: anywhere; font-size: var(--code-text-meta); color: var(--text-secondary); }
  label, .actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  button, input { background: var(--surface-raised); color: var(--text); border: var(--border-thin) solid var(--code-line); border-radius: var(--radius-md); padding: var(--space-1) var(--space-2); }
</style>
