<script lang="ts">
  import { resolve } from '$app/paths';
  import type { Integration } from '../list';
  import { offeredWords } from '../model-providers/known';

  /** `keyed`: the newest account of an agent is a key. */
  const { row, keyed = false }: { row: Integration; keyed?: boolean } = $props();

  interface Next {
    readonly title: string;
    readonly actions: readonly (readonly [string, '/code?new' | '/code?bot=new' | '/projects' | '/library'])[];
  }

  const next = $derived.by((): Next => {
    if (row.kind === 'agent') return { title: keyed ? 'The hub has the key' : `The hub is signed in to ${row.name}`, actions: [['Start a session', '/code?new'], ['Make a bot', '/code?bot=new']] };
    if (row.id === 'source-github') return { title: 'GitHub is connected. The first sync runs now', actions: [['Open projects', '/projects']] };
    if (row.kind === 'model') return { title: row.line === offeredWords(0) ? `${row.name} is connected. Now choose its models` : `${row.name} is ready`, actions: [] };
    if (row.kind === 'reading') return { title: `${row.name} is connected`, actions: row.standing === 'attention' ? [] : [['Open Library', '/library']] };
    return { title: `${row.name} is connected`, actions: [] };
  });
</script>

<!-- After a connection, the way on to the next useful thing (IT-9). -->
<div class="next">
  <strong role="status">{next.title}</strong>
  {#if next.actions.length > 0}
    <div>{#each next.actions as [label, path], index (path)}<a class:main={index === 0} href={resolve(path)}>{label}</a>{/each}</div>
  {/if}
</div>

<style>
  .next {
    display: grid;
    gap: var(--space-3);
    margin: 0 var(--space-5) var(--space-4);
    padding: var(--space-4) var(--space-5);
    border-radius: var(--radius-panel);
    background: var(--accent-tint);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  div > div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  a {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-md);
    padding-inline: var(--space-4);
    border-radius: var(--radius-control);
    background: var(--surface-base);
    color: var(--text);
    text-decoration: none;
  }

  a:hover {
    background: var(--surface-hover);
  }

  a.main {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: var(--weight-medium);
  }

  a.main:hover {
    background: var(--accent-hover);
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  @media (pointer: coarse) {
    a { min-block-size: var(--target-min-touch); }
  }
</style>
