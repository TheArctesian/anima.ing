<script lang="ts">
  import { markdownBlocks } from '$lib/agent-threads/view/markdown';
  import InlineText from '$lib/agent-threads/view/markdown/InlineText.svelte';
  import MarkdownTable from '$lib/agent-threads/view/markdown/MarkdownTable.svelte';
  import CodeBlock from './CodeBlock.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ImageReply from './visual/ImageReply.svelte';
  import { visualReplies } from './visual/reply';
  import ReplyChart from './visual/chart/ReplyChart.svelte';
  import ReplyDiagram from './visual/diagram/ReplyDiagram.svelte';
  import { addChartPoints, type VisualReply } from './visual/selection';

  interface Props {
    /** Text of a session. It is not trusted: each part is drawn as text, never as markup (THR-019). */
    text: string;
    /** The reply still comes: each new block fades in once (A.5). */
    streaming?: boolean;
    visual?: VisualReply | undefined;
  }

  const { text, streaming = false, visual }: Props = $props();
  const blocks = $derived(markdownBlocks(text));
  const visualBlocks = $derived(visual === undefined ? undefined : visualReplies(blocks, streaming));
  // Only fences rendered as code count. A completed diagram can replace its streaming source.
  const codePositions = $derived.by(() => {
    let position = 0;
    return blocks.map((block, index) => {
      if (block.kind === 'code' && !visualBlocks?.has(index)) position += 1;
      return position;
    });
  });

</script>

<!-- The prose of a reply or a prompt (03 sections A.3 to A.5): Markdown read by the page's own reader, as elements of
     this page with the session's text inside them as text. -->
<div class="prose" class:streaming data-streaming={streaming ? '' : undefined}>
  {#each blocks as block, index (index)}
    {@const entry = visualBlocks?.get(index)}
    {#if entry !== undefined && visual !== undefined}
      {@const reply = visual}
      {#if entry.kind === 'chart'}
        <div class="fresh dataset">
          <ReplyChart chart={entry.chart} onSelection={reply.selection?.onChartSelection === undefined ? undefined : (points) => addChartPoints(reply.reply, reply.selection, points)} />
          <FormButton size="sm" tone="ghost" onclick={(event) => reply.inspect({ kind: 'chart', chart: entry.chart, reply: reply.reply, selection: reply.selection, trigger: event.currentTarget })}>Open chart</FormButton>
        </div>
      {:else if entry.kind === 'diagram'}
        {@const layout = entry.layout}
        <div class="fresh dataset">
          <ReplyDiagram {layout} source={entry.source} />
          {#if layout !== null}
            <FormButton size="sm" tone="ghost" onclick={(event) => reply.inspect({ kind: 'diagram', layout, source: entry.source, reply: reply.reply, trigger: event.currentTarget })}>Open diagram</FormButton>
          {/if}
        </div>
      {:else}
        <div class="fresh"><ImageReply presentation={entry} visual={reply} /></div>
      {/if}
    {:else if block.kind === 'code'}
      <div class="fresh"><CodeBlock position={codePositions[index]} language={block.language} text={block.text} {streaming} /></div>
    {:else if block.kind === 'heading'}
      <p class="fresh heading level-{Math.min(block.level, 4)}" role="heading" aria-level={Math.min(block.level + 3, 6)}><InlineText parts={block.inline} /></p>
    {:else if block.kind === 'list'}
      <svelte:element this={block.ordered ? 'ol' : 'ul'} class="fresh">
        {#each block.items as item, at (at)}<li><InlineText parts={item} /></li>{/each}
      </svelte:element>
    {:else if block.kind === 'table'}
      <div class="fresh"><MarkdownTable table={block} /></div>
    {:else}
      <p class="fresh"><InlineText parts={block.inline} /></p>
    {/if}
  {/each}
</div>

<style>
  .dataset > :global(button:last-child) { margin-block-start: var(--space-1); }

  .prose {
    --markdown-inline-code-padding: 0.1em 0.35em;
    --markdown-inline-code-size: max(0.85em, var(--code-text-meta));
    min-inline-size: 0;
    color: var(--text);
    font-size: var(--code-text-body);
    line-height: var(--code-timeline-leading);
    overflow-wrap: anywhere;
    word-break: break-word;
  }

  .prose > :global(*) {
    min-inline-size: 0;
    margin-block: var(--code-timeline-block-gap);
  }

  .prose > :global(:first-child) {
    margin-block-start: 0;
  }

  .prose > :global(:last-child) {
    margin-block-end: 0;
  }

  p {
    white-space: pre-wrap;
  }

  .heading {
    margin-block: 1.25rem 0.5rem;
    font-weight: 600;
    line-height: 1.3;
  }

  .level-1 {
    font-size: var(--code-timeline-heading-1);
  }

  .level-2 {
    font-size: var(--code-timeline-heading-2);
  }

  .level-3 {
    font-size: var(--code-timeline-heading-3);
  }

  .level-4 {
    font-size: var(--code-text-body);
  }

  ul,
  ol {
    padding-inline-start: 1.25rem;
  }

  li + li {
    margin-block-start: 0.25rem;
  }

  /* A.5: a block that comes while the reply streams fades in once (the motion token of about 600 ms); with reduced
     motion the token is 0 and the block is there at once. */
  .streaming > .fresh {
    transition: opacity var(--spring-move);

    @starting-style {
      opacity: 0;
    }
  }
</style>
