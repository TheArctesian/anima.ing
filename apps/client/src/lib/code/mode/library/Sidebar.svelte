<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import Menu from '../../kit/Menu.svelte';
  import type { MenuEntry } from '../../kit/menu';
  import { rowMotion } from '../../inbox/rows/motion.svelte';
  import TopBand from '../../shell/TopBand.svelte';
  import ChatRow from './ChatRow.svelte';
  import type { Entry } from './catalog';
  import { grouped } from './groups';

  const { entries, active, open, act, problem }: {
    entries: readonly Entry[]; active: string; open: (next: string) => void;
    act: (action: string, entry: Entry) => void; problem: string;
  } = $props();

  let query = $state('');
  let archived = $state(false);
  let chosenFolder = $state('');
  const folders = $derived([...new Set(entries.map((entry) => entry.details.folder).filter(Boolean))].sort());
  const folder = $derived(folders.includes(chosenFolder) ? chosenFolder : '');
  const needle = $derived(query.trim().toLowerCase());
  const visible = $derived(entries.filter((entry) =>
    (!folder || entry.details.folder === folder) &&
    (needle ? entry.text.includes(needle) : entry.details.archived === archived)));
  const groups = $derived(grouped(visible, new Date()));
  /** Each heading and row in its order; a title that changes does not change it. */
  const order = $derived(JSON.stringify(groups.map((group) => [group.label, ...group.entries.map((entry) => entry.key)])));
  const view = $derived(JSON.stringify([needle, archived, folder]));
  /** Chats come, go and move as Code's threads do, with their headings; another search, filter or folder shows at once. */
  const motion = rowMotion(() => order, () => view);
  const filters = $derived<MenuEntry[]>([
    { kind: 'choice', id: 'saved', label: 'Chats', ...(archived ? {} : { icon: 'check' }) },
    { kind: 'choice', id: 'archived', label: 'Archived', ...(archived ? { icon: 'check' } : {}) },
    ...(folders.length ? [
      { kind: 'line' } as const,
      { kind: 'group', label: 'Folder' } as const,
      ...['', ...folders].map((name): MenuEntry => ({
        kind: 'choice', id: 'folder:' + name, label: name || 'All folders', ...(folder === name ? { icon: 'check' } : {}),
      })),
    ] : []),
  ]);

  function filter(id: string): void {
    if (id.startsWith('folder:')) chosenFolder = id.slice('folder:'.length);
    else archived = id === 'archived';
  }

  function create(): void {
    query = '';
    chosenFolder = '';
    archived = false;
    open('');
  }
</script>

<aside aria-label="Conversations" data-switch-room>
  <TopBand />
  <div class="head">
    <button type="button" class="new" onclick={create}><CodeIcon name="square-pen" />New chat</button>
    <div class="search">
      <CodeIcon name="search" />
      <input type="search" aria-label="Search conversations" placeholder="Search all chats" bind:value={query} />
      <Menu label="Filter chats" face={{ icon: 'list-filter' }} entries={filters} side={{ side: 'below', align: 'end' }} onChoose={filter} />
    </div>
    {#if !needle && (archived || folder)}
      <p class="scope">{[archived ? 'Archived' : '', folder].filter(Boolean).join(' · ')}</p>
    {/if}
  </div>
  <nav aria-label="Saved chats">
    <div class="list" {@attach motion}>
      {#each groups as group (group.label)}
        <ul>
          <li class="heading" data-thread={'group:' + group.label}><h2>{group.label}</h2></li>
          {#each group.entries as entry (entry.key)}
            <ChatRow {entry} current={active === entry.key} open={() => open(entry.key)} act={(action) => act(action, entry)} />
          {/each}
        </ul>
      {:else}
        <p class="none">{needle ? 'No matching chats' : archived ? 'No archived chats' : 'No chats here'}</p>
      {/each}
    </div>
  </nav>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</aside>

<style>
  aside {
    display: flex;
    flex: none;
    flex-direction: column;
    box-sizing: border-box;
    inline-size: var(--code-inbox);
    min-block-size: 0;
    border-inline-end: var(--border-thin) solid var(--border-subtle);
    font-size: var(--code-text-body);
  }

  .head {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-1);
    padding: 0 var(--code-inbox-inset) var(--space-2);
  }

  .new,
  .search {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    box-sizing: border-box;
    block-size: var(--code-slim);
    padding-inline: var(--code-row-pad-inline);
    border-radius: var(--radius-md);
    color: var(--code-quiet-text);
  }

  .new {
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  .new:hover,
  .search:hover {
    background: var(--surface-hover);
  }

  .search {
    padding-inline-end: var(--space-1);
  }

  .search:focus-within {
    background: var(--surface-raised);
  }

  .new:focus-visible,
  .search:has(input:focus-visible) {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  input {
    flex: 1;
    min-inline-size: 0;
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    color: var(--text);
    font: inherit;
    appearance: none;
  }

  input::placeholder {
    color: var(--code-quiet-text);
    opacity: 1;
  }

  nav {
    flex: 1;
    min-block-size: 0;
    padding: 0 var(--code-inbox-inset) var(--space-3);
    overflow: auto;
    scrollbar-width: thin;
  }

  /* The fading copy of a row that left is placed in it. */
  .list { position: relative; }

  h2,
  .scope,
  .none {
    margin: 0;
    padding: var(--space-3) var(--code-row-pad-inline) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .scope { padding-block: var(--space-1) 0; }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .problem {
    margin: 0;
    padding: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    color: var(--status-down-text);
    font-size: var(--code-text-small);
    overflow-wrap: anywhere;
  }

  @media (width <= 48rem) {
    aside {
      inline-size: 100%;
      border-inline-end: 0;
    }
  }
</style>
