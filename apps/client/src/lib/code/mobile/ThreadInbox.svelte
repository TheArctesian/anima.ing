<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import NewProjectButton from './launch/NewProjectButton.svelte';
  import './requests/swipe.css';
  import './inbox/dock.css';
  import { onDestroy, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { resolve } from '$app/paths';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { ago, programName } from '$lib/agent-threads/thread';
  import type { Connection } from '$lib/hub/hub';
  import EmptyState from '$lib/states/EmptyState.svelte';
  import ProgramMark from '$lib/code/icons/ProgramMark.svelte';
  import { SHELF_TITLES, type ShelfKey } from '../inbox/inbox';
  import type { MobileCodeApi, RemoteCodeApi, ThreadSummary } from './api';
  import { onReturn } from './live.svelte';
  import { dockShelves, phoneParts, sessionGroups } from './order';
  import { threadPlace } from '../inbox/nodes/place';
  import type { RecoveryScope } from './remote/recovery';
  import MobileBots from './bots/MobileBots.svelte';
  import RowQuestion from './RowQuestion.svelte';
  import ThreadState from './ThreadState.svelte';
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
  let threads = $state.raw<ThreadSummary[]>([]);
  const found = $derived(threads.filter((thread) => `${threadTitle(thread)} ${thread.repository ?? ''} ${threadPlace(thread, machines)}`.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  let more = $state<string | null>(null);
  let error = $state('');
  let busy = $state(false);
  let loaded = $state(false);
  let updated = $state(new Date());
  const pins = $derived(scope?.pins);
  const pinned = $derived(threads.filter((thread) => pins?.has(thread.id) && thread.state !== 'needs_you'));
  const parts = $derived(phoneParts(threads.filter((thread) => !pins?.has(thread.id) || thread.state === 'needs_you'), updated));

  const shelves = new SvelteSet<ShelfKey>();

  async function load(after: string | null): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    const result = await api.inbox(after);
    busy = false;
    if (!result.ok) {
      error = result.error.message;
      return;
    }
    const { nodes, pageInfo } = result.value;
    if (after === null) {
      threads = nodes;
    } else {
      const seen = new Set(threads.map((thread) => thread.id));
      threads = [...threads, ...nodes.filter((thread) => !seen.has(thread.id))];
    }
    loaded = true;
    updated = new Date();
    more = pageInfo.hasNextPage ? pageInfo.endCursor ?? null : null;
  }

  let closed = false;
  onDestroy(() => { closed = true; });

  async function searchOlder(): Promise<void> {
    const term = query.trim();
    const visited = new SvelteSet<string>();
    while (!closed && term !== '' && term === query.trim() && more !== null && !busy && !visited.has(more)) {
      visited.add(more);
      await load(more);
      if (error !== '') break;
    }
  }

  function toggle(key: ShelfKey): void {
    if (shelves.has(key)) shelves.delete(key);
    else shelves.add(key);
  }

  $effect(() => {
    untrack(() => { void load(null); });
    return onReturn(() => { void load(null); });
  });
</script>

{#snippet row(thread: ThreadSummary, position = 0)}
  {@const program = thread.program === 'codex' || thread.program === 'claude_code' ? thread.program : null}
  <li>
    <div class="thread-swipe">
    <a href={resolve(`/code?thread=${encodeURIComponent(thread.id)}`)} onclick={onopen}>
      <span class="mark">{#if program !== null}<ProgramMark {program} />{/if}</span>
      <span class="labels">
        <strong>{position ? 'Session ' + position : threadTitle(thread)}</strong>
        <span class="meta">
          {threadPlace(thread, machines)}{thread.repository ? ` · ${thread.repository}` : ''}
          {program === null ? '' : ` · ${programName(program)}`}
        </span>
      </span>
      <span class="activity">
        {#if thread.state !== 'needs_you' || query.trim()}<ThreadState state={thread.state} />{/if}
        <time datetime={thread.activityAt}>{ago(new Date(thread.activityAt), updated)}</time>
      </span>
    </a>
    {#if scope}
      <button type="button" class="pin" aria-label={`${pins?.has(thread.id) ? 'Unpin' : 'Pin'} ${threadTitle(thread)}`} onclick={() => scope?.togglePin(thread.id)}>
        <CodeIcon name={pins?.has(thread.id) ? 'pin-off' : 'pin'} />
      </button>
    {/if}
    </div>
    {#if thread.question}
      <RowQuestion thread={thread.id} question={thread.question} {remote} {scope} {connection} onanswered={() => { void load(null); }} />
    {/if}
  </li>
{/snippet}

<section aria-labelledby="mobile-code-title" class="mobile-code-inbox">
  <header>
    <h1 id="mobile-code-title">Code</h1>
    <div class="utilities">
      <button type="button" onclick={() => { searching = !searching; query = ''; }} aria-label="Find a conversation" aria-pressed={searching}>
        <CodeIcon name="search" size="md" />
      </button>
      {#if onnodes}<button type="button" onclick={onnodes} aria-label="Code on a node"><CodeIcon name="laptop" size="md" /></button>{/if}
      <button type="button" onclick={() => { void load(null); }} disabled={busy} aria-label="Refresh threads">
        <CodeIcon name="refresh-cw" size="md" />
      </button>
      {#if compose}<button class="compose" type="button" onclick={compose} aria-label={startLabel}><CodeIcon name="square-pen" size="lg" /></button>{/if}
    </div>
  </header>
  {#if newProject && !searching}
    <NewProjectButton {newProject} />
  {/if}
  {#if searching}
    <label class="search"><CodeIcon name="search" size="md" /><input type="search" bind:value={query} placeholder="Find a conversation" aria-label="Search conversations" /></label>
  {/if}
  {#if error !== ''}
    <p class="notice" role="status">{error}</p>
  {/if}
  {#if !loaded && busy}
    <p class="notice" role="status">Loading threads…</p>
  {:else if loaded && threads.length === 0}
    <MobileBots />
    <EmptyState title="No threads yet" line="Start a thread or share a project from your computer." />
  {:else if query.trim() !== ''}
    <ul aria-label="Threads found">{#each found as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {#if found.length === 0}<p class="notice">{more === null ? 'No matching conversations.' : 'No matches yet.'}</p>{/if}
    {#if more !== null}
      <button class="more" type="button" disabled={busy} onclick={() => { void searchOlder(); }}>
        {busy ? 'Searching…' : 'Search all older conversations'}
      </button>
    {/if}
  {:else if threads.length > 0}
    {#if parts.needing.length > 0}
      <h2 class="section">Needs you<span class="count"><Odometer value={parts.needing.length} /></span></h2>
      <ul aria-label="Needs you">{#each parts.needing as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {/if}
    <!-- One order on each size: Needs you, Bots, then the threads and the dock (R-761, THR-282). -->
    <MobileBots />
    {#if pinned.length > 0}
      <h2 class="section">Pinned</h2>
      <ul aria-label="Pinned">{#each pinned as thread (thread.id)}{@render row(thread)}{/each}</ul>
    {/if}
    {#if parts.active.length > 0}
      <ul aria-label="Threads">
        {#each sessionGroups(parts.active) as group (group.first.id)}
          {#if group.items.length === 1}
            {@render row(group.first)}
          {:else}
            <li>
              <details>
                <summary>
                  <span class="mark"><CodeIcon name="history" size="md" /></span>
                  <span class="labels"><strong>{group.items.length} stopped sessions</strong>
                    <span class="meta">{threadTitle(group.first)} · {threadPlace(group.first, machines)}</span>
                  </span>
                  <span class="disclose"><CodeIcon name="chevron-right" size="md" /></span>
                </summary>
                <ul>{#each group.items as thread, i (thread.id)}{@render row(thread, group.items.length - i)}{/each}</ul>
              </details>
            </li>
          {/if}
        {/each}
      </ul>
    {/if}
    <div class="thread-dock">
      {#each dockShelves(parts) as key (key)}
        <button type="button" class="shelf" aria-expanded={shelves.has(key)} onclick={() => { toggle(key); }}>
          {SHELF_TITLES[key]}<span class="count"><Odometer value={parts[key].length} /></span>
          <CodeIcon name={shelves.has(key) ? 'chevron-down' : 'chevron-right'} size="md" />
        </button>
        {#if shelves.has(key)}
          <ul aria-label={SHELF_TITLES[key]}>{#each parts[key] as thread (thread.id)}{@render row(thread)}{/each}</ul>
        {/if}
      {/each}
    </div>
    {#if more !== null}
      <button class="more" type="button" disabled={busy} onclick={() => { void load(more); }}>Load more threads</button>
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

  .utilities button.compose { background: var(--text); color: var(--surface-sunken); border-radius: var(--radius-pill); }
  .utilities button[aria-pressed='true'] { color: var(--text); }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li { border-block-end: var(--border-thin) solid var(--border-subtle); }

  summary::-webkit-details-marker { display: none; }
  details[open] .disclose { transform: rotate(90deg); }
  summary { cursor: pointer; list-style: none; }
  a, summary {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--target-min-touch);
    padding-block: var(--space-3);
    color: inherit;
    text-decoration: none;
  }

  a:hover { background: var(--surface-base); }

  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--control-sm);
    block-size: var(--control-sm);
  }

  .labels, .activity {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .activity { justify-items: end; }

  strong {
    font-size: var(--text-lg);
    overflow: hidden;
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta, time, .notice {
    color: var(--text-secondary);
    font-size: var(--text-md);
  }

  .meta {
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  time { font-size: var(--text-xs); white-space: nowrap; }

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
