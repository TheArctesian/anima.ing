<script lang="ts">
  import Markdown from '$lib/agent-threads/view/Markdown.svelte';
  import type { Comparison } from './reply';
  import type { VisualReply } from './selection';

  const { comparison, visual }: { comparison: Comparison; visual: VisualReply } = $props();
  let broken = $state(false);
</script>

{#if comparison.kind === 'waiting'}
  <p class="note">Preparing visual reply…</p>
{:else if comparison.kind === 'unavailable' || broken}
  {#if comparison.fallback === ''}<p class="note">Visual reply unavailable.</p>
  {:else}<Markdown text={comparison.fallback} />{/if}
{:else}
  <figure aria-label="Before and after">
    <div class="images">
      {#each ['before', 'after'] as side (side)}
        {@const selected = side === 'before' ? comparison.before : comparison.after}
        <button
          type="button"
          aria-label={side === 'before' ? 'Enlarge before image' : 'Enlarge after image'}
          onclick={(event) => {
            visual.inspect({ comparison, side: side === 'before' ? 'before' : 'after', trigger: event.currentTarget, reply: visual.reply, selection: visual.selection });
          }}
        >
          <span>{side === 'before' ? 'Before' : 'After'}</span>
          <img src={selected.src} alt={selected.alt} width={selected.width} height={selected.height} onerror={() => (broken = true)} />
        </button>
      {/each}
    </div>
    <figcaption><Markdown text={comparison.fallback} /></figcaption>
  </figure>
{/if}

<style>
  figure {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    min-inline-size: 0;
  }

  .images {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
  }

  button {
    display: grid;
    gap: var(--space-2);
    align-content: start;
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
  }

  img {
    display: block;
    inline-size: 100%;
    block-size: auto;
    max-block-size: 12rem;
    object-fit: contain;
  }

  .note {
    margin: 0;
    color: var(--code-quiet-text);
  }
</style>
