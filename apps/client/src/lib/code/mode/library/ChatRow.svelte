<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import Menu from '../../kit/Menu.svelte';
  import { chatActions } from './actions';
  import type { Entry } from './catalog';

  const { entry, current, open, act }: { entry: Entry; current: boolean; open: () => void; act: (action: string) => void } = $props();
  const facts = $derived([
    entry.model, entry.model && entry.details.updated ? new Date(entry.details.updated).toLocaleString() : '',
  ].filter(Boolean).join(' · '));
</script>

<!-- One saved chat: its title on one line; its menu shows on hover, on focus and on the open chat.
     `data-thread` names the row for the motion of the list. -->
<li class:current data-thread={entry.key}>
  <button type="button" class="open" title={facts ? entry.title + '\n' + facts : entry.title}
    aria-label={'Open chat ' + entry.title} aria-current={current ? 'true' : undefined} onclick={open}>
    <span class="title">{entry.title}</span>
    {#if entry.details.archived}<CodeIcon name="archive" />{/if}
  </button>
  <span class="menu"><Menu label={'Options for ' + entry.title} face={{ icon: 'ellipsis' }} entries={chatActions(entry.details)} side={{ side: 'below', align: 'end' }} onChoose={act} /></span>
</li>

<style>
  li {
    display: flex;
    align-items: center;
    box-sizing: border-box;
    block-size: var(--code-slim);
    padding-inline-end: var(--space-1);
    border-radius: var(--radius-md);
    color: var(--code-quiet-text);
  }

  li:hover,
  li:focus-within,
  .current {
    background: var(--surface-hover);
    color: var(--text);
  }

  .open {
    display: flex;
    flex: 1;
    gap: var(--space-2);
    align-items: center;
    align-self: stretch;
    min-inline-size: 0;
    padding: 0 var(--code-row-pad-inline);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .open:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .title {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu {
    display: inline-flex;
    opacity: 0;
  }

  li:hover .menu,
  li:focus-within .menu,
  .current .menu {
    opacity: 1;
  }

  @media (hover: none) {
    .menu { opacity: 1; }
  }

  /* The fading copy of a row that left may hold the menu that was open in it. */
  li:global([aria-hidden='true']) .menu { display: none; }
</style>
