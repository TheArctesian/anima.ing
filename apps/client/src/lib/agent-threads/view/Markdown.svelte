<script lang="ts">
  import { pan } from './markdown/pan';
  import { markdownBlocks } from './markdown';
  import InlineText from './markdown/InlineText.svelte';
  import MarkdownTable from './markdown/MarkdownTable.svelte';

  interface Props {
    /** Text of a session. It is not trusted: each part is drawn as text. */
    text: string;
  }

  const { text }: Props = $props();
  const blocks = $derived(markdownBlocks(text));
</script>

<!-- A reply or a prompt as Markdown (THR-019): each block is an element of this page with the text of the session inside
     it as text. Nothing of the session is ever set as markup. -->
<div class="markdown">
  {#each blocks as block, index (index)}
    {#if block.kind === 'code'}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the keyboard can reach and pan the scroll container) -->
      <pre tabindex="0" role="group" aria-label="Code" data-own-keys onkeydown={pan}
        data-language={block.language === '' ? undefined : block.language}><code>{block.text}</code></pre>
    {:else if block.kind === 'heading'}
      <p class="heading" role="heading" aria-level={Math.min(block.level + 2, 6)}><InlineText parts={block.inline} /></p>
    {:else if block.kind === 'list'}
      <svelte:element this={block.ordered ? 'ol' : 'ul'}>
        {#each block.items as item, at (at)}<li><InlineText parts={item} /></li>{/each}
      </svelte:element>
    {:else if block.kind === 'table'}
      <MarkdownTable table={block} />
    {:else}
      <p><InlineText parts={block.inline} /></p>
    {/if}
  {/each}
</div>

<style>
  .markdown {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-inline-size: 0;
    line-height: var(--leading-normal);
  }

  p {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .heading {
    font-weight: var(--weight-medium);
  }

  ul,
  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding-inline-start: var(--space-5);
  }

  li {
    overflow-wrap: anywhere;
  }

  pre {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    overflow-x: auto;
  }

  pre:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  pre code {
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }
</style>
