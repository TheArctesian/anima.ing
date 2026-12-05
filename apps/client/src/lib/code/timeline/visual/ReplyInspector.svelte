<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import RegionCrop from './crop/RegionCrop.svelte';
  import type { CroppedRegion } from './crop/region';
  import type { ReplyInspection } from './selection';

  const { opened, onClose }: { opened: ReplyInspection; onClose: () => void } = $props();
  let side = $state(untrack(() => opened.side));
  let large = $state(false);
  let broken = $state(false);
  let cropping = $state(false);
  let cropTrigger: HTMLButtonElement | undefined = $state();
  let notice = $state('');
  let heading: HTMLHeadingElement | undefined = $state();
  const image = $derived(opened.comparison[side]);

  onMount(() => { heading?.focus(); });

  function show(which: 'before' | 'after'): void {
    cropping = false;
    side = which;
    broken = false;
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
    if (host?.onSelection === undefined || broken) return false;
    const selected = host.onSelection({
      kind: 'reply-image',
      label: `${side === 'before' ? 'Before' : 'After'} image${crop === undefined ? '' : ' region'}`,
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
<section class="inspector" aria-label="Image comparison inspector" onkeydown={escape}>
  <header>
    <h2 tabindex="-1" bind:this={heading}>Image comparison</h2>
    <FormButton size="sm" onclick={onClose}>Close comparison</FormButton>
  </header>
  <div class="controls">
    <FormButton size="sm" aria-pressed={side === 'before'} onclick={() => show('before')}>Before</FormButton>
    <FormButton size="sm" aria-pressed={side === 'after'} onclick={() => show('after')}>After</FormButton>
    <FormButton size="sm" disabled={broken || cropping} onclick={() => (large = !large)}>{large ? 'Fit image' : 'Zoom in'}</FormButton>
    {#if opened.selection?.onSelection !== undefined}
      <FormButton size="sm" disabled={broken || cropping} onclick={() => offer()}>Add image to draft</FormButton>
      <FormButton size="sm" disabled={broken} aria-expanded={cropping} onclick={(event) => {
        cropTrigger = event.currentTarget;
        if (cropping) stopCropping();
        else { notice = ''; cropping = true; }
      }}>Select region</FormButton>
    {/if}
  </div>
  {#if cropping}
    <RegionCrop {image} onCrop={offer} onCancel={stopCropping} />
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="viewport" class:large tabindex="0" role="region" aria-label="Enlarged image" data-own-keys>
      {#if broken}
        <Markdown text={opened.comparison.fallback} />
      {:else}
        {#key side}
          <img src={image.src} alt={image.alt} width={image.width} height={image.height} onerror={() => (broken = true)} />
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

  img {
    display: block;
    inline-size: 100%;
    block-size: auto;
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
