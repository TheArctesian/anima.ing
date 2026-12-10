<script lang="ts">
  import { untrack } from 'svelte';
  import type { ReplyImages } from './images';

  interface Props {
    presentation: ReplyImages;
    selected?: number;
    onSelect: (index: number, trigger: HTMLButtonElement) => void;
    onBroken?: () => void;
  }

  const { presentation, selected, onSelect, onBroken }: Props = $props();
  let focused = $state(untrack(() => selected ?? 0));
  const strip = $derived(selected !== undefined);

  function arrow(event: KeyboardEvent, index: number): void {
    const length = presentation.images.length;
    let next: number;
    switch (event.key) {
      case 'ArrowRight': next = (index + 1) % length; break;
      case 'ArrowLeft': next = (index + length - 1) % length; break;
      case 'Home': next = 0; break;
      case 'End': next = length - 1; break;
      default: return;
    }
    if (length === 1) return;
    const list = (event.currentTarget as HTMLButtonElement).parentElement;
    event.preventDefault();
    list?.querySelectorAll('button')[next]?.focus();
  }
</script>

<div class="images" class:strip class:single={presentation.format === 'single'} role={presentation.format === 'gallery' ? 'toolbar' : 'group'} aria-label="Image thumbnails" data-own-keys>
  {#each presentation.images as image, index (index)}
    {@const side = index === 0 ? 'Before' : 'After'}
    {@const compare = presentation.format === 'comparison'}
    {@const label = compare ? `Enlarge ${side.toLowerCase()} image` : `${strip ? 'Show' : 'Enlarge'} ${image.alt}`}
    <button type="button" aria-label={label} aria-pressed={strip ? selected === index : undefined}
      tabindex={compare || index === focused || (focused >= presentation.images.length && index === 0) ? 0 : -1}
      onclick={(event) => onSelect(index, event.currentTarget)}
      onkeydown={(event) => arrow(event, index)} onfocus={() => (focused = index)}>
      {#if compare}<span>{side}</span>{/if}
      <img src={image.src} alt={image.alt} width={image.width} height={image.height} loading={strip ? undefined : 'lazy'} onerror={onBroken} />
    </button>
  {/each}
</div>

<style>
  .images {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
  }

  .single {
    grid-template-columns: minmax(0, 1fr);
  }

  .strip {
    display: flex;
    overflow-x: auto;
    padding: var(--space-1);
  }

  button {
    display: grid;
    gap: var(--space-2);
    align-content: start;
    min-inline-size: 0;
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: zoom-in;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .strip button {
    flex: 0 0 var(--space-16);
    padding: var(--space-1);
    cursor: pointer;
  }

  .strip button[aria-pressed='true'] {
    border-color: var(--focus-ring);
  }

  img {
    display: block;
    inline-size: 100%;
    block-size: auto;
    max-block-size: 12rem;
    object-fit: contain;
  }

  .strip img {
    max-block-size: var(--space-10);
  }
</style>
