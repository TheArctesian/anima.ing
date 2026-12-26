<script lang="ts">
  import { untrack } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import BandButton from '../../shell/BandButton.svelte';
  import Conversation from '../plain/Conversation.svelte';
  import type { Discover } from '../plain/native';
  import type { Turn } from '../plain/record';
  import { chatActions } from './actions';
  import ChatDialogs from './ChatDialogs.svelte';
  import Sidebar from './Sidebar.svelte';
  import { describe, erase, forget, load, order, revise, type Details, type Entry } from './catalog';

  interface Choice { model: string }
  const { base, selection, origin, discover }: {
    base: string; selection?: Choice | undefined; origin: string; discover: Discover;
  } = $props();

  const SWITCH_BLOCKED = 'Finish the reply, remove attachments or resolve unsaved changes before switching chats.';
  let problem = $state('');
  let entries = $state.raw<Entry[]>(untrack(() => read()));
  let key = $state(untrack(() => initial()));
  let previous = $state.raw<Choice>();
  let conversation = $state<Conversation>();
  let last: readonly Turn[] | undefined;
  const active = $derived(entries.find((entry) => entry.key === key));
  const narrow = new MediaQuery('width <= 48rem');
  /** The list starts beside the chat; in a narrow window it starts closed and takes the place of the chat. */
  let listed = $derived(!narrow.current);
  let target = $state('');
  let asked = $state<'rename' | 'delete' | null>(null);
  const subject = $derived(entries.find((entry) => entry.key === target));

  // Removing a file or finishing a reply can unblock switching without another click on the list.
  $effect(() => {
    if (problem === SWITCH_BLOCKED && conversation?.canLeave()) problem = '';
  });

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
    if (next === key) {
      if (narrow.current) listed = false;
      return;
    }
    if (!conversation?.canLeave()) {
      problem = SWITCH_BLOCKED;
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
    if (narrow.current) listed = false;
    try {
      localStorage.setItem(base + ':selected', next);
    } catch {
      problem = 'Could not remember the open chat on this computer.';
    }
  }

  function change(entry: Entry | undefined, changes: Partial<Details>): boolean {
    if (!entry) return false;
    try {
      revise(entry, changes);
      entries = load(base);
      problem = '';
      return true;
    } catch {
      problem = 'Could not save chat details. Check local storage and reload.';
      return false;
    }
  }

  function remove(entry: Entry | undefined): boolean {
    if (!entry) return false;
    const opened = entry.key === key;
    try {
      forget(entry, () => opened ? conversation?.removeSaved() ?? false : erase(entry));
      entries = load(base);
      problem = '';
      if (opened) select(entries.find((other) => !other.details.archived)?.key ?? entries[0]?.key ?? base);
      return true;
    } catch {
      problem = 'Could not delete this chat. Finish its reply or check for changes in another window.';
      return false;
    }
  }

  function act(action: string, entry: Entry | undefined): void {
    if (!entry) return;
    if (action === 'pin') change(entry, { pinned: !entry.details.pinned });
    else if (action === 'archive') change(entry, { archived: !entry.details.archived });
    else {
      target = entry.key;
      asked = action === 'rename' ? 'rename' : 'delete';
    }
  }
</script>

<div class="chats" class:listed>
  <span class="corner"><BandButton icon={listed ? 'panel-left-close' : 'panel-left'} label="Toggle the chat list" pressed={listed} onclick={() => { listed = !listed; }} /></span>
  {#if listed}<Sidebar {entries} active={key} {open} {act} {problem} />{/if}
  <div class="open">
    {#if problem && !listed}<p class="problem" role="alert">{problem}</p>{/if}
    {#key key}
      <Conversation bind:this={conversation} {origin} {key} {discover} title={active?.title} inset={!listed}
        actions={active ? chatActions(active.details) : []} onaction={(action) => act(action, active)}
        selection={previous === selection ? undefined : selection} onsaved={saved} />
    {/key}
  </div>
</div>

{#if subject}
  <ChatDialogs entry={subject} {asked} {problem} close={() => { asked = null; }}
    change={(changes) => change(subject, changes)} remove={() => remove(subject)} />
{/if}

<style>
  .chats {
    position: relative;
    display: flex;
    flex: 1;
    min-block-size: 0;
    min-inline-size: 0;
    background: var(--surface-base);
    color: var(--text);
  }

  .corner {
    position: absolute;
    z-index: var(--layer-popover);
    inset-block-start: calc((var(--code-band) - var(--control-sm)) / 2);
    inset-inline-start: var(--space-3);
  }

  .open {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
  }

  .problem {
    order: 1;
    margin: 0;
    padding: var(--space-2) var(--space-4);
    color: var(--status-down-text);
    font-size: var(--code-text-small);
  }

  @media (width <= 48rem) {
    .listed .open { display: none; }
  }
</style>
