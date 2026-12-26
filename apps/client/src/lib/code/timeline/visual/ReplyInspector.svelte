<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ReplyThumbnails from './ReplyThumbnails.svelte';
  import RegionCrop from './crop/RegionCrop.svelte';
  import type { CroppedRegion } from './crop/region';
  import type { ImageInspection } from './selection';

  const { opened, onClose }: { opened: ImageInspection; onClose: () => void } = $props();
  let index = $state(untrack(() => opened.imageIndex));
  let large = $state(false);
  let preview = $state<'loading' | 'ready' | 'broken'>('loading');
  let cropping = $state(false);
  let cropTrigger: HTMLButtonElement | undefined = $state();
  let notice = $state('');
  let heading: HTMLHeadingElement | undefined = $state();
  const presentation = $derived(opened.presentation);
  const image = $derived(presentation.images[index] ?? presentation.images[0]);
  const label = $derived(presentation.format === 'comparison' ? (index === 0 ? 'Before image' : 'After image') : image.alt);
  const headingText = $derived(presentation.format === 'comparison' ? 'Image comparison'
    : presentation.format === 'gallery' ? 'Image gallery' : 'Image preview');
  const closeText = $derived(presentation.format === 'comparison' ? 'Close comparison'
    : presentation.format === 'gallery' ? 'Close gallery' : 'Close image');

  onMount(() => { heading?.focus(); });

  function show(next: number): void {
    if (next === index) return;
    cropping = false;
    index = next;
    preview = 'loading';
    notice = '';
  }

  function stopCropping(): void {
    cropping = false;
    cropTrigger?.focus();
  }

  function escape(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    if (cropping) stopCropping();
    else onClose();
  }

  function offer(crop?: CroppedRegion): boolean {
    const host = opened.selection;
    if (host?.onSelection === undefined || preview !== 'ready') return false;
    const selected = host.onSelection({
      kind: 'reply-image',
      label: `${label}${crop === undefined ? '' : ' region'}`,
      image: { mime: 'image/png', dataUrl: crop?.dataUrl ?? image.src },
      ...(crop === undefined ? {} : { region: crop.region }),
      source: { thread: host.thread, reply: opened.reply },
    });
    if (selected && crop !== undefined) stopCropping();
    if (selected || crop === undefined) notice = selected ? 'Image added to draft.' : 'Could not add this image to the draft.';
    return selected;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape closes only while focus is within the inspector.) -->
<section class="inspector" aria-label={`${headingText} inspector`} onkeydown={escape}>
  <header>
    <h2 tabindex="-1" bind:this={heading}>{headingText}</h2>
    <FormButton size="sm" onclick={onClose}>{closeText}</FormButton>
  </header>
  <div class="controls">
    {#if presentation.format === 'comparison'}
      <FormButton size="sm" aria-pressed={index === 0} onclick={() => show(0)}>Before</FormButton>
      <FormButton size="sm" aria-pressed={index === 1} onclick={() => show(1)}>After</FormButton>
    {/if}
    <FormButton size="sm" disabled={preview !== 'ready' || cropping} onclick={() => (large = !large)}>{large ? 'Fit image' : 'Zoom in'}</FormButton>
    {#if opened.selection?.onSelection !== undefined}
      <FormButton size="sm" disabled={preview !== 'ready' || cropping} onclick={() => offer()}>Add image to draft</FormButton>
      <FormButton size="sm" disabled={preview !== 'ready'} aria-expanded={cropping} onclick={(event) => {
        cropTrigger = event.currentTarget;
        if (cropping) stopCropping();
        else { notice = ''; cropping = true; }
      }}>Select region</FormButton>
    {/if}
  </div>
  {#if presentation.format === 'gallery' && !cropping}
    <ReplyThumbnails {presentation} selected={index} onSelect={show} />
  {/if}
  {#if cropping}
    <RegionCrop {image} onCrop={offer} onCancel={stopCropping} />
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="viewport" class:large tabindex="0" role="region" aria-label="Enlarged image" aria-busy={preview === 'loading'} data-own-keys>
      <p role="status">{#if preview === 'broken'}Image preview unavailable.{/if}</p>
      {#if preview === 'broken'}
        <Markdown text={presentation.fallback} />
      {:else}
        {#key index}
          <img src={image.src} alt={image.alt} width={image.width} height={image.height} onerror={() => (preview = 'broken')} onload={() => (preview = 'ready')} />
        {/key}
      {/if}
    </div>
  {/if}
  {#if notice !== ''}<p role="status">{notice}</p>{/if}
</section>

<style>
  .inspector {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    min-block-size: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-raised);
    overflow: auto;
  }

  header,
  .controls {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  header {
    justify-content: space-between;
  }

  h2,
  p {
    margin: 0;
    font-size: var(--code-text-body);
  }

  h2 {
    font-weight: var(--weight-medium);
  }

  .viewport {
    flex: 1 1 0px;
    min-block-size: 5rem;
    overflow: auto;
    padding: var(--space-2);
    background: var(--surface-sunken);
    border-radius: var(--radius-md);
  }

  .viewport > p:not(:empty) {
    margin-block-end: var(--space-2);
    font-weight: var(--weight-medium);
  }

  img {
    display: block;
    inline-size: 100%;
    block-size: auto;
  }

  .viewport:not(.large) img {
    max-block-size: 100%;
    object-fit: contain;
  }

  .large img {
    inline-size: 200%;
    max-inline-size: none;
  }

  :is(h2, .viewport):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }
</style>
