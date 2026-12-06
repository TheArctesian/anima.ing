<script lang="ts">
  import IconButton from '../../kit/IconButton.svelte';
  import { contextLabel, diffScopeLabel, type ContextCard } from './context';

  interface Props {
    cards: readonly ContextCard[];
    draftThread?: string | undefined;
    draftTitle?: string | undefined;
    onRemove: (id: number) => void;
  }

  const { cards, draftThread, draftTitle, onRemove }: Props = $props();
</script>

{#if cards.length > 0}
  <ul aria-label="Draft context">
    {#each cards as card (card.id)}
      {@const label = contextLabel(card.source)}
      <li>
        <details>
          <summary>{label}</summary>
          <dl>
            <dt>Source thread</dt>
            <dd title={card.source.sourceThread}>
              {#if card.source.sourceThread === draftThread && draftTitle !== undefined}{draftTitle}{:else}<code>{card.source.sourceThread}</code>{/if}
            </dd>
            {#if 'worktree' in card.source && card.source.worktree !== undefined}
              <dt>Worktree</dt><dd><code>{card.source.worktree}</code></dd>
            {/if}
            {#if card.source.kind === 'codex-skill'}
              <dt>Scope</dt><dd>{card.source.scope}</dd>
              <dt>Skill file</dt><dd><code>{card.source.path}</code></dd>
            {:else if card.source.kind === 'diff-hunk'}
              <dt>Changes scope</dt><dd>{diffScopeLabel(card.source)}</dd>
              <dt>Hunk</dt><dd><code>{card.source.hunk}</code></dd>
            {:else if card.source.kind === 'reply' || card.source.kind === 'quoted-turn'}
              <dt>Reply</dt><dd><code>{card.source.replyId}</code></dd>
            {/if}
          </dl>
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

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-1) var(--space-2);
    margin: 0;
    padding: var(--space-1) var(--space-2);
    color: var(--text-secondary);
  }

  dd { margin: 0; overflow-wrap: anywhere; }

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
