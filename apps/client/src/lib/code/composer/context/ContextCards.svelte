<script lang="ts">
  import IconButton from '../../kit/IconButton.svelte';
  import { contextLabel, type ContextCard } from './context';

  interface Props {
    cards: readonly ContextCard[];
    onRemove: (id: number) => void;
  }

  const { cards, onRemove }: Props = $props();
</script>

{#if cards.length > 0}
  <ul aria-label="Draft context">
    {#each cards as card (card.id)}
      {@const label = contextLabel(card.source)}
      <li>
        <details>
          <summary>{label}</summary>
          {#if card.source.kind === 'diff-hunk'}<p>{card.source.hunk}</p>{/if}
          <pre>{card.source.text}</pre>
        </details>
        <IconButton icon="x" label={`Remove ${label}`} onclick={() => onRemove(card.id)} />
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    display: grid;
    gap: var(--space-1);
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: var(--space-2);
    align-items: flex-start;
    border: var(--border-thin) solid var(--code-composer-line);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    font-size: var(--code-text-meta);
  }

  details {
    min-inline-size: 0;
    flex: 1;
  }

  summary {
    padding: var(--space-1) var(--space-2);
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  p,
  pre {
    margin: 0;
    padding: var(--space-1) var(--space-2);
    font-family: var(--font-mono);
  }

  pre {
    max-block-size: 8rem;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
