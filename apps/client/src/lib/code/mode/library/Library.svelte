<script lang="ts">
  import { untrack } from 'svelte';
  import Conversation from '../plain/Conversation.svelte';
  import type { Discover } from '../plain/native';
  import type { Turn } from '../plain/record';
  import Sidebar from './Sidebar.svelte';
  import { describe, forget, load, order, revise, type Details, type Entry } from './catalog';

  interface Choice { model: string }
  const { base, selection, origin, discover }: {
    base: string; selection?: Choice | undefined; origin: string; discover: Discover;
  } = $props();

  let problem = $state('');
  let entries = $state.raw<Entry[]>(untrack(() => read()));
  let key = $state(untrack(() => initial()));
  let previous = $state.raw<Choice>();
  let conversation = $state<Conversation>();
  let last: readonly Turn[] | undefined;
  const active = $derived(entries.find((entry) => entry.key === key));

  function read(): Entry[] {
    try {
      return load(base);
    } catch {
      problem = 'Could not open the conversation list on this computer.';
      return [];
    }
  }

  function initial(): string {
    if (!entries.length) return base;
    try {
      const recent = localStorage.getItem(base + ':selected');
      return entries.find((entry) => entry.key === recent && !entry.details.archived)?.key
        ?? entries.find((entry) => !entry.details.archived)?.key ?? entries[0]?.key ?? base;
    } catch {
      problem = 'Could not reopen the most recent chat.';
      return base;
    }
  }

  function saved(draft: string, turns: readonly Turn[]): void {
    if (!active) return;
    try {
      let entry = describe(key, draft, turns);
      if (last && turns !== last) entry = revise(entry, { updated: Date.now() });
      last = turns;
      entries = order(entries.map((other) => other.key === key ? entry : other));
    } catch {
      problem = 'Could not update the conversation list.';
    }
  }

  function open(next: string): void {
    if (next === key) return;
    if (!conversation?.canLeave()) {
      problem = 'Finish the reply, remove attachments or resolve unsaved changes before switching chats.';
      return;
    }
    try {
      if (next === '') {
        const fresh = describe(base + ':' + crypto.randomUUID(), '', []);
        revise(fresh, { updated: Date.now() });
        entries = load(base);
        next = fresh.key;
      }
      select(next);
    } catch {
      problem = 'Could not save a new conversation on this computer.';
    }
  }

  function select(next: string): void {
    previous = selection;
    last = undefined;
    problem = '';
    key = next;
    try {
      localStorage.setItem(base + ':selected', next);
    } catch {
      problem = 'Could not remember the open chat on this computer.';
    }
  }

  function change(changes: Partial<Details>): boolean {
    if (!active) return false;
    try {
      revise(active, changes);
      entries = load(base);
      problem = '';
      return true;
    } catch {
      problem = 'Could not save chat details. Check local storage and reload.';
      return false;
    }
  }

  function remove(): boolean {
    if (!active) return false;
    try {
      forget(active, () => conversation?.removeSaved() ?? false);
      entries = load(base);
      select(entries.find((entry) => !entry.details.archived)?.key ?? entries[0]?.key ?? base);
      return true;
    } catch {
      problem = 'Could not delete this chat. Check for changes in another window.';
      return false;
    }
  }
</script>

<div class="library">
  {#if active}
    <Sidebar {entries} {active} {open} {change} {remove} {problem} />
  {:else if problem}
    <p role="alert">{problem}</p>
  {/if}
  {#key key}
    <Conversation bind:this={conversation} {origin} {key} {discover}
      selection={previous === selection ? undefined : selection} onsaved={saved} />
  {/key}
</div>

<style>
  .library {
    display: flex;
    flex: 1;
    min-block-size: 0;
    min-inline-size: 0;
    background: var(--surface-base);
    color: var(--text);
  }

  @media (width <= 48rem) {
    .library { flex-direction: column; }
  }
</style>
