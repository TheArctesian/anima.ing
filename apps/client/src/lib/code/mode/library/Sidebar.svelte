<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { Details, Entry } from './catalog';

  const { entries, active, open, change, remove, problem }: {
    entries: Entry[]; active: Entry; open: (next: string) => void;
    change: (changes: Partial<Details>) => boolean; remove: () => boolean; problem: string;
  } = $props();

  let query = $state('');
  let archived = $state(false);
  let folder = $state('');
  let title = $state('');
  let destination = $state('');
  let editing = $state(false);
  let deleting = $state(false);
  let failed = $state(false);
  const folders = $derived([...new Set(entries.map((entry) => entry.details.folder).filter(Boolean))].sort());
  const needle = $derived(query.trim().toLowerCase());
  const visible = $derived(entries.filter((entry) =>
    (!folder || entry.details.folder === folder) &&
    (needle ? entry.text.includes(needle) : entry.details.archived === archived)));

  function edit(): void {
    title = active.title;
    destination = active.details.folder;
    failed = false;
    editing = true;
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    failed = !change({ title: title.trim(), folder: destination.trim() });
    if (!failed) {
      editing = false;
      folder = '';
    }
  }

  function create(): void {
    query = '';
    folder = '';
    archived = false;
    open('');
  }
</script>

<aside aria-label="Conversations">
  <FormButton size="sm" onclick={create}>New chat</FormButton>
  <input type="search" aria-label="Search conversations" placeholder="Search all chats" bind:value={query} />
  <div class="filters">
    {#if folders.length}
      <select aria-label="Chat folder" bind:value={folder}>
        <option value="">All folders</option>
        {#each folders as name (name)}<option value={name}>{name}</option>{/each}
      </select>
    {/if}
    <label><input type="checkbox" bind:checked={archived} disabled={!!needle} /> Archived</label>
  </div>
  <nav aria-label="Saved chats">
    {#each visible as entry (entry.key)}
      <button type="button" aria-label={'Open chat ' + entry.title} aria-current={active.key === entry.key ? 'true' : undefined} onclick={() => open(entry.key)}>
        <strong>{entry.details.pinned ? '★ ' : ''}{entry.title}</strong>
        {#if entry.details.archived}<small>Archived</small>{/if}
        {#if entry.model}<small>{entry.model}</small>{/if}
        {#if entry.model && entry.details.updated}<small>{new Date(entry.details.updated).toLocaleString()}</small>{/if}
      </button>
    {:else}
      <p>No matching chats</p>
    {/each}
  </nav>
  <div class="tools" role="group" aria-label="Current conversation">
    <strong>{active.title}</strong>
    <FormButton size="sm" onclick={edit}>Rename</FormButton>
    <FormButton size="sm" onclick={() => change({ pinned: !active.details.pinned })}>{active.details.pinned ? 'Unpin' : 'Pin'}</FormButton>
    <FormButton size="sm" onclick={() => change({ archived: !active.details.archived })}>{active.details.archived ? 'Unarchive' : 'Archive'}</FormButton>
    <FormButton size="sm" tone="ghost" onclick={() => { deleting = true; failed = false; }}>Delete</FormButton>
  </div>
  {#if problem}<p role="alert">{problem}</p>{/if}
</aside>

<Modal open={editing} title="Rename or move chat" preset="sm" onClose={() => editing = false}>
  <form onsubmit={save}>
    <label>Title<input data-autofocus bind:value={title} maxlength="120" /></label>
    <label>Folder<input bind:value={destination} maxlength="60" placeholder="No folder" /></label>
    {#if failed}<p role="alert">{problem}</p>{/if}
    <FormButton onclick={() => editing = false}>Cancel</FormButton>
    <FormButton type="submit" tone="primary" disabled={!title.trim()}>Save</FormButton>
  </form>
</Modal>

<Modal open={deleting} title="Delete this chat?" preset="sm" onClose={() => deleting = false}>
  <p>Delete “{active.title}” and its draft from this computer? This cannot be undone.</p>
  {#if failed}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton data-autofocus onclick={() => deleting = false}>Cancel</FormButton>
    <FormButton tone="danger" onclick={() => {
      failed = !remove();
      deleting = failed;
      if (!failed) folder = '';
    }}>Delete chat</FormButton>
  {/snippet}
</Modal>

<style>
  aside, nav, button, form label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  aside {
    inline-size: min(25%, 17rem);
    padding: var(--space-3);
    gap: var(--space-2);
    border-inline-end: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
    overflow: auto;
  }

  nav {
    flex: 1;
    min-block-size: 5rem;
    overflow: auto;
  }

  button, input:not([type='checkbox']), select {
    font: inherit;
    color: var(--text);
    padding: var(--space-2);
    border-radius: var(--radius-md);
    border: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-raised);
    min-inline-size: 0;
  }

  button {
    background: transparent;
    border-color: transparent;
    text-align: start;
    cursor: pointer;
  }

  button:hover, button[aria-current] { background: var(--surface-raised); }
  button[aria-current] { border-color: var(--border-subtle); }

  small, strong {
    display: block;
    inline-size: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  small { color: var(--text-secondary); }

  .filters, .tools {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  form label { margin-block-end: var(--space-3); }
  p { overflow-wrap: anywhere; }

  @media (width <= 48rem) {
    aside {
      inline-size: auto;
      max-block-size: 33%;
      border-inline-end: none;
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
  }
</style>
