<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import NewProjectButton from './launch/NewProjectButton.svelte';
  import './inbox/dock.css';
  import { flushSync, onDestroy, tick, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import type { MarkChange } from '$lib/agent-threads/listing/shelf';
  import type { Connection } from '$lib/hub/hub';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import { SHELF_TITLES, type ShelfKey } from '../inbox/inbox';
  import type { MobileCodeApi, RemoteCodeApi, ThreadSummary } from './api';
  import { watchSummary } from './live.svelte';
  import { dockShelves, phoneParts, sessionGroups } from './order';
  import { threadPlace } from '../inbox/nodes/place';
  import type { RecoveryScope } from './remote/recovery';
  import MobileBots from './bots/MobileBots.svelte';
  import RowQuestion from './RowQuestion.svelte';
  import ThreadRow from './inbox/ThreadRow.svelte';
  import { PhoneInbox } from './threads/inbox.svelte';
  import { threadTitle } from './transcript.svelte';

  interface Props {
    api: MobileCodeApi;
    remote: RemoteCodeApi;
    /** The person who may answer a question in its row; `null` shows the question with no buttons. */
    scope: RecoveryScope | null;
    connection: Connection;
    onnodes?: (() => void) | undefined;
    machines: ReadonlyMap<string, string>;
    startLabel: string;
    onopen?: () => void;
    /** Opens the start of a new thread; `undefined` hides the compose button. */
    newProject?: (() => void) | undefined;
    compose?: (() => void) | undefined;
  }

  const { api, remote, scope, connection, machines, onnodes, newProject, compose, startLabel, onopen }: Props = $props();
  let query = $state('');
  let searching = $state(false);
  let findButton = $state<HTMLButtonElement>();
  let searchInput = $state<HTMLInputElement>();
  let keyboardReturn = $state(false);

  function toggleSearch(): void {
    // Focus during the tap so phone browsers can show the software keyboard.
    flushSync(() => {
      searching = !searching;
      query = '';
    });
    if (searching) searchInput?.focus();
    else findButton?.focus();
  }

  function dismissSearch(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || event.isComposing) return;
    event.preventDefault();
    event.stopPropagation();
    keyboardReturn = true;
    toggleSearch();
  }

  const inbox = untrack(() => new PhoneInbox(api));
  const threads = $derived(inbox.threads);
  const found = $derived(threads.filter((thread) => `${threadTitle(thread)} ${thread.repository ?? ''} ${threadPlace(thread, machines)}`.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  /** Why the last settle, snooze or wake did not work. */
  let refusal = $state('');
  const pins = $derived(scope?.pins);
  const parts = $derived(phoneParts(threads, inbox.updated, pins));

  const shelves = new SvelteSet<ShelfKey>();

  async function mark(thread: ThreadSummary, change: MarkChange): Promise<void> {
    refusal = '';
    const words = await inbox.change(thread, change);
    if (words !== null) refusal = `${threadTitle(thread)} did not change. ${words}`;
  }

  let closed = false;
  onDestroy(() => { closed = true; });

  async function searchOlder(): Promise<void> {
    const term = query.trim();
    const visited = new SvelteSet<string>();
    while (!closed && term !== '' && term === query.trim() && inbox.more !== null && !inbox.busy && !visited.has(inbox.more)) {
      visited.add(inbox.more);
      await inbox.older();
      if (inbox.error !== '') break;
    }
  }

  async function toggle(key: ShelfKey, button: HTMLButtonElement): Promise<void> {
    if (shelves.delete(key)) return;
    shelves.add(key);
    await tick();
    // Reveal only the first conversation, keeping focus on the disclosure.
    const first = button.nextElementSibling?.querySelector(':scope > li');
    first?.scrollIntoView?.({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
  }

  $effect(() => {
    untrack(() => { void inbox.refresh(); });
    return watchSummary(() => { void inbox.quietly(); });
  });
</script>

{#snippet row(thread: ThreadSummary, position = 0)}
  <ThreadRow {thread} {position} {machines} {onopen} now={inbox.updated} pinned={pins?.has(thread.id) === true}
    stated={thread.state !== 'needs_you' || query.trim() !== ''}
    acts={scope === null ? undefined : { pin: () => { scope.togglePin(thread.id); }, mark: (change) => { void mark(thread, change); } }}>
    {#snippet question()}
      {#if thread.question}
        <RowQuestion thread={thread.id} question={thread.question} {remote} {scope} {connection} onanswered={() => { void inbox.refresh(); }} />
      {/if}
    {/snippet}
  </ThreadRow>
{/snippet}

<section aria-labelledby="mobile-code-title" class="mobile-code-inbox">
  <header>
    <h1 id="mobile-code-title">Code</h1>
    <div class="utilities">
      <button
        type="button" bind:this={findButton} onclick={toggleSearch} aria-label="Find a conversation" aria-pressed={searching}
        data-keyboard-return={keyboardReturn ? '' : undefined}
        onblur={() => { keyboardReturn = false; }} onpointerdown={() => { keyboardReturn = false; }}
      >
        <CodeIcon name="search" size="md" />
      </button>
      {#if onnodes}<button type="button" onclick={onnodes} aria-label="Code on a node"><CodeIcon name="laptop" size="md" /></button>{/if}
      <button type="button" onclick={() => { void inbox.refresh(); }} disabled={inbox.busy} aria-label="Refresh threads">
        <CodeIcon name="refresh-cw" size="md" />
      </button>
      {#if compose}<button class="compose" type="button" onclick={compose} aria-label={startLabel}><CodeIcon name="square-pen" size="lg" /></button>{/if}
    </div>
  </header>
  {#if newProject && !searching}
    <NewProjectButton {newProject} />
  {/if}
  {#if searching}
    <label class="search"><CodeIcon name="search" size="md" /><input type="search" bind:this={searchInput} bind:value={query} onkeydown={dismissSearch} placeholder="Find a conversation" aria-label="Search conversations" /></label>
  {/if}
  {#if inbox.error !== ''}
    <p class="notice" role="status">{inbox.error}</p>
  {/if}
  {#if refusal !== ''}<p class="notice" role="alert">{refusal}</p>{/if}
  {#if !inbox.loaded && inbox.busy}
    <p class="notice" role="status">Loading threads…</p>
  {:else if inbox.loaded && threads.length === 0}
    <MobileBots />
    <EmptyState title="No threads yet" line="Start a thread or share a project from your computer." />
  {:else if query.trim() !== ''}
    <ul class="thread-rows" aria-label="Threads found">{#each found as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {#if found.length === 0}<p class="notice">{inbox.more === null ? 'No matching conversations.' : 'No matches yet.'}</p>{/if}
    {#if inbox.more !== null}
      <button class="more" type="button" disabled={inbox.busy} onclick={() => { void searchOlder(); }}>
        {inbox.busy ? 'Searching…' : 'Search all older conversations'}
      </button>
    {/if}
  {:else if threads.length > 0}
    {#if parts.needing.length > 0}
      <h2 class="section">Needs you<span class="count"><Odometer value={parts.needing.length} /></span></h2>
      <ul class="thread-rows" aria-label="Needs you">{#each parts.needing as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {/if}
    <!-- One order on each size: Needs you, Bots, then the threads and the dock (R-761, THR-282). -->
    <MobileBots />
    {#if parts.pinned.length > 0}
      <h2 class="section">Pinned</h2>
      <ul class="thread-rows" aria-label="Pinned">{#each parts.pinned as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {/if}
    {#if parts.active.length > 0}
      <ul class="thread-rows" aria-label="Threads">
        {#each sessionGroups(parts.active) as group (group.first.id)}
          {#if group.items.length === 1}
            {@render row(group.first)}
          {:else}
            <li>
              <details>
                <summary class="thread-line">
                  <span class="mark"><CodeIcon name="history" size="md" /></span>
                  <span class="labels"><strong>{group.items.length} stopped sessions</strong>
                    <span class="meta">{threadTitle(group.first)} · {threadPlace(group.first, machines)}</span>
                  </span>
                  <span class="disclose"><CodeIcon name="chevron-right" size="md" /></span>
                </summary>
                <ul class="thread-rows">{#each group.items as thread, i (thread.id)}{@render row(thread, group.items.length - i)}{/each}</ul>
              </details>
            </li>
          {/if}
        {/each}
      </ul>
    {/if}
    <div class="thread-dock">
      {#each dockShelves(parts) as key (key)}
        <button type="button" class="shelf" aria-expanded={shelves.has(key)} onclick={(event) => { void toggle(key, event.currentTarget); }}>
          {SHELF_TITLES[key]}<span class="count"><Odometer value={parts[key].length} /></span>
          <CodeIcon name={shelves.has(key) ? 'chevron-down' : 'chevron-right'} size="md" />
        </button>
        {#if shelves.has(key)}
          <ul class="thread-rows" aria-label={SHELF_TITLES[key]}>{#each parts[key] as thread (thread.id)}{@render row(thread)}{/each}</ul>
        {/if}
      {/each}
    </div>
    {#if inbox.more !== null}
      <button class="more" type="button" disabled={inbox.busy} onclick={() => { void inbox.older(); }}>Load more threads</button>
    {/if}
  {/if}
</section>

<style>
  .mobile-code-inbox { inline-size: 100%; }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-end: var(--space-2);
  }

  h1 {
    margin: 0 auto 0 0;
    font-size: var(--text-display);
    letter-spacing: var(--tracking-tight);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  .utilities { display: flex; color: var(--text-secondary); }

  .utilities button {
    display: grid;
    place-items: center;
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  /* Firefox can lose :focus-visible when Escape removes the search field. */
  .utilities button[data-keyboard-return]:focus {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
    border-radius: var(--radius-pill);
  }

  .utilities button.compose { background: var(--text); color: var(--surface-sunken); border-radius: var(--radius-pill); }
  .utilities button[aria-pressed='true'] { color: var(--text); }

  summary::-webkit-details-marker { display: none; }
  details[open] .disclose { transform: rotate(90deg); }
  summary { cursor: pointer; list-style: none; }
  .notice {
    color: var(--text-secondary);
    font-size: var(--text-md);
  }

  .section {
    display: flex;
    align-items: center;
    margin: var(--space-5) 0 var(--space-1);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .count {
    margin-inline-start: auto;
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .search { display: flex; align-items: center; gap: var(--space-2); margin-block-end: var(--space-2); padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--space-3); background: var(--surface-base); }
  input { inline-size: 100%; min-inline-size: 0; min-block-size: var(--target-min-touch); border: 0; background: transparent; color: var(--text); font: inherit; font-size: var(--text-lg); }

</style>
