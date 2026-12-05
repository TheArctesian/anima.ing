<script lang="ts">
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import ReplyThumbnails from './ReplyThumbnails.svelte';
  import type { ImageReply } from './images';
  import type { VisualReply } from './selection';

  const { presentation, visual }: { presentation: ImageReply; visual: VisualReply } = $props();
  let broken = $state.raw<ImageReply | null>(null);
  const name = $derived(presentation.kind === 'images' && presentation.format === 'comparison' ? 'Before and after'
    : presentation.kind === 'images' && presentation.format === 'gallery' ? 'Image gallery' : 'Image reply');

  function enlarge(imageIndex: number, trigger: HTMLButtonElement): void {
    if (presentation.kind !== 'images') return;
    visual.inspect({ kind: 'image', presentation, imageIndex, trigger, reply: visual.reply, selection: visual.selection });
  }
</script>

{#if presentation.kind === 'waiting'}
  <p class="note">Preparing visual reply…</p>
{:else if presentation.kind === 'unavailable' || broken === presentation}
  {#if presentation.fallback === ''}<p class="note">Visual reply unavailable.</p>
  {:else}<Markdown text={presentation.fallback} />{/if}
{:else}
  <figure aria-label={name}>
    <ReplyThumbnails {presentation} onSelect={enlarge} onBroken={() => (broken = presentation)} />
    <figcaption><Markdown text={presentation.fallback} /></figcaption>
  </figure>
{/if}

<style>
  figure {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    min-inline-size: 0;
  }

  .note {
    margin: 0;
    color: var(--code-quiet-text);
  }
</style>
