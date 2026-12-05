<script lang="ts">
  import type { Inline } from '../markdown';
  import MarkdownLink from './MarkdownLink.svelte';

  const { parts }: { parts: readonly Inline[] } = $props();
</script>

{#each parts as part, index (index)}
  {#if part.kind === 'code'}<code>{part.text}</code>{:else if part.kind === 'bold'}<strong>{part.text}</strong>{:else if part.kind === 'link'}<MarkdownLink text={part.text} href={part.href} title={part.title} />{:else}{part.text}{/if}
{/each}

<style>
  code {
    padding: var(--markdown-inline-code-padding, 0 var(--space-1));
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    font-family: var(--font-mono);
    font-size: var(--markdown-inline-code-size, var(--text-sm));
  }
</style>
